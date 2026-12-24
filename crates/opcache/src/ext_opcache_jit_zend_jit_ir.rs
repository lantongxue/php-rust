//! Round 581 (JIT stage 9): zend_jit_ir.c chunk 1.
//!
//! Inventory (measured 2026-12-24): the Zend JIT TU is
//! zend_jit.c (4,139 lines) #including zend_jit_helpers.c
//! (3,498) at :795, zend_jit_ir.c (18,205) at :820 and
//! zend_jit_trace.c (9,081) at :3395, plus
//! zend_jit_vm_helpers.c (1,427) as its own TU and the tls
//! helpers. zend_jit_ir.c structure: file head with reg
//! defines, builder-macro redefinitions, ir_refs, globals,
//! JIT_STUBS list, zend_jit_ctx and IR helpers
//! (zend_jit_ir.c:19-915), then PHP JIT helpers and the
//! per-opcode compilation body (zend_jit_ir.c:916-18205),
//! ending with the trace compilation entry points.
//!
//! This chunk translates zend_jit_ir.c:19-915 (x86_64,
//! non-ZTS, non-tailcall VM kind, as built): IR_REG_SP/FP,
//! ZREG_FP/IP and preserved-regset defines, IR_LONG family,
//! ir_refs + ir_refs_add, trace_prologue_size /
//! allowed_opt_flags / default_mflags / delayed_call_chain
//! globals, jit_EG/jit_CG/jit_CALL/jit_EX/jit_RX macro
//! shapes (as offset constants + helpers for later
//! chunks), the JIT_STUBS id enum (31 stubs; the
//! zend_jit_stubs[] table and the 31 stub forward
//! declarations are deferred to the chunk that lands the
//! stub bodies, so nothing here is a fake stub),
//! zend_jit_ctx / zend_jit_reg_var /
//! zend_jit_registers_buf types, exit-point spacing
//! constants, zend_jit_stub_handlers array,
//! zend_jit_prefer_const_addr_load, zend_reg_name,
//! jit_CONST_ADDR / jit_CONST_FUNC_PROTO / jit_CONST_FUNC /
//! jit_CONST_OPCODE_HANDLER_FUNC / jit_ADD_OFFSET /
//! jit_EG_exception / jit_STUB_ADDR / jit_STUB_FUNC_ADDR /
//! jit_SNAPSHOT / _add_trace_const /
//! zend_jit_duplicate_exit_point /
//! zend_jit_resolve_ref_snapshot /
//! zend_jit_ref_snapshot_equals /
//! zend_jit_snapshot_handler (real definition replacing
//! the round-580 loud abort stub in zend_alloc_shim.rs) /
//! jit_SIDE_EXIT. The aarch64 veneer block
//! (zend_jit_ir.c:387-484) and the ZTS TLS block
//! (zend_jit_ir.c:505-542) are not compiled on this
//! target, exactly as in the C build.
//!
//! Link dependencies of the snapshot handler live in
//! zend_jit_trace.c's head, so this chunk also translates
//! zend_jit_traces / zend_jit_exit_groups statics and
//! zend_jit_trace_allocate_exit_point /
//! zend_jit_trace_get_exit_addr /
//! zend_jit_exit_point_by_addr (zend_jit_trace.c:25-26,
//! 90-134) plus zend_jit_trace_allocate_exit_group
//! (zend_jit_ir.c:16972-16998, HAVE_CAPSTONE not defined
//! in this build) and the dasm_buf/dasm_end/dasm_ptr
//! globals (zend_jit.c:86-88).
//!
//! Types from zend_jit.h / zend_jit_internal.h that this
//! chunk needs are defined here with measured layouts
//! (offsetof/sizeof checked against the C headers on
//! 2026-12-24): zend_jit_globals (848 bytes, trigger@2,
//! current_frame@184), zend_jit_trace_info (104),
//! zend_jit_trace_exit_info (48), zend_jit_trace_stack
//! (8), zend_jit_ref_snapshot (8),
//! zend_jit_trace_stack_frame (72, func@16, stack@60),
//! zend_op_array view (256, T@72, last_var@92),
//! zend_function view (op_array@0), HashTable opaque
//! (56), zval view (16, lval@0, type_info@8).
//! EG(exception) is executor_globals + 960 (measured
//! offsetof). JIT stays degraded behind
//! zend_jit_check_support FAILURE; nothing here enables
//! it. ZEND_ASSERT maps to debug_assert!.

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use ::core::ffi::{c_char, c_int, c_void};

use crate::ext_opcache_jit_ir::{
    ctx_control, ir_bind, ir_binding_find, ir_build_def_use_lists, ir_code_buffer,
    ir_const_addr, ir_const_double, ir_const_i32, ir_const_i64, ir_const_u32, ir_const_u8, ir_ctx, ir_emit1, ir_emit2,
    ir_emit_n, ir_fold1, ir_fold2, ir_free, ir_init, ir_insn, ir_insn_op, ir_opt, ir_proto_2,
    ir_reg_name, ir_reg_num, ir_set_op, ir_type, ir_unique_const_addr, _ir_begin, _ir_call,
    _ir_call_1, _ir_call_2, _ir_call_3, _ir_call_4, _ir_case_default, _ir_case_val, _ir_end, _ir_end_list,
    _ir_entry, _ir_exitcall, _ir_guard, _ir_guard_not, _ir_if, _ir_if_false, _ir_if_false_cold,
    _ir_if_true, _ir_if_true_cold, _ir_ijmp, _ir_load, _ir_loop_end, _ir_merge_2, _ir_merge_list,
    _ir_merge_n, _ir_merge_set_op, _ir_param, _ir_phi_2, _ir_return, _ir_rload, _ir_rstore,
    _ir_snapshot, _ir_snapshot_set_op, _ir_start, _ir_store, _ir_tailcall, _ir_tailcall_1,
    _ir_tailcall_3, _ir_unreachable, IR_ADDR, IR_ADD, IR_AND, IR_BEGIN, IR_BOOL, IR_CALL, IR_COPY,
    IR_DIV, IR_DOUBLE, IR_END, IR_EQ, IR_FUNC_ADDR, IR_GE, IR_I16, IR_I32, IR_I64, IR_IF, IR_LE,
    IR_LOAD, IR_LOOP_BEGIN, IR_LOOP_END, IR_LT, IR_MERGE, IR_NE, IR_NOP, IR_NULL, IR_OR, IR_PARAM,
    IR_PHI, IR_PI, IR_REG_SPILL_LOAD, IR_REG_SPILL_SPECIAL, IR_RETURN, IR_RLOAD, IR_SEXT,
    IR_START, IR_SUB, IR_SWITCH, IR_TRAP, IR_U32, IR_U8, IR_UNREACHABLE, IR_UNUSED,
    IR_VARARG_FUNC, IR_VOID, IR_ZEXT, IR_MUL, IR_ADD_OV, IR_SUB_OV, IR_MUL_OV, IR_OVERFLOW, IR_INT2FP,
    _ir_phi_n, _ir_mod, IR_FALSE, IR_SAR, IR_SHL, IR_TRUE, IR_UGT, IR_XOR,
    IR_SHR, IR_TRUNC, IR_GT, IR_ULE, IR_UGE, IR_MIN, IR_COPY_HARD,
    _ir_alloca, _ir_afree, _ir_end_phi_list, _ir_phi_list,
    IR_ULT, IR_BITCAST, IR_CHAR, ir_const_char,
};
use crate::ext_opcache_jit_ir_cfg::{
    ir_build_cfg, ir_build_dominators_tree, ir_find_loops, ir_schedule_blocks,
};
use crate::ext_opcache_jit_ir_dump::{ir_dump_codegen, ir_dump_live_ranges};
use crate::ext_opcache_jit_ir_emit::{
    ir_emit_code, ir_emit_exitgroup, ir_get_spill_slot_offset, ir_match,
};
use crate::ext_opcache_jit_ir_gcm::{ir_gcm, ir_schedule};
use crate::ext_opcache_jit_ir_gdb::{ir_gdb_register, ir_gdb_unregister_all};
use crate::ext_opcache_jit_ir_perf::{
    ir_perf_jitdump_close, ir_perf_jitdump_open, ir_perf_jitdump_register, ir_perf_map_register,
};
use crate::ext_opcache_jit_ir_ra::{
    ir_assign_virtual_registers, ir_coalesce, ir_compute_live_ranges, ir_reg_alloc,
};
use crate::ext_opcache_jit_ir_save::ir_save;
use crate::ext_opcache_jit_ir_sccp::ir_sccp;
use crate::ext_opcache_jit_ir_ra::{ir_reg_is_int, IR_USE_FRAME_POINTER};
use crate::ext_opcache_jit_ir_strtab::ir_ref;

// ---- Zend basic types (measured layouts) ----

pub type zend_ulong = u64;
pub type zend_long = i64;

/// `zval` view (zend_types.h): value.lval@0,
/// u1.type_info@8, sizeof 16.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zval {
    pub value: zend_value,
    pub u1: zval_u1,
    pub u2: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union zend_value {
    pub lval: zend_long,
    pub dval: f64,
    pub ptr: *mut c_void,
    pub zv: *mut zval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union zval_u1 {
    pub type_info: u32,
    pub v: zval_u1_v,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct zval_u1_v {
    pub type_: u8,
    pub type_flags: u8,
    pub const_flags: u8,
    pub reserved: u8,
}

pub const IS_UNDEF: u8 = 0;
pub const IS_NULL: u8 = 1;
pub const IS_FALSE: u8 = 2;
pub const IS_TRUE: u8 = 3;
pub const IS_LONG: u8 = 4;
pub const IS_DOUBLE: u8 = 5;
pub const IS_STRING: u8 = 6;
pub const IS_ARRAY: u8 = 7;
pub const IS_OBJECT: u8 = 8;
pub const IS_RESOURCE: u8 = 9;
pub const IS_REFERENCE: u8 = 10;
pub const IS_UNKNOWN: u8 = 255;
// operand types (zend_compile.h)
pub const IS_CONST: u8 = 1;
pub const IS_TMP_VAR: u8 = 2;
pub const IS_VAR: u8 = 4;
pub const IS_CV: u8 = 8;
pub const IS_TYPE_REFCOUNTED: u8 = 1;
pub const IS_TYPE_COLLECTABLE: u8 = 2;
// MAY_BE_* (zend_type_info.h, measured)
pub const MAY_BE_UNDEF: u32 = 1 << 0;
pub const MAY_BE_NULL: u32 = 1 << 1;
pub const MAY_BE_FALSE: u32 = 1 << 2;
pub const MAY_BE_TRUE: u32 = 1 << 3;
pub const MAY_BE_LONG: u32 = 1 << 4;
pub const MAY_BE_DOUBLE: u32 = 1 << 5;
pub const MAY_BE_STRING: u32 = 1 << 6;
pub const MAY_BE_ARRAY: u32 = 1 << 7;
pub const MAY_BE_OBJECT: u32 = 1 << 8;
pub const MAY_BE_RESOURCE: u32 = 1 << 9;
pub const MAY_BE_REF: u32 = 1 << 10;
pub const MAY_BE_ANY: u32 = 1022;
pub const MAY_BE_INDIRECT: u32 = 1 << 25;
pub const MAY_BE_ARRAY_OF_STRING: u32 = 1 << 16;
pub const MAY_BE_ARRAY_OF_ARRAY: u32 = 1 << 17;
pub const MAY_BE_ARRAY_OF_OBJECT: u32 = 1 << 18;
pub const MAY_BE_ARRAY_OF_RESOURCE: u32 = 1 << 19;
pub const MAY_BE_ARRAY_OF_REF: u32 = 1 << 20;
pub const MAY_BE_ARRAY_KEY_STRING: u32 = 1 << 23;
pub const MAY_BE_GUARD: u32 = 1 << 28;
pub const MAY_BE_RC1: u32 = 1 << 30;
pub const MAY_BE_RCN: u32 = 1 << 31;
// GC type_info (zend_types.h, measured)
pub const GC_INFO_MASK: u32 = 0xffff_0000;
pub const GC_NOT_COLLECTABLE: u32 = 16;
pub const GC_FLAGS_SHIFT: u32 = 0;
pub const ZEND_BB_LOOP_HEADER: u32 = 1 << 16;

/// Z_TYPE_P(zv) (zend_types.h): zv->u1.v.type.
pub unsafe fn z_type_p(zv: *const zval) -> u8 {
    (*zv).u1.v.type_
}

/// Z_LVAL_P(zv).
pub unsafe fn z_lval_p(zv: *const zval) -> zend_long {
    (*zv).value.lval
}

/// ZVAL_LONG(zv, l): value.lval = l, u1.type_info = IS_LONG.
pub unsafe fn zval_long(zv: *mut zval, l: zend_long) {
    (*zv).value.lval = l;
    (*zv).u1.type_info = IS_LONG as u32;
}

/// `HashTable` opaque view: sizeof 56, align 8 (measured).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable {
    pub _opaque: [u64; 7],
}

/// `znode_op` (zend_compile.h): var@0.
#[repr(C)]
#[derive(Clone, Copy)]
pub union znode_op {
    pub constant: u32,
    pub var: u32,
    pub num: u32,
    pub opline_num: u32,
    pub jmp_offset: u32,
}

/// `zend_op` view: sizeof 32, op1@8, lineno@24,
/// opcode@28 (measured).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_op {
    pub handler: *const c_void,
    pub op1: znode_op,
    pub op2: znode_op,
    pub result: znode_op,
    pub extended_value: u32,
    pub lineno: u32,
    pub opcode: u8,
    pub op1_type: u8,
    pub op2_type: u8,
    pub result_type: u8,
}

/// `zend_op_array` view: sizeof 256, T@72, last_var@92
/// (measured). Fields beyond this chunk's needs are
/// padding; later chunks extend the view in place.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_op_array {
    pub _pad0: [u8; 72],
    pub t: u32, // T
    pub _pad1: [u8; 16],
    pub last_var: c_int,
    pub _pad2: [u8; 104 - 96],
    pub opcodes: *const zend_op, // @104 (measured)
    pub _pad3: [u8; 168 - 112],
    pub filename: *mut zend_string,
    pub _pad4: [u8; 208 - 176],
    pub reserved: [*mut c_void; 6], // @208 (measured)
}

/// `zend_function` view: op_array@0, sizeof 256.
#[repr(C)]
#[derive(Clone, Copy)]
pub union zend_function {
    pub op_array: zend_op_array,
    pub _opaque: [u64; 32],
}

/// `zend_string` view: val@24 (measured).
#[repr(C)]
pub struct zend_string {
    pub _pad0: [u8; 24],
    pub val: [c_char; 1],
}

/// `zend_basic_block` view: sizeof 64, successors@0,
/// flags@8, start@12, len@16, successors_count@20,
/// predecessors_count@24, predecessor_offset@28,
/// idom@32 (measured 2026-12-24).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_basic_block {
    pub successors: *mut c_int,
    pub flags: u32,
    pub start: c_int,
    pub len: c_int,
    pub successors_count: c_int,
    pub predecessors_count: c_int,
    pub predecessor_offset: c_int,
    pub idom: c_int,
    pub _pad2: [u8; 48 - 36],
    pub successors_storage: [c_int; 2],
    pub _pad3: [u8; 64 - 56],
}

/// `zend_cfg` view: sizeof 40, blocks@8 (measured).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_cfg {
    pub blocks_count: c_int,
    pub edges_count: c_int,
    pub blocks: *mut zend_basic_block,
    pub predecessors: *mut c_int,
    pub map: *mut u32,
    pub flags: u32,
    pub _pad: u32,
}

/// `zend_ssa_phi` view: sizeof 104, pi@8, var@64,
/// ssa_var@68, block@72, use_chains@80, sources@96
/// (measured).
#[repr(C)]
pub struct zend_ssa_phi {
    pub next: *mut zend_ssa_phi,
    pub pi: c_int,
    pub _pad0: [u8; 52], // pi constraint etc.
    pub var: c_int,
    pub ssa_var: c_int,
    pub block: c_int,
    pub _pad1: [u8; 4],
    pub use_chains: *mut *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub sources: *mut c_int,
}

/// `zend_ssa_var` view: sizeof 48, var@0, definition@8,
/// use_chain@12, definition_phi@16, phi_use_chain@24,
/// no_val bit0 of the u32 at 40 (measured).
#[repr(C)]
pub struct zend_ssa_var {
    pub var: c_int,
    pub scc: c_int,
    pub definition: c_int,
    pub use_chain: c_int,
    pub definition_phi: *mut zend_ssa_phi,
    pub phi_use_chain: *mut zend_ssa_phi,
    pub sym_use_chain: *mut zend_ssa_phi,
    pub _flags: u32,
    pub _pad: u32,
}

impl zend_ssa_var {
    pub fn no_val(&self) -> bool {
        self._flags & 1 != 0
    }
}

/// `zend_ssa_op` view: sizeof 36, op1_use@0, op2_use@4,
/// op1_def@12 (measured).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_ssa_op {
    pub op1_use: c_int,
    pub op2_use: c_int,
    pub result_use: c_int,
    pub op1_def: c_int,
    pub op2_def: c_int,
    pub result_def: c_int,
    pub op1_use_chain: c_int,
    pub op2_use_chain: c_int,
    pub res_use_chain: c_int,
}

/// `zend_ssa_var_info` view: sizeof 40, type@0
/// (measured).
#[repr(C)]
pub struct zend_ssa_var_info {
    pub type_: u32,
    pub _pad: [u8; 36],
}

/// `zend_ssa` view: sizeof 80, cfg@0, ops@56, vars@64,
/// var_info@72 (measured).
#[repr(C)]
pub struct zend_ssa {
    pub cfg: zend_cfg,
    pub vars_count: c_int,
    pub sccs: c_int,
    pub blocks: *mut c_void,
    pub ops: *mut zend_ssa_op,
    pub vars: *mut zend_ssa_var,
    pub var_info: *mut zend_ssa_var_info,
}

/// zend_ssa_next_use_phi (zend_ssa.h:205-218).
pub unsafe fn zend_ssa_next_use_phi(
    ssa: *const zend_ssa,
    var: c_int,
    p: *const zend_ssa_phi,
) -> *mut zend_ssa_phi {
    if (*p).pi >= 0 {
        *(*p).use_chains.add(0)
    } else {
        let mut j = 0;
        while j < (*(*ssa).cfg.blocks.add((*p).block as usize)).predecessors_count {
            if *(*p).sources.add(j as usize) == var {
                return *(*p).use_chains.add(j as usize);
            }
            j += 1;
        }
        ::core::ptr::null_mut()
    }
}

// EX_NUM_TO_VAR / EX_VAR_TO_NUM (zend_compile.h:738-739,
// ZEND_CALL_FRAME_SLOT = 80/16 = 5).
pub fn ex_num_to_var(n: c_int) -> u32 {
    ((n + 5) * 16) as u32
}
pub fn ex_var_to_num(n: u32) -> u32 {
    n / 16 - 5
}

// has_concrete_type / concrete_type / RC_MAY_BE_1/N
// (zend_jit_internal.h:763-787, zend_jit.c:61-62,
// ZEND_JIT_USE_RC_INFERENCE defined).
pub fn is_power_of_two(x: u32) -> bool {
    x & x.wrapping_sub(1) == 0 && x != 0
}
pub fn ones32(mut x: u32) -> u32 {
    x -= (x >> 1) & 0x5555_5555;
    x = (x & 0x3333_3333) + ((x >> 2) & 0x3333_3333);
    x = (x + (x >> 4)) & 0x0f0f_0f0f;
    x += x >> 8;
    x += x >> 16;
    x & 0x3f
}
pub fn floor_log2(mut x: u32) -> u32 {
    debug_assert!(x != 0);
    x |= x >> 1;
    x |= x >> 2;
    x |= x >> 4;
    x |= x >> 8;
    x |= x >> 16;
    ones32(x) - 1
}
pub fn has_concrete_type(value_type: u32) -> bool {
    is_power_of_two(value_type & (MAY_BE_ANY | MAY_BE_UNDEF))
}
pub fn concrete_type(value_type: u32) -> u32 {
    floor_log2(value_type & (MAY_BE_ANY | MAY_BE_UNDEF))
}
pub fn rc_may_be_1(info: u32) -> bool {
    info & (MAY_BE_RC1 | MAY_BE_REF) != 0
}
pub fn rc_may_be_n(info: u32) -> bool {
    info & (MAY_BE_RCN | MAY_BE_REF) != 0
}

pub type zend_vm_opcode_handler_t = Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>;

extern "C" {
    fn zend_hash_index_lookup(ht: *mut HashTable, h: zend_ulong) -> *mut zval;
    fn _erealloc(ptr: *mut c_void, size: usize) -> *mut c_void;
    /// executor_globals (zend_compile.c); EG(exception) is
    /// at measured offset 960.
    static mut executor_globals: [u8; 2008];
    /// jit_globals (zend_jit.c:51); defined in
    /// zend_alloc_shim_generated.rs.
    static mut jit_globals: zend_jit_globals;
}

// ---- zend_jit.h subset ----

pub const ZEND_JIT_ON_HOT_TRACE: u8 = 5;
pub const ZEND_JIT_TRACE_MAX_EXITS: u32 = 512;

pub const ZREG_LOAD: u8 = 1 << 0;
pub const ZREG_STORE: u8 = 1 << 1;
pub const ZREG_LAST_USE: u8 = 1 << 2;
pub const ZREG_PI: u8 = 1 << 3;
pub const ZREG_PHI: u8 = 1 << 4;
pub const ZREG_FORWARD: u8 = 1 << 5;
pub const ZREG_SPILL_SLOT: u8 = 1 << 3;
pub const ZREG_CONST: u8 = 1 << 4;
pub const ZREG_ZVAL_COPY: u8 = 2 << 4;
pub const ZREG_TYPE_ONLY: u8 = 3 << 4;
pub const ZREG_ZVAL_ADDREF: u8 = 4 << 4;
pub const ZREG_THIS: u8 = 5 << 4;
pub const ZREG_NONE: i8 = -1;

/// `zend_jit_trace_rec` opaque view.
#[repr(C)]
pub struct zend_jit_trace_rec {
    pub _opaque: [u64; 4],
}

/// `zend_sym_node` opaque view.
#[repr(C)]
pub struct zend_sym_node {
    pub _opaque: [u64; 4],
}

/// `zend_jit_globals` (zend_jit.h:105-145): sizeof 848,
/// trigger@2, current_frame@184 (measured).
#[repr(C)]
pub struct zend_jit_globals {
    pub enabled: bool,
    pub on: bool,
    pub trigger: u8,
    pub opt_level: u8,
    pub opt_flags: u32,
    pub options: *const c_char,
    pub buffer_size: zend_long,
    pub debug: zend_long,
    pub bisect_limit: zend_long,
    pub prof_threshold: f64,
    pub max_root_traces: zend_long,
    pub max_side_traces: zend_long,
    pub max_exit_counters: zend_long,
    pub hot_loop: zend_long,
    pub hot_func: zend_long,
    pub hot_return: zend_long,
    pub hot_side_exit: zend_long,
    pub blacklist_root_trace: zend_long,
    pub blacklist_side_trace: zend_long,
    pub max_loop_unrolls: zend_long,
    pub max_recursive_calls: zend_long,
    pub max_recursive_returns: zend_long,
    pub max_polymorphic_calls: zend_long,
    pub max_trace_length: zend_long,
    pub symbols: *mut zend_sym_node,
    pub tracing: bool,
    pub _pad0: [u8; 7],
    pub current_trace: *mut zend_jit_trace_rec,
    pub current_frame: *mut zend_jit_trace_stack_frame,
    pub bad_root_cache_opline: [*const zend_op; 64],
    pub bad_root_cache_count: [u8; 64],
    pub bad_root_cache_stop: [u8; 64],
    pub bad_root_slot: u32,
    pub _pad1: [u8; 4],
    pub exit_counters: *mut u8,
}

// ---- zend_jit_internal.h subset ----

pub type zend_jit_addr = usize;

pub const IS_CONST_ZVAL: zend_jit_addr = 0;
pub const IS_MEM_ZVAL: zend_jit_addr = 1;
pub const IS_REG: zend_jit_addr = 2;
pub const IS_REF_ZVAL: zend_jit_addr = 3;

pub const _ZEND_ADDR_MODE_MASK: zend_jit_addr = 0x3;
pub const _ZEND_ADDR_REG_SHIFT: u32 = 2;
pub const _ZEND_ADDR_REG_MASK: zend_jit_addr = 0x3f;
pub const _ZEND_ADDR_OFFSET_SHIFT: u32 = 8;

pub fn zend_addr_const_zval(zv: *const zval) -> zend_jit_addr {
    (zv as zend_jit_addr) | IS_CONST_ZVAL
}
pub fn zend_addr_mem_zval(reg: i32, offset: usize) -> zend_jit_addr {
    (offset << _ZEND_ADDR_OFFSET_SHIFT)
        | ((reg as zend_jit_addr) << _ZEND_ADDR_REG_SHIFT)
        | IS_MEM_ZVAL
}
pub fn zend_addr_reg(reg: i32) -> zend_jit_addr {
    ((reg as zend_jit_addr) << _ZEND_ADDR_REG_SHIFT) | IS_REG
}
pub fn z_mode(addr: zend_jit_addr) -> zend_jit_addr {
    addr & _ZEND_ADDR_MODE_MASK
}
pub fn z_zv(addr: zend_jit_addr) -> *mut zval {
    addr as *mut zval
}
pub fn z_offset(addr: zend_jit_addr) -> u32 {
    (addr >> _ZEND_ADDR_OFFSET_SHIFT) as u32
}
pub fn z_reg(addr: zend_jit_addr) -> zend_reg {
    ((addr >> _ZEND_ADDR_REG_SHIFT) & _ZEND_ADDR_REG_MASK) as zend_reg
}
pub fn zend_addr_ref_zval(ref_: ir_ref) -> zend_jit_addr {
    ((ref_ as zend_jit_addr) << _ZEND_ADDR_REG_SHIFT) | IS_REF_ZVAL
}
pub fn z_ssa_var(addr: zend_jit_addr) -> zend_jit_addr {
    addr >> _ZEND_ADDR_REG_SHIFT
}
pub fn z_ir_ref(addr: zend_jit_addr) -> zend_jit_addr {
    addr >> _ZEND_ADDR_REG_SHIFT
}

/// zend_jit_same_addr (zend_jit_internal.h:124-135).
pub fn zend_jit_same_addr(addr1: zend_jit_addr, addr2: zend_jit_addr) -> bool {
    if addr1 == addr2 {
        true
    } else if z_mode(addr1) == IS_REG && z_mode(addr2) == IS_REG {
        z_ssa_var(addr1) == z_ssa_var(addr2)
    } else if z_mode(addr1) == IS_REF_ZVAL && z_mode(addr2) == IS_REF_ZVAL {
        z_ir_ref(addr1) == z_ir_ref(addr2)
    } else {
        false
    }
}

pub const ZEND_JIT_EXIT_JITED: u32 = 1 << 0;
pub const ZEND_JIT_EXIT_BLACKLISTED: u32 = 1 << 1;
pub const ZEND_JIT_EXIT_TO_VM: u32 = 1 << 2;
pub const ZEND_JIT_EXIT_RESTORE_CALL: u32 = 1 << 3;
pub const ZEND_JIT_EXIT_POLYMORPHISM: u32 = 1 << 4;
pub const ZEND_JIT_EXIT_FREE_OP1: u32 = 1 << 5;
pub const ZEND_JIT_EXIT_FREE_OP2: u32 = 1 << 6;
pub const ZEND_JIT_EXIT_PACKED_GUARD: u32 = 1 << 7;
pub const ZEND_JIT_EXIT_CLOSURE_CALL: u32 = 1 << 8;
pub const ZEND_JIT_EXIT_METHOD_CALL: u32 = 1 << 9;
pub const ZEND_JIT_EXIT_INVALIDATE: u32 = 1 << 10;
pub const ZEND_JIT_EXIT_CHECK_EXCEPTION: u32 = 1 << 11;
pub const ZEND_JIT_EXIT_FIXED: u32 = 1 << 31;

/// `zend_jit_ref_snapshot` (zend_jit_internal.h:444-450):
/// sizeof 8, reg@4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_ref_snapshot {
    pub ref_: i32, // union ref/offset
    pub reg: i8,
    pub _pad: [u8; 3],
}

/// `zend_jit_trace_exit_info` (zend_jit_internal.h:
/// 452-460): sizeof 48, flags@16, stack_size@20,
/// stack_offset@24, poly_func@28.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_trace_exit_info {
    pub opline: *const zend_op,
    pub op_array: *const zend_op_array,
    pub flags: u32,
    pub stack_size: u32,
    pub stack_offset: u32,
    pub poly_func: zend_jit_ref_snapshot,
    pub poly_this: zend_jit_ref_snapshot,
    pub _pad: [u8; 4],
}

/// `zend_jit_trace_stack` (zend_jit_internal.h:462-473):
/// sizeof 8, info union@0 (type/mem_type/reg/flags),
/// ref@4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_trace_stack {
    pub type_: u8,
    pub mem_type: u8,
    pub reg: i8,
    pub flags: u8,
    pub ref_: i32,
}

impl zend_jit_trace_stack {
    pub fn info(&self) -> u32 {
        (self.type_ as u32)
            | ((self.mem_type as u32) << 8)
            | ((self.reg as u8 as u32) << 16)
            | ((self.flags as u32) << 24)
    }
    pub fn set_info(&mut self, info: u32) {
        self.type_ = info as u8;
        self.mem_type = (info >> 8) as u8;
        self.reg = (info >> 16) as u8 as i8;
        self.flags = (info >> 24) as u8;
    }
}

// STACK_* macros (zend_jit_internal.h:475-532) as helpers.
pub unsafe fn stack_var(stack: *mut zend_jit_trace_stack, slot: u32) -> i32 {
    *(stack as *mut i32).add(slot as usize)
}
pub unsafe fn set_stack_var(stack: *mut zend_jit_trace_stack, slot: u32, ssa_var: i32) {
    *(stack as *mut i32).add(slot as usize) = ssa_var;
}
pub unsafe fn clear_stack_ref(stack: *mut zend_jit_trace_stack, slot: u32) {
    (*stack.add(slot as usize)).ref_ = IR_UNUSED;
    (*stack.add(slot as usize)).flags = 0;
}
pub unsafe fn stack_ref(stack: *const zend_jit_trace_stack, slot: u32) -> ir_ref {
    (*stack.add(slot as usize)).ref_
}
pub unsafe fn set_stack_ref(stack: *mut zend_jit_trace_stack, slot: u32, ref_: ir_ref) {
    (*stack.add(slot as usize)).ref_ = ref_;
    (*stack.add(slot as usize)).flags = 0;
}
pub unsafe fn set_stack_ref_ex(
    stack: *mut zend_jit_trace_stack,
    slot: u32,
    ref_: ir_ref,
    flags: u8,
) {
    (*stack.add(slot as usize)).ref_ = ref_;
    (*stack.add(slot as usize)).flags = flags;
}
pub unsafe fn stack_info(stack: *const zend_jit_trace_stack, slot: u32) -> u32 {
    (*stack.add(slot as usize)).info()
}
pub unsafe fn stack_type(stack: *const zend_jit_trace_stack, slot: u32) -> u8 {
    (*stack.add(slot as usize)).type_
}
pub unsafe fn stack_mem_type(stack: *const zend_jit_trace_stack, slot: u32) -> u8 {
    (*stack.add(slot as usize)).mem_type
}
pub unsafe fn stack_reg(stack: *const zend_jit_trace_stack, slot: u32) -> i8 {
    (*stack.add(slot as usize)).reg
}
pub unsafe fn stack_flags(stack: *const zend_jit_trace_stack, slot: u32) -> u8 {
    (*stack.add(slot as usize)).flags
}
pub unsafe fn set_stack_info(stack: *mut zend_jit_trace_stack, slot: u32, info: u32) {
    (*stack.add(slot as usize)).set_info(info);
}
pub unsafe fn set_stack_type(
    stack: *mut zend_jit_trace_stack,
    slot: u32,
    type_: u8,
    set_mem_type: bool,
) {
    (*stack.add(slot as usize)).type_ = type_;
    if set_mem_type {
        (*stack.add(slot as usize)).mem_type = type_;
    }
    (*stack.add(slot as usize)).reg = ZREG_NONE;
    (*stack.add(slot as usize)).flags = 0;
    clear_stack_ref(stack, slot);
}
pub unsafe fn set_stack_reg(stack: *mut zend_jit_trace_stack, slot: u32, reg: i8) {
    (*stack.add(slot as usize)).reg = reg;
    (*stack.add(slot as usize)).flags = 0;
}
pub unsafe fn set_stack_reg_ex(
    stack: *mut zend_jit_trace_stack,
    slot: u32,
    reg: i8,
    flags: u8,
) {
    (*stack.add(slot as usize)).reg = reg;
    (*stack.add(slot as usize)).flags = flags;
}
pub unsafe fn reset_stack_mem_type(stack: *mut zend_jit_trace_stack, slot: u32) {
    (*stack.add(slot as usize)).mem_type = IS_UNKNOWN;
}

pub const ZEND_JIT_TRACE_CHECK_INTERRUPT: u32 = 1 << 0;
pub const ZEND_JIT_TRACE_LOOP: u32 = 1 << 1;
pub const ZEND_JIT_TRACE_USES_INITIAL_IP: u32 = 1 << 2;

/// `zend_jit_exit_const` (zend_jit_internal.h:536-539).
#[repr(C)]
#[derive(Clone, Copy)]
pub union zend_jit_exit_const {
    pub i: i64,
    pub d: f64,
}

/// `zend_jit_trace_info` (zend_jit_internal.h:541-562):
/// sizeof 104, exit_info@72, stack_map@80,
/// consts_count@88, constants@96.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_trace_info {
    pub id: u32,
    pub root: u32,
    pub parent: u32,
    pub link: u32,
    pub exit_count: u32,
    pub child_count: u32,
    pub code_size: u32,
    pub exit_counters: u32,
    pub stack_map_size: u32,
    pub flags: u32,
    pub polymorphism: u32,
    pub jmp_table_size: u32,
    pub op_array: *const zend_op_array,
    pub opline: *const zend_op,
    pub code_start: *const c_void,
    pub exit_info: *mut zend_jit_trace_exit_info,
    pub stack_map: *mut zend_jit_trace_stack,
    pub consts_count: u32,
    pub _pad: u32,
    pub constants: *mut zend_jit_exit_const,
}

/// `zend_jit_trace_stack_frame` (zend_jit_internal.h:
/// 564-576): sizeof 72, func@16, stack@60.
#[repr(C)]
pub struct zend_jit_trace_stack_frame {
    pub call: *mut zend_jit_trace_stack_frame,
    pub prev: *mut zend_jit_trace_stack_frame,
    pub func: *const zend_function,
    pub call_opline: *const zend_op,
    pub ce: *mut c_void, // zend_class_entry*
    pub call_level: u32,
    pub _info: u32,
    pub used_stack: c_int,
    pub old_checked_stack: c_int,
    pub old_peek_checked_stack: c_int,
    pub stack: [zend_jit_trace_stack; 1],
    pub _pad: [u8; 4],
}

// ---- zend_jit_ir.c:25-195 (IR_TARGET_X64, non-tailcall) ----

pub const IR_REG_SP: i8 = 4; // IR_REG_RSP
pub const IR_REG_FP: i8 = 5; // IR_REG_RBP
pub const ZREG_FP: i8 = 14; // IR_REG_R14
pub const ZREG_IP: i8 = 15; // IR_REG_R15
pub const ZREG_FIRST_FPR: i8 = 16;
pub const IR_REGSET_PRESERVED: u64 =
    (1 << 3) | (1 << 5) | (1 << 12) | (1 << 13) | (1 << 14) | (1 << 15);
pub const ZREG_RX: i8 = ZREG_IP;

pub const OPTIMIZE_FOR_SIZE: c_int = 0;

// GCC_GLOBAL_REGS is defined (=1, measured) in this build.
pub const IR_OPCODE_HANDLER_RET: u8 = IR_VOID;

// ZEND_ENABLE_ZVAL_LONG64: IR_LONG is IR_I64 and the
// ir_*_L builder family maps to the I64 variants
// (zend_jit_ir.c:114-145).
pub const IR_LONG: u8 = IR_I64;

/// `ir_refs` (zend_jit_ir.c:179-183): flexible array
/// member refs[] after count/limit.
#[repr(C)]
pub struct ir_refs {
    pub count: u32,
    pub limit: u32,
    pub refs: [ir_ref; 0],
}

pub fn ir_refs_size(n: usize) -> usize {
    ::core::mem::offset_of!(ir_refs, refs) + ::core::mem::size_of::<ir_ref>() * n
}

// ir_refs_init(_name, _n) alloca's ir_refs_size(_n) and
// zeroes count / sets limit; callers in later chunks use
// a stack buffer of ir_refs_size(n) bytes the same way.

pub unsafe fn ir_refs_add(refs: *mut ir_refs, ref_: ir_ref) {
    debug_assert!((*refs).count < (*refs).limit);
    let ptr = (*refs).refs.as_mut_ptr();
    *ptr.add((*refs).count as usize) = ref_;
    (*refs).count += 1;
}

pub static mut zend_jit_trace_prologue_size: usize = usize::MAX; // (size_t)-1
pub static mut allowed_opt_flags: u32 = 0;
pub static mut default_mflags: u32 = 0;
pub static mut delayed_call_chain: bool = false;

// Non-ZTS jit_EG/jit_CG (zend_jit_ir.c:225-231):
// ir_CONST_ADDR(&EG(_field)) / (&CG(_field)); the field
// address is executor_globals/compiler_globals plus the
// measured offsetof, materialised by jit_const_addr in
// later chunks. jit_CALL/jit_EX/jit_RX add
// offsetof(zend_execute_data, _field) to a call/FP/IP
// ref (zend_jit_ir.c:233-240).

// ---- zend_jit_ir.c:242-385 JIT_STUBS ----

pub const IR_FUNCTION: u32 = 1 << 8;
pub const IR_SKIP_PROLOGUE: u32 = 1 << 15;
pub const IR_START_BR_TARGET: u32 = 1 << 16;
pub const IR_FASTCALL_FUNC: u16 = 0x02; // IR_CC_FASTCALL

/// jit_stub_id (zend_jit_ir.c:299-303), generated from
/// the JIT_STUBS list (zend_jit_ir.c:242-283) in order.
/// The zend_jit_stubs[] table (name/stub/flags) lands
/// with the stub bodies in a later chunk.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum jit_stub_id {
    jit_stub_exception_handler = 0,
    jit_stub_exception_handler_undef,
    jit_stub_exception_handler_free_op2,
    jit_stub_exception_handler_free_op1_op2,
    jit_stub_interrupt_handler,
    jit_stub_leave_function_handler,
    jit_stub_negative_shift,
    jit_stub_mod_by_zero,
    jit_stub_invalid_this,
    jit_stub_undefined_function,
    jit_stub_throw_cannot_pass_by_ref,
    jit_stub_icall_throw,
    jit_stub_leave_throw,
    jit_stub_hybrid_runtime_jit,
    jit_stub_hybrid_profile_jit,
    jit_stub_hybrid_func_hot_counter,
    jit_stub_hybrid_loop_hot_counter,
    jit_stub_hybrid_func_trace_counter,
    jit_stub_hybrid_ret_trace_counter,
    jit_stub_hybrid_loop_trace_counter,
    jit_stub_trace_halt,
    jit_stub_trace_escape,
    jit_stub_trace_exit,
    jit_stub_undefined_offset,
    jit_stub_undefined_key,
    jit_stub_cannot_add_element,
    jit_stub_assign_const,
    jit_stub_assign_tmp,
    jit_stub_assign_var,
    jit_stub_assign_cv_noref,
    jit_stub_assign_cv,
    jit_stub_new_array,
    jit_last_stub,
}

/// `zend_jit_reg_var` (zend_jit_ir.c:305-308).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_reg_var {
    pub ref_: ir_ref,
    pub flags: u32,
}

/// `zend_jit_ctx` (zend_jit_ir.c:310-337, non-ZTS: no
/// tls field). ctx is the first member, so ir_ctx* and
/// zend_jit_ctx* alias exactly as in C.
#[repr(C)]
pub struct zend_jit_ctx {
    pub ctx: ir_ctx,
    pub last_valid_opline: *const zend_op,
    pub use_last_valid_opline: bool,
    pub track_last_valid_opline: bool,
    pub reuse_ip: bool,
    pub _pad0: u8,
    pub delayed_call_level: u32,
    pub b: c_int, // current basic block number or -1
    pub fp: ir_ref,
    pub poly_func_ref: ir_ref,
    pub poly_this_ref: ir_ref,
    pub trace_loop_ref: ir_ref,
    pub return_inputs: ir_ref,
    pub op_array: *const zend_op_array,
    pub current_op_array: *const zend_op_array,
    pub ssa: *mut zend_ssa,
    pub name: *mut zend_string,
    pub bb_start_ref: *mut ir_ref,
    pub bb_predecessors: *mut ir_ref,
    pub bb_edges: *mut ir_ref,
    pub trace: *mut zend_jit_trace_info,
    pub ra: *mut zend_jit_reg_var,
    pub delay_var: c_int,
    pub _pad1: u32,
    pub delay_refs: *mut ir_refs,
    pub eg_exception_addr: ir_ref,
    pub _pad2: u32,
    pub addr_hash: HashTable,
    pub stub_addr: [ir_ref; jit_stub_id::jit_last_stub as usize],
}

pub type zend_reg = i8;

/// `zend_jit_registers_buf` (zend_jit_ir.c:341-348,
/// IR_TARGET_X64).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_registers_buf {
    pub gpr: [u64; 16],
    pub fpr: [f64; 16],
}

/* Keep 32 exit points in a single code block */
pub const ZEND_JIT_EXIT_POINTS_SPACING: u32 = 4; // push byte + short jmp
pub const ZEND_JIT_EXIT_POINTS_PER_GROUP: u32 = 32;


// zend_jit_assign_to_variable (zend_jit_ir.c:349-360)
// and zend_jit_preserve_parent_regs (zend_jit_ir.c:
// 364-366) are static forward declarations whose bodies
// land in later chunks of this module; jit_CONST_FUNC
// (zend_jit_ir.c:362) is defined below.

/// `zend_jit_stub` (zend_jit_ir.c:368-372).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_jit_stub {
    pub name: *const c_char,
    pub stub: Option<unsafe fn(*mut zend_jit_ctx) -> c_int>,
    pub flags: u32,
}

// The C table is a plain static const array.
unsafe impl Sync for zend_jit_stub {}

// JIT_STUBS(JIT_STUB_FORWARD) + zend_jit_stubs[]
// (zend_jit_ir.c:375-383) deferred with the stub bodies.

/// zend_jit_stub_handlers (zend_jit_ir.c:385, non-Windows
/// non-aarch64: fixed array of jit_last_stub entries).
pub static mut zend_jit_stub_handlers: [*mut c_void; jit_stub_id::jit_last_stub as usize] =
    [::core::ptr::null_mut(); jit_stub_id::jit_last_stub as usize];

// The aarch64 veneer block (zend_jit_ir.c:387-484:
// zend_jit_get_veneer/set_veneer/commit_veneers/
// discard_veneers, IR_HAS_VENEERS) is not compiled on
// x86_64, exactly as in the C build.

pub unsafe fn zend_jit_prefer_const_addr_load(
    _jit: *mut zend_jit_ctx,
    addr: usize,
) -> bool {
    // IR_TARGET_X64: prefer loading long constant from memory
    addr > 0xffffffff
}

pub unsafe fn zend_reg_name(reg: i8) -> *const c_char {
    ir_reg_name(
        reg,
        if ir_reg_is_int(reg as i32) {
            IR_LONG as i32
        } else {
            IR_DOUBLE as i32
        },
    )
}

/* IR helpers */

// The ZTS block (zend_jit_get_tsrm_ls_cache / jit_TLS,
// zend_jit_ir.c:506-542) is not compiled in this build.

pub unsafe fn jit_const_addr(jit: *mut zend_jit_ctx, addr: usize) -> ir_ref {
    if addr == 0 {
        return IR_NULL;
    }
    let zv = zend_hash_index_lookup(&raw mut (*jit).addr_hash, addr as zend_ulong);
    if z_type_p(zv) == IS_LONG {
        let ref_ = z_lval_p(zv) as ir_ref;
        debug_assert!(
            (*(*jit).ctx.ir_base.add(ref_ as usize)).opt()
                == ir_opt(IR_ADDR as u32, IR_ADDR as u32) as u16
        );
        ref_
    } else {
        let ref_ = ir_unique_const_addr(&raw mut (*jit).ctx, addr);
        zval_long(zv, ref_ as zend_long);
        ref_
    }
}

pub unsafe fn jit_const_func_proto(
    jit: *mut zend_jit_ctx,
    addr: usize,
    proto: ir_ref,
) -> ir_ref {
    debug_assert!(addr != 0);
    let zv = zend_hash_index_lookup(&raw mut (*jit).addr_hash, addr as zend_ulong);
    if z_type_p(zv) == IS_LONG {
        let ref_ = z_lval_p(zv) as ir_ref;
        debug_assert!(
            (*(*jit).ctx.ir_base.add(ref_ as usize)).opt()
                == ir_opt(IR_FUNC_ADDR as u32, IR_ADDR as u32) as u16
                && (*(*jit).ctx.ir_base.add(ref_ as usize)).proto() as ir_ref == proto
        );
        ref_
    } else {
        let ref_ = ir_unique_const_addr(&raw mut (*jit).ctx, addr);
        let insn = (*jit).ctx.ir_base.add(ref_ as usize);
        // insn->optx = IR_OPT(IR_FUNC_ADDR, IR_ADDR):
        // op/type/inputs_count overlay (ir.h:504).
        (*insn).op = IR_FUNC_ADDR;
        (*insn).type_ = IR_ADDR;
        (*insn).inputs_count = 0;
        // insn->proto = proto (overlays inputs_count)
        (*insn).inputs_count = proto as u16;
        zval_long(zv, ref_ as zend_long);
        ref_
    }
}

pub unsafe fn jit_const_func(jit: *mut zend_jit_ctx, addr: usize, _flags: u16) -> ir_ref {
    // IR_TARGET_X64: proto = 0 (zend_jit_ir.c:588-590)
    let proto = 0;
    jit_const_func_proto(jit, addr, proto)
}

pub unsafe fn jit_const_opcode_handler_func(
    jit: *mut zend_jit_ctx,
    handler: zend_vm_opcode_handler_t,
) -> ir_ref {
    jit_const_func(
        jit,
        handler.map(|f| f as usize).unwrap_or(0),
        IR_FASTCALL_FUNC,
    )
}

pub unsafe fn jit_add_offset(
    jit: *mut zend_jit_ctx,
    mut addr: ir_ref,
    offset: usize,
) -> ir_ref {
    if offset != 0 {
        // ir_ADD_A(addr, ir_CONST_ADDR(offset)):
        // ir_ADD_A is ir_BINARY_OP_A(IR_ADD, ...) =
        // ir_fold2(ctx, IR_OPT(IR_ADD, IR_ADDR), ...)
        // (ir_builder.h:57,84) and ir_CONST_ADDR is
        // jit_CONST_ADDR here (zend_jit_ir.c:101).
        addr = crate::ext_opcache_jit_ir::ir_fold2(
            &raw mut (*jit).ctx,
            ir_opt(crate::ext_opcache_jit_ir::IR_ADD as u32, IR_ADDR as u32),
            addr,
            jit_const_addr(jit, offset),
        );
    }
    addr
}

pub unsafe fn jit_eg_exception(jit: *mut zend_jit_ctx) -> ir_ref {
    // Non-ZTS (zend_jit_ir.c:612-621): &EG(exception) is
    // executor_globals + 960 (measured offsetof).
    let mut ref_ = (*jit).eg_exception_addr;
    if ref_ == 0 {
        ref_ = ir_unique_const_addr(
            &raw mut (*jit).ctx,
            (&raw const executor_globals as usize) + 960,
        );
        (*jit).eg_exception_addr = ref_;
    }
    ref_
}

pub unsafe fn jit_stub_addr(jit: *mut zend_jit_ctx, id: jit_stub_id) -> ir_ref {
    let mut ref_ = (*jit).stub_addr[id as usize];
    if ref_ == 0 {
        ref_ = ir_unique_const_addr(
            &raw mut (*jit).ctx,
            zend_jit_stub_handlers[id as usize] as usize,
        );
        (*jit).stub_addr[id as usize] = ref_;
    }
    ref_
}

pub unsafe fn jit_stub_func_addr(
    jit: *mut zend_jit_ctx,
    id: jit_stub_id,
    _flags: u16,
) -> ir_ref {
    let mut ref_ = (*jit).stub_addr[id as usize];
    if ref_ == 0 {
        ref_ = ir_unique_const_addr(
            &raw mut (*jit).ctx,
            zend_jit_stub_handlers[id as usize] as usize,
        );
        let insn = (*jit).ctx.ir_base.add(ref_ as usize);
        (*insn).op = IR_FUNC_ADDR;
        (*insn).type_ = IR_ADDR;
        (*insn).inputs_count = 0;
        // IR_TARGET_X64: insn->proto = 0
        (*insn).inputs_count = 0;
        (*jit).stub_addr[id as usize] = ref_;
    }
    ref_
}

pub unsafe fn jit_snapshot(jit: *mut zend_jit_ctx, addr: ir_ref) {
    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE && !jit_globals.current_frame.is_null() {
        let ptr = (*(*jit).ctx.ir_base.add(addr as usize)).val().ptr;
        let op_array = &raw const (*(*jit_globals.current_frame).func).op_array;
        let stack_size = ((*op_array).last_var as u32) + (*op_array).t;

        if ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_exception_handler as usize]
            || ptr
                == zend_jit_stub_handlers
                    [jit_stub_id::jit_stub_exception_handler_undef as usize]
            || ptr
                == zend_jit_stub_handlers
                    [jit_stub_id::jit_stub_exception_handler_free_op1_op2 as usize]
            || ptr
                == zend_jit_stub_handlers
                    [jit_stub_id::jit_stub_exception_handler_free_op2 as usize]
            || ptr
                == zend_jit_stub_handlers[jit_stub_id::jit_stub_interrupt_handler as usize]
            || ptr
                == zend_jit_stub_handlers
                    [jit_stub_id::jit_stub_leave_function_handler as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_negative_shift as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_mod_by_zero as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_invalid_this as usize]
            || ptr
                == zend_jit_stub_handlers[jit_stub_id::jit_stub_undefined_function as usize]
            || ptr
                == zend_jit_stub_handlers
                    [jit_stub_id::jit_stub_throw_cannot_pass_by_ref as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_icall_throw as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_leave_throw as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_trace_halt as usize]
            || ptr == zend_jit_stub_handlers[jit_stub_id::jit_stub_trace_escape as usize]
        {
            /* This is a GUARD that trigger exit through a stub code (without deoptimization) */
            return;
        }

        /* Check if we need snapshot entries for polymorphic method call */
        let t = (*jit).trace;
        let mut exit_point: u32 = 0;
        let mut n: u32 = 0;

        if addr < 0 {
            /* addr is not always the address of the *last* exit point,
             * so we can not optimize this to 'exit_point = t->exit_count-1' */
            exit_point = zend_jit_exit_point_by_addr(ptr);
            debug_assert!(exit_point != u32::MAX);
            if (*(*t).exit_info.add(exit_point as usize)).flags & ZEND_JIT_EXIT_METHOD_CALL
                != 0
            {
                n = 2;
            }
        }

        if stack_size != 0 || n != 0 {
            let stack = (*jit_globals.current_frame).stack.as_mut_ptr();
            let mut snapshot_size = stack_size;
            while snapshot_size > 0 {
                let ref_ = stack_ref(stack, snapshot_size - 1);
                if ref_ == 0
                    || ref_ == IR_NULL
                    || (stack_flags(stack, snapshot_size - 1) & ZREG_STORE) != 0
                {
                    snapshot_size -= 1;
                } else {
                    break;
                }
            }
            if snapshot_size != 0 || n != 0 {
                let snapshot = _ir_snapshot(&raw mut (*jit).ctx, (snapshot_size + n) as ir_ref);
                let mut i = 0;
                while i < snapshot_size {
                    let mut ref_ = stack_ref(stack, i);
                    if ref_ == 0
                        || ref_ == IR_NULL
                        || (stack_flags(stack, i) & ZREG_STORE) != 0
                    {
                        ref_ = IR_UNUSED;
                    }
                    _ir_snapshot_set_op(&raw mut (*jit).ctx, snapshot, (i + 1) as ir_ref, ref_);
                    i += 1;
                }
                if n != 0 {
                    _ir_snapshot_set_op(
                        &raw mut (*jit).ctx,
                        snapshot,
                        (snapshot_size + 1) as ir_ref,
                        (*(*t).exit_info.add(exit_point as usize)).poly_func.ref_,
                    );
                    _ir_snapshot_set_op(
                        &raw mut (*jit).ctx,
                        snapshot,
                        (snapshot_size + 2) as ir_ref,
                        (*(*t).exit_info.add(exit_point as usize)).poly_this.ref_,
                    );
                }
            }
        }
    }
}

pub unsafe fn _add_trace_const(t: *mut zend_jit_trace_info, val: i64) -> i32 {
    let mut i: i32 = 0;
    while i < (*t).consts_count as i32 {
        if (*(*t).constants.add(i as usize)).i == val {
            return i;
        }
        i += 1;
    }
    debug_assert!(i < 0x7fffffff);
    (*t).consts_count = (i + 1) as u32;
    (*t).constants = _erealloc(
        (*t).constants as *mut c_void,
        (i + 1) as usize * ::core::mem::size_of::<zend_jit_exit_const>(),
    ) as *mut zend_jit_exit_const;
    (*(*t).constants.add(i as usize)).i = val;
    i
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_duplicate_exit_point(
    ctx: *mut ir_ctx,
    t: *mut zend_jit_trace_info,
    exit_point: u32,
    _snapshot_ref: ir_ref,
) -> u32 {
    let new_exit_point = (*t).exit_count;

    if new_exit_point >= ZEND_JIT_TRACE_MAX_EXITS {
        (*ctx).status = -(zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_TOO_MANY_EXITS as i32);
        return exit_point;
    }

    (*t).exit_count += 1;
    ::core::ptr::copy_nonoverlapping(
        (*t).exit_info.add(exit_point as usize),
        (*t).exit_info.add(new_exit_point as usize),
        1,
    );
    let stack_size = (*(*t).exit_info.add(new_exit_point as usize)).stack_size;
    if stack_size != 0 {
        let stack_offset = (*t).stack_map_size;
        (*t).stack_map_size += stack_size;
        // TODO: reduce number of reallocations ???
        (*t).stack_map = _erealloc(
            (*t).stack_map as *mut c_void,
            (*t).stack_map_size as usize * ::core::mem::size_of::<zend_jit_trace_stack>(),
        ) as *mut zend_jit_trace_stack;
        ::core::ptr::copy_nonoverlapping(
            (*t)
                .stack_map
                .add((*(*t).exit_info.add(new_exit_point as usize)).stack_offset as usize),
            (*t).stack_map.add(stack_offset as usize),
            stack_size as usize,
        );
        (*(*t).exit_info.add(new_exit_point as usize)).stack_offset = stack_offset;
    }
    (*(*t).exit_info.add(new_exit_point as usize)).flags &= !ZEND_JIT_EXIT_FIXED;

    new_exit_point
}

/// zend_jit_trace_stop (zend_jit_internal.h:261-302),
/// generated from the ZEND_JIT_TRACE_STOP list in order.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum zend_jit_trace_stop {
    ZEND_JIT_TRACE_STOP_LOOP = 0,
    ZEND_JIT_TRACE_STOP_RECURSIVE_CALL,
    ZEND_JIT_TRACE_STOP_RECURSIVE_RET,
    ZEND_JIT_TRACE_STOP_RETURN,
    ZEND_JIT_TRACE_STOP_LINK,
    ZEND_JIT_TRACE_STOP_INTERPRETER,
    ZEND_JIT_TRACE_STOP_TRAMPOLINE,
    ZEND_JIT_TRACE_STOP_PROP_HOOK_CALL,
    ZEND_JIT_TRACE_STOP_BAD_FUNC,
    ZEND_JIT_TRACE_STOP_COMPILED,
    ZEND_JIT_TRACE_STOP_ALREADY_DONE,
    ZEND_JIT_TRACE_STOP_ERROR,
    ZEND_JIT_TRACE_STOP_NOT_SUPPORTED,
    ZEND_JIT_TRACE_STOP_EXCEPTION,
    ZEND_JIT_TRACE_STOP_TOO_LONG,
    ZEND_JIT_TRACE_STOP_TOO_DEEP,
    ZEND_JIT_TRACE_STOP_TOO_DEEP_RET,
    ZEND_JIT_TRACE_STOP_DEEP_RECURSION,
    ZEND_JIT_TRACE_STOP_LOOP_UNROLL,
    ZEND_JIT_TRACE_STOP_LOOP_EXIT,
    ZEND_JIT_TRACE_STOP_RECURSION_EXIT,
    ZEND_JIT_TRACE_STOP_BLACK_LIST,
    ZEND_JIT_TRACE_STOP_INNER_LOOP,
    ZEND_JIT_TRACE_STOP_COMPILED_LOOP,
    ZEND_JIT_TRACE_STOP_COMPILER_ERROR,
    ZEND_JIT_TRACE_STOP_NO_SHM,
    ZEND_JIT_TRACE_STOP_TOO_MANY_TRACES,
    ZEND_JIT_TRACE_STOP_TOO_MANY_CHILDREN,
    ZEND_JIT_TRACE_STOP_TOO_MANY_EXITS,
    ZEND_JIT_TRACE_HALT = 0x40,
}

pub unsafe fn zend_jit_resolve_ref_snapshot(
    dest: *mut zend_jit_ref_snapshot,
    ctx: *mut ir_ctx,
    snapshot_ref: ir_ref,
    snapshot: *mut ir_insn,
    op: c_int,
) {
    // ctx->regs[snapshot_ref] is ir_regs (int8_t[4]);
    // C indexes reg_ops[op] for op up to inputs_count,
    // reading into the following entries.
    let reg_ops = (*ctx).regs.add(snapshot_ref as usize) as *const i8;
    debug_assert!(*reg_ops.add(op as usize) != ZREG_NONE);

    let mut reg = *reg_ops.add(op as usize);
    let offset: i32;

    if ir_reg_spilled(reg) {
        reg = (if (*ctx).flags & IR_USE_FRAME_POINTER != 0 {
            IR_REG_FP
        } else {
            IR_REG_SP
        }) | IR_REG_SPILL_LOAD;
        offset = ir_get_spill_slot_offset(ctx, ir_insn_op(snapshot, op));
    } else {
        offset = 0;
    }

    (*dest).reg = reg;
    (*dest).ref_ = offset; // dest->offset
}

/// IR_REG_SPILLED(r) (ir.h:861-862).
pub fn ir_reg_spilled(r: i8) -> bool {
    r & (IR_REG_SPILL_LOAD | IR_REG_SPILL_SPECIAL) != 0
}

pub unsafe fn zend_jit_ref_snapshot_equals(
    a: *const zend_jit_ref_snapshot,
    b: *const zend_jit_ref_snapshot,
) -> bool {
    (*a).reg == (*b).reg && (!ir_reg_spilled((*a).reg) || (*a).ref_ == (*b).ref_)
}

#[no_mangle]
pub unsafe extern "C" fn zend_jit_snapshot_handler(
    ctx: *mut ir_ctx,
    snapshot_ref: ir_ref,
    snapshot: *mut ir_insn,
    mut addr: *mut c_void,
) -> *mut c_void {
    let t = (*(ctx as *mut zend_jit_ctx)).trace;
    let mut n = (*snapshot).inputs_count as ir_ref;

    let mut exit_point = zend_jit_exit_point_by_addr(addr);
    debug_assert!(exit_point < (*t).exit_count);
    let mut exit_flags = (*(*t).exit_info.add(exit_point as usize)).flags;

    if exit_flags & ZEND_JIT_EXIT_METHOD_CALL != 0 {
        let mut func: zend_jit_ref_snapshot = ::core::mem::zeroed();
        let mut this: zend_jit_ref_snapshot = ::core::mem::zeroed();
        zend_jit_resolve_ref_snapshot(&raw mut func, ctx, snapshot_ref, snapshot, n - 1);
        zend_jit_resolve_ref_snapshot(&raw mut this, ctx, snapshot_ref, snapshot, n);

        if exit_flags & ZEND_JIT_EXIT_FIXED != 0
            && (!zend_jit_ref_snapshot_equals(
                &raw const (*(*t).exit_info.add(exit_point as usize)).poly_func,
                &raw const func,
            ) || !zend_jit_ref_snapshot_equals(
                &raw const (*(*t).exit_info.add(exit_point as usize)).poly_this,
                &raw const this,
            ))
        {
            exit_point = zend_jit_duplicate_exit_point(ctx, t, exit_point, snapshot_ref);
            addr = zend_jit_trace_get_exit_addr(exit_point) as *mut c_void;
            exit_flags &= !ZEND_JIT_EXIT_FIXED;
        }
        (*(*t).exit_info.add(exit_point as usize)).poly_func = func;
        (*(*t).exit_info.add(exit_point as usize)).poly_this = this;
        n -= 2;
    }

    let mut i: ir_ref = 2;
    while i <= n {
        let ref_ = ir_insn_op(snapshot, i);
        if ref_ != 0 {
            let reg_ops = (*ctx).regs.add(snapshot_ref as usize) as *const i8;
            let reg = *reg_ops.add(i as usize);
            let var = (i - 2) as u32;

            debug_assert!(
                var < (*(*t).exit_info.add(exit_point as usize)).stack_size
            );
            // C re-evaluates stack_offset+var after a
            // duplicate; recompute slot at each such site.
            let mut slot =
                ((*(*t).exit_info.add(exit_point as usize)).stack_offset + var) as usize;
            if (*(*t).stack_map.add(slot)).flags == ZREG_ZVAL_COPY {
                debug_assert!(reg != ZREG_NONE);
                if exit_flags & ZEND_JIT_EXIT_FIXED != 0
                    && (*(*t).stack_map.add(slot)).reg != ir_reg_num(reg)
                {
                    exit_point =
                        zend_jit_duplicate_exit_point(ctx, t, exit_point, snapshot_ref);
                    addr = zend_jit_trace_get_exit_addr(exit_point) as *mut c_void;
                    exit_flags &= !ZEND_JIT_EXIT_FIXED;
                    slot = ((*(*t).exit_info.add(exit_point as usize)).stack_offset
                        + var) as usize;
                }
                (*(*t).stack_map.add(slot)).reg = ir_reg_num(reg);
            } else if (*(*t).stack_map.add(slot)).flags != ZREG_CONST {
                debug_assert!(
                    (*(*t).stack_map.add(slot)).type_ == IS_LONG
                        || (*(*t).stack_map.add(slot)).type_ == IS_DOUBLE
                );

                if ref_ > 0 {
                    if reg != ZREG_NONE {
                        if reg & IR_REG_SPILL_LOAD != 0 {
                            debug_assert!(reg & IR_REG_SPILL_SPECIAL == 0);
                            /* spill slot on a CPU stack */
                            if exit_flags & ZEND_JIT_EXIT_FIXED != 0
                                && ((*(*t).stack_map.add(slot)).ref_ != ref_
                                    || (*(*t).stack_map.add(slot)).reg != ZREG_NONE
                                    || (*(*t).stack_map.add(slot)).flags & ZREG_SPILL_SLOT
                                        == 0)
                            {
                                exit_point = zend_jit_duplicate_exit_point(
                                    ctx,
                                    t,
                                    exit_point,
                                    snapshot_ref,
                                );
                                addr =
                                    zend_jit_trace_get_exit_addr(exit_point) as *mut c_void;
                                exit_flags &= !ZEND_JIT_EXIT_FIXED;
                                slot = ((*(*t)
                                    .exit_info
                                    .add(exit_point as usize))
                                .stack_offset
                                    + var)
                                    as usize;
                            }
                            (*(*t).stack_map.add(slot)).ref_ = ref_;
                            (*(*t).stack_map.add(slot)).reg = ZREG_NONE;
                            (*(*t).stack_map.add(slot)).flags |= ZREG_SPILL_SLOT;
                        } else if reg & IR_REG_SPILL_SPECIAL != 0 {
                            /* spill slot on a VM stack */
                            if exit_flags & ZEND_JIT_EXIT_FIXED != 0
                                && ((*(*t).stack_map.add(slot)).reg != ZREG_NONE
                                    || (*(*t).stack_map.add(slot)).flags != ZREG_TYPE_ONLY)
                            {
                                exit_point = zend_jit_duplicate_exit_point(
                                    ctx,
                                    t,
                                    exit_point,
                                    snapshot_ref,
                                );
                                addr =
                                    zend_jit_trace_get_exit_addr(exit_point) as *mut c_void;
                                exit_flags &= !ZEND_JIT_EXIT_FIXED;
                                slot = ((*(*t)
                                    .exit_info
                                    .add(exit_point as usize))
                                .stack_offset
                                    + var)
                                    as usize;
                            }
                            (*(*t).stack_map.add(slot)).reg = ZREG_NONE;
                            (*(*t).stack_map.add(slot)).flags = ZREG_TYPE_ONLY;
                        } else {
                            if exit_flags & ZEND_JIT_EXIT_FIXED != 0
                                && ((*(*t).stack_map.add(slot)).reg != ir_reg_num(reg)
                                    || (*(*t).stack_map.add(slot)).flags
                                        & !(ZREG_LOAD | ZREG_STORE | ZREG_LAST_USE)
                                        != 0)
                            {
                                exit_point = zend_jit_duplicate_exit_point(
                                    ctx,
                                    t,
                                    exit_point,
                                    snapshot_ref,
                                );
                                addr =
                                    zend_jit_trace_get_exit_addr(exit_point) as *mut c_void;
                                exit_flags &= !ZEND_JIT_EXIT_FIXED;
                                slot = ((*(*t)
                                    .exit_info
                                    .add(exit_point as usize))
                                .stack_offset
                                    + var)
                                    as usize;
                            }
                            (*(*t).stack_map.add(slot)).reg = ir_reg_num(reg);
                            (*(*t).stack_map.add(slot)).flags &=
                                ZREG_LOAD | ZREG_STORE | ZREG_LAST_USE;
                        }
                    } else {
                        if exit_flags & ZEND_JIT_EXIT_FIXED != 0
                            && ((*(*t).stack_map.add(slot)).reg != ZREG_NONE
                                || (*(*t).stack_map.add(slot)).flags != ZREG_TYPE_ONLY)
                        {
                            exit_point = zend_jit_duplicate_exit_point(
                                ctx,
                                t,
                                exit_point,
                                snapshot_ref,
                            );
                            addr = zend_jit_trace_get_exit_addr(exit_point) as *mut c_void;
                            exit_flags &= !ZEND_JIT_EXIT_FIXED;
                            slot = ((*(*t).exit_info.add(exit_point as usize))
                                .stack_offset
                                + var) as usize;
                        }
                        (*(*t).stack_map.add(slot)).reg = ZREG_NONE;
                        (*(*t).stack_map.add(slot)).flags = ZREG_TYPE_ONLY;
                    }
                } else if exit_flags & ZEND_JIT_EXIT_FIXED == 0 {
                    let idx = _add_trace_const(
                        t,
                        (*(*ctx).ir_base.add(ref_ as usize)).val().i64_,
                    );
                    (*(*t).stack_map.add(slot)).flags = ZREG_CONST;
                    (*(*t).stack_map.add(slot)).ref_ = idx;
                }
            }
        }
        i += 1;
    }
    (*(*t).exit_info.add(exit_point as usize)).flags |= ZEND_JIT_EXIT_FIXED;
    addr
}

pub unsafe fn jit_side_exit(jit: *mut zend_jit_ctx, addr: ir_ref) {
    jit_snapshot(jit, addr);
    _ir_ijmp(&raw mut (*jit).ctx, addr);
}

// ---- zend_jit_trace.c:25-26, 90-134 + zend_jit.c:86-88
// ---- + zend_jit_ir.c:16972-16998 (link dependencies) ----

pub static mut zend_jit_traces: *mut zend_jit_trace_info = ::core::ptr::null_mut();
pub static mut zend_jit_exit_groups: *mut *const c_void = ::core::ptr::null_mut();

pub static mut dasm_buf: *mut c_void = ::core::ptr::null_mut();
pub static mut dasm_end: *mut c_void = ::core::ptr::null_mut();
pub static mut dasm_ptr: *mut *mut c_void = ::core::ptr::null_mut();

// ZEND_JIT_EXIT_NUM is zend_jit_traces[0].exit_count
// (zend_jit_trace.c:29).
unsafe fn zend_jit_exit_num() -> u32 {
    (*zend_jit_traces).exit_count
}
unsafe fn set_zend_jit_exit_num(v: u32) {
    (*zend_jit_traces).exit_count = v;
}

pub unsafe fn zend_jit_trace_allocate_exit_group(n: u32) -> *const c_void {
    let mut size: usize = 0;
    let mut code_buffer = ir_code_buffer {
        start: dasm_buf,
        end: dasm_end,
        pos: *dasm_ptr,
    };

    let entry = ir_emit_exitgroup(
        n,
        ZEND_JIT_EXIT_POINTS_PER_GROUP,
        zend_jit_stub_handlers[jit_stub_id::jit_stub_trace_exit as usize],
        &raw mut code_buffer,
        &raw mut size,
    );

    *dasm_ptr = code_buffer.pos;

    // HAVE_CAPSTONE is not defined in this build: no
    // disasm symbol registration (zend_jit_ir.c:16986-16995).
    entry
}

pub unsafe fn zend_jit_trace_allocate_exit_point(n: u32) -> *const c_void {
    let mut group: *const c_void = ::core::ptr::null();
    if n >= ZEND_JIT_TRACE_MAX_EXITS {
        return ::core::ptr::null();
    }
    loop {
        group = zend_jit_trace_allocate_exit_group(zend_jit_exit_num());
        if group.is_null() {
            return ::core::ptr::null();
        }
        *zend_jit_exit_groups
            .add((zend_jit_exit_num() / ZEND_JIT_EXIT_POINTS_PER_GROUP) as usize) = group;
        set_zend_jit_exit_num(zend_jit_exit_num() + ZEND_JIT_EXIT_POINTS_PER_GROUP);
        if n < zend_jit_exit_num() {
            break;
        }
    }
    (group as *const u8).add(
        ((n % ZEND_JIT_EXIT_POINTS_PER_GROUP) * ZEND_JIT_EXIT_POINTS_SPACING) as usize,
    ) as *const c_void
}

pub unsafe fn zend_jit_trace_get_exit_addr(n: u32) -> *const c_void {
    if n >= zend_jit_exit_num() {
        return zend_jit_trace_allocate_exit_point(n);
    }
    (*zend_jit_exit_groups.add((n / ZEND_JIT_EXIT_POINTS_PER_GROUP) as usize) as *const u8)
        .add(((n % ZEND_JIT_EXIT_POINTS_PER_GROUP) * ZEND_JIT_EXIT_POINTS_SPACING) as usize)
        as *const c_void
}

pub unsafe fn zend_jit_exit_point_by_addr(addr: *const c_void) -> u32 {
    let n = (zend_jit_exit_num() + (ZEND_JIT_EXIT_POINTS_PER_GROUP - 1))
        / ZEND_JIT_EXIT_POINTS_PER_GROUP;
    let mut i = 0;
    while i < n {
        let group = *zend_jit_exit_groups.add(i as usize) as *const u8;
        if (addr as *const u8) >= group
            && (addr as *const u8)
                <= group.add(
                    ((ZEND_JIT_EXIT_POINTS_PER_GROUP - 1) * ZEND_JIT_EXIT_POINTS_SPACING)
                        as usize,
                )
        {
            return (i * ZEND_JIT_EXIT_POINTS_PER_GROUP)
                + (((addr as usize) - (group as usize))
                    / ZEND_JIT_EXIT_POINTS_SPACING as usize) as u32;
        }
        i += 1;
    }
    u32::MAX // (uint32_t)-1
}

// ---- zend_jit_ir.c:916-1948 (chunk 2: PHP JIT helpers) ----
//
// Builder macro mapping (ir_builder.h + zend_jit_ir.c
// redefinitions): _ir_CTX is &jit->ctx, ir_CONST_ADDR is
// jit_const_addr, ir_CONST_FC_FUNC is jit_const_func
// with IR_FASTCALL_FUNC, ir_ADD_OFFSET is
// jit_add_offset, ir_BINARY_OP/ir_CMP_OP are ir_fold2
// with IR_OPT(op, type), ir_LOAD_t/ir_STORE/ir_RLOAD_t/
// ir_RSTORE/ir_CALL/ir_CALL_1/ir_IF/ir_IF_TRUE/
// ir_IF_FALSE/ir_GUARD/ir_GUARD_NOT/ir_PHI_2 are the
// _ir_* functions, ir_END_list assigns back,
// ir_MERGE_WITH_EMPTY_FALSE is END + IF_FALSE + MERGE_2.

extern "C" {
    fn _emalloc(size: usize) -> *mut c_void;
    fn _emalloc_32() -> *mut c_void;
    fn _efree(ptr: *mut c_void);
    fn _efree_32(ptr: *mut c_void);
    fn zend_array_destroy(ht: *mut HashTable);
    fn zend_objects_store_del(obj: *mut c_void);
    fn rc_dtor_func(p: *mut c_void);
    fn gc_possible_root(p: *mut c_void);
}

/// zend_jit_array_free (zend_jit_helpers.c:2794) lands
/// with the helpers chunk; loud abort stub until then
/// (round-580 pattern), never a silent no-op.
#[no_mangle]
pub unsafe extern "C" fn zend_jit_array_free(_ht: *mut HashTable) {
    extern "C" {
        fn abort() -> !;
    }
    abort()
}

unsafe fn jctx(jit: *mut zend_jit_ctx) -> *mut ir_ctx {
    &raw mut (*jit).ctx
}
unsafe fn binop(jit: *mut zend_jit_ctx, op: u8, type_: u8, a: ir_ref, b: ir_ref) -> ir_ref {
    ir_fold2(jctx(jit), ir_opt(op as u32, type_ as u32), a, b)
}
unsafe fn cmpop(jit: *mut zend_jit_ctx, op: u8, a: ir_ref, b: ir_ref) -> ir_ref {
    binop(jit, op, IR_BOOL, a, b)
}
unsafe fn merge_with_empty_false(jit: *mut zend_jit_ctx, if_ref: ir_ref) {
    let end = _ir_end(jctx(jit));
    _ir_if_false(jctx(jit), if_ref);
    _ir_merge_2(jctx(jit), end, _ir_end(jctx(jit)));
}

// zend_execute_data field offsets (measured): opline@0,
// call@8, prev_execute_data@48. jit_EX(field) is
// jit_CALL(jit_FP(jit), field); jit_CALL adds the offset.
pub const EX_OPLINE_OFFSET: usize = 0;
pub const EX_CALL_OFFSET: usize = 8;
pub const EX_PREV_EXECUTE_DATA_OFFSET: usize = 48;

pub unsafe fn jit_call(jit: *mut zend_jit_ctx, call: ir_ref, offset: usize) -> ir_ref {
    jit_add_offset(jit, call, offset)
}
pub unsafe fn jit_ex(jit: *mut zend_jit_ctx, offset: usize) -> ir_ref {
    let fp = jit_fp(jit);
    jit_call(jit, fp, offset)
}
pub unsafe fn jit_rx(jit: *mut zend_jit_ctx, offset: usize) -> ir_ref {
    let ip = jit_ip(jit);
    jit_call(jit, ip, offset)
}

pub unsafe fn jit_emalloc(
    jit: *mut zend_jit_ctx,
    size: usize,
    _op_array: *const zend_op_array,
    _opline: *const zend_op,
) -> ir_ref {
    // HAVE_BUILTIN_CONSTANT_P, non-debug branch.
    if size > 24 && size <= 32 {
        _ir_call(
            jctx(jit),
            IR_ADDR as ir_type,
            jit_const_func(jit, _emalloc_32 as usize, IR_FASTCALL_FUNC),
        )
    } else {
        let arg = jit_const_addr(jit, size);
        let func = jit_const_func(jit, _emalloc as usize, IR_FASTCALL_FUNC);
        _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, arg)
    }
}

pub unsafe fn jit_efree(
    jit: *mut zend_jit_ctx,
    ptr: ir_ref,
    size: usize,
    _op_array: *const zend_op_array,
    _opline: *const zend_op,
) -> ir_ref {
    if size > 24 && size <= 32 {
        let func = jit_const_func(jit, _efree_32 as usize, IR_FASTCALL_FUNC);
        _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, ptr)
    } else {
        let func = jit_const_func(jit, _efree as usize, IR_FASTCALL_FUNC);
        _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, ptr)
    }
}

pub unsafe fn jit_fp(jit: *mut zend_jit_ctx) -> ir_ref {
    debug_assert!(ctx_control(jctx(jit)) != 0);
    if (*jit).fp == IR_UNUSED {
        /* Emit "RLOAD FP" once for basic block */
        (*jit).fp = _ir_rload(jctx(jit), IR_ADDR as ir_type, ZREG_FP as ir_ref);
    } else {
        let mut ref_ = ctx_control(jctx(jit));
        loop {
            if ref_ == (*jit).fp {
                break;
            }
            let insn = (*jit).ctx.ir_base.add(ref_ as usize);
            if (*insn).op >= IR_START || (*insn).op == IR_CALL {
                (*jit).fp = _ir_rload(jctx(jit), IR_ADDR as ir_type, ZREG_FP as ir_ref);
                break;
            }
            ref_ = (*insn).op1;
        }
    }
    (*jit).fp
}

pub unsafe fn jit_store_fp(jit: *mut zend_jit_ctx, ref_: ir_ref) {
    _ir_rstore(jctx(jit), ZREG_FP as ir_ref, ref_);
    (*jit).fp = IR_UNUSED;
}

pub unsafe fn jit_ip(jit: *mut zend_jit_ctx) -> ir_ref {
    _ir_rload(jctx(jit), IR_ADDR as ir_type, ZREG_IP as ir_ref)
}

pub unsafe fn jit_store_ip(jit: *mut zend_jit_ctx, ref_: ir_ref) {
    _ir_rstore(jctx(jit), ZREG_IP as ir_ref, ref_);
}

pub unsafe fn jit_ip32(jit: *mut zend_jit_ctx) -> ir_ref {
    _ir_rload(jctx(jit), IR_U32 as ir_type, ZREG_IP as ir_ref)
}

pub unsafe fn jit_load_ip_addr(jit: *mut zend_jit_ctx, target: *const zend_op) {
    let addr = jit_const_addr(jit, target as usize);
    jit_store_ip(jit, addr);
}

pub unsafe fn zend_jit_track_last_valid_opline(jit: *mut zend_jit_ctx) {
    (*jit).use_last_valid_opline = false;
    (*jit).track_last_valid_opline = true;
}

pub unsafe fn zend_jit_use_last_valid_opline(jit: *mut zend_jit_ctx) {
    if (*jit).track_last_valid_opline {
        (*jit).use_last_valid_opline = true;
        (*jit).track_last_valid_opline = false;
    }
}

pub unsafe fn zend_jit_trace_uses_initial_ip(jit: *mut zend_jit_ctx) -> bool {
    (*jit).use_last_valid_opline
}

pub unsafe fn zend_jit_set_last_valid_opline(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
) {
    if !(*jit).reuse_ip {
        (*jit).track_last_valid_opline = true;
        (*jit).last_valid_opline = opline;
    }
}

pub unsafe fn zend_jit_reset_last_valid_opline(jit: *mut zend_jit_ctx) {
    (*jit).track_last_valid_opline = false;
    (*jit).last_valid_opline = ::core::ptr::null();
}

pub unsafe fn zend_jit_start_reuse_ip(jit: *mut zend_jit_ctx) {
    zend_jit_reset_last_valid_opline(jit);
    (*jit).reuse_ip = true;
}

pub unsafe fn zend_jit_reuse_ip(jit: *mut zend_jit_ctx) -> c_int {
    if !(*jit).reuse_ip {
        zend_jit_start_reuse_ip(jit);
        // RX = EX(call);
        let ex_call = jit_ex(jit, EX_CALL_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_call);
        jit_store_ip(jit, val);
    }
    1
}

pub unsafe fn zend_jit_stop_reuse_ip(jit: *mut zend_jit_ctx) {
    (*jit).reuse_ip = false;
}

pub unsafe fn zend_jit_save_call_chain(
    jit: *mut zend_jit_ctx,
    call_level: u32,
) -> c_int {
    let call: ir_ref;
    if call_level == 1 {
        call = IR_NULL;
    } else {
        let ex_call = jit_ex(jit, EX_CALL_OFFSET);
        call = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_call);
    }
    let rx = jit_ip(jit);
    // call->prev_execute_data = call;
    let prev = jit_call(jit, rx, EX_PREV_EXECUTE_DATA_OFFSET);
    _ir_store(jctx(jit), prev, call);
    // EX(call) = call;
    let ex_call = jit_ex(jit, EX_CALL_OFFSET);
    _ir_store(jctx(jit), ex_call, rx);
    (*jit).delayed_call_level = 0;
    delayed_call_chain = false;
    1
}

pub unsafe fn zend_jit_set_ip(
    jit: *mut zend_jit_ctx,
    target: *const zend_op,
) -> c_int {
    if (*jit).delayed_call_level != 0 {
        if zend_jit_save_call_chain(jit, (*jit).delayed_call_level) == 0 {
            return 0;
        }
    }
    if !(*jit).last_valid_opline.is_null() {
        zend_jit_use_last_valid_opline(jit);
        if (*jit).last_valid_opline != target {
            let mut ref_ = jit_ip(jit);
            if target > (*jit).last_valid_opline {
                ref_ = jit_add_offset(
                    jit,
                    ref_,
                    target as usize - (*jit).last_valid_opline as usize,
                );
            } else {
                let diff = jit_const_addr(
                    jit,
                    (*jit).last_valid_opline as usize - target as usize,
                );
                ref_ = binop(jit, IR_SUB, IR_ADDR, ref_, diff);
            }
            jit_store_ip(jit, ref_);
        }
    } else {
        jit_load_ip_addr(jit, target);
    }
    (*jit).reuse_ip = false;
    zend_jit_set_last_valid_opline(jit, target);
    1
}

pub unsafe fn jit_set_ex_opline(jit: *mut zend_jit_ctx, target: *const zend_op) {
    if (*jit).last_valid_opline == target {
        zend_jit_use_last_valid_opline(jit);
        // EX(opline) = opline
        let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
        let ip = jit_ip(jit);
        _ir_store(jctx(jit), ex_opline, ip);
    } else {
        let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
        let addr = jit_const_addr(jit, target as usize);
        _ir_store(jctx(jit), ex_opline, addr);
    }
}

pub unsafe fn jit_zval_addr(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_MEM_ZVAL {
        let reg: ir_ref;
        if z_reg(addr) == ZREG_FP {
            reg = jit_fp(jit);
        } else if z_reg(addr) == ZREG_RX {
            reg = jit_ip(jit);
        } else {
            unreachable!()
        }
        jit_add_offset(jit, reg, z_offset(addr) as usize)
    } else if z_mode(addr) == IS_REF_ZVAL {
        z_ir_ref(addr) as ir_ref
    } else {
        debug_assert!(z_mode(addr) == IS_CONST_ZVAL);
        jit_const_addr(jit, z_zv(addr) as usize)
    }
}

pub unsafe fn jit_z_type_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    // offsetof(zval, u1.v.type) == 8
    let a = jit_add_offset(jit, ref_, 8);
    _ir_load(jctx(jit), IR_U8 as ir_type, a)
}

pub unsafe fn jit_z_type(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_CONST_ZVAL {
        ir_const_u8(jctx(jit), z_type_p(z_zv(addr)))
    } else if z_mode(addr) == IS_MEM_ZVAL {
        let reg: ir_ref;
        debug_assert!(z_mode(addr) == IS_MEM_ZVAL);
        if z_reg(addr) == ZREG_FP {
            reg = jit_fp(jit);
        } else if z_reg(addr) == ZREG_RX {
            reg = jit_ip(jit);
        } else {
            unreachable!()
        }
        let a = jit_add_offset(jit, reg, z_offset(addr) as usize + 8);
        _ir_load(jctx(jit), IR_U8 as ir_type, a)
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_z_type_ref(jit, a)
    }
}

pub unsafe fn jit_z_type_flags_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    // offsetof(zval, u1.v.type_flags) == 9
    let a = jit_add_offset(jit, ref_, 9);
    _ir_load(jctx(jit), IR_U8 as ir_type, a)
}

pub unsafe fn jit_z_type_flags(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_CONST_ZVAL {
        // Z_TYPE_FLAGS_P(zv) == zv->u1.v.type_flags
        ir_const_u8(jctx(jit), (*z_zv(addr)).u1.v.type_flags)
    } else if z_mode(addr) == IS_MEM_ZVAL {
        let reg: ir_ref;
        debug_assert!(z_mode(addr) == IS_MEM_ZVAL);
        if z_reg(addr) == ZREG_FP {
            reg = jit_fp(jit);
        } else if z_reg(addr) == ZREG_RX {
            reg = jit_ip(jit);
        } else {
            unreachable!()
        }
        let a = jit_add_offset(jit, reg, z_offset(addr) as usize + 9);
        _ir_load(jctx(jit), IR_U8 as ir_type, a)
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_z_type_flags_ref(jit, a)
    }
}

pub unsafe fn jit_z_type_info_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    // offsetof(zval, u1.type_info) == 8
    let a = jit_add_offset(jit, ref_, 8);
    _ir_load(jctx(jit), IR_U32 as ir_type, a)
}

pub unsafe fn jit_z_type_info(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_CONST_ZVAL {
        ir_const_u32(jctx(jit), (*z_zv(addr)).u1.type_info)
    } else if z_mode(addr) == IS_MEM_ZVAL {
        let reg: ir_ref;
        debug_assert!(z_mode(addr) == IS_MEM_ZVAL);
        if z_reg(addr) == ZREG_FP {
            reg = jit_fp(jit);
        } else if z_reg(addr) == ZREG_RX {
            reg = jit_ip(jit);
        } else {
            unreachable!()
        }
        let a = jit_add_offset(jit, reg, z_offset(addr) as usize + 8);
        _ir_load(jctx(jit), IR_U32 as ir_type, a)
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_z_type_info_ref(jit, a)
    }
}

pub unsafe fn jit_set_z_type_info_ref(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
    type_info: ir_ref,
) {
    let a = jit_add_offset(jit, ref_, 8);
    _ir_store(jctx(jit), a, type_info);
}

pub unsafe fn jit_set_z_type_info_ex(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    type_info: ir_ref,
) {
    if z_mode(addr) == IS_MEM_ZVAL {
        let reg: ir_ref;
        debug_assert!(z_mode(addr) == IS_MEM_ZVAL);
        if z_reg(addr) == ZREG_FP {
            reg = jit_fp(jit);
        } else if z_reg(addr) == ZREG_RX {
            reg = jit_ip(jit);
        } else {
            unreachable!()
        }
        let a = jit_add_offset(jit, reg, z_offset(addr) as usize + 8);
        _ir_store(jctx(jit), a, type_info);
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_set_z_type_info_ref(jit, a, type_info);
    }
}

pub unsafe fn jit_set_z_type_info(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    type_info: u32,
) {
    if type_info < IS_STRING as u32
        && z_mode(addr) == IS_MEM_ZVAL
        && z_reg(addr) == ZREG_FP
        && !jit_globals.current_frame.is_null()
        && stack_mem_type(
            &raw mut (*jit_globals.current_frame).stack as *mut zend_jit_trace_stack,
            ex_var_to_num(z_offset(addr)),
        ) as u32
            == type_info
    {
        /* type is already set */
        return;
    }
    let v = ir_const_u32(jctx(jit), type_info);
    jit_set_z_type_info_ex(jit, addr, v);
}

pub unsafe fn jit_if_z_type_ref(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
    type_: ir_ref,
) -> ir_ref {
    let t = jit_z_type_ref(jit, ref_);
    let c = cmpop(jit, IR_EQ, t, type_);
    _ir_if(jctx(jit), c)
}

pub unsafe fn jit_if_z_type(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    type_: u8,
) -> ir_ref {
    debug_assert!(type_ != IS_UNDEF);
    let v = ir_const_u8(jctx(jit), type_);
    let t = jit_z_type(jit, addr);
    let c = cmpop(jit, IR_EQ, t, v);
    _ir_if(jctx(jit), c)
}

pub unsafe fn jit_if_not_z_type(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    type_: u8,
) -> ir_ref {
    let mut ref_ = jit_z_type(jit, addr);
    if type_ != IS_UNDEF {
        let v = ir_const_u8(jctx(jit), type_);
        ref_ = cmpop(jit, IR_NE, ref_, v);
    }
    _ir_if(jctx(jit), ref_)
}

pub unsafe fn jit_guard_z_type(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    type_: u8,
    exit_addr: *const c_void,
) {
    let ref_ = jit_z_type(jit, addr);
    if type_ != IS_UNDEF {
        let v = ir_const_u8(jctx(jit), type_);
        let c = cmpop(jit, IR_EQ, ref_, v);
        let e = jit_const_addr(jit, exit_addr as usize);
        _ir_guard(jctx(jit), c, e);
    } else {
        let e = jit_const_addr(jit, exit_addr as usize);
        _ir_guard_not(jctx(jit), ref_, e);
    }
}

pub unsafe fn jit_guard_not_z_type(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    type_: u8,
    exit_addr: *const c_void,
) {
    let mut ref_ = jit_z_type(jit, addr);
    if type_ != IS_UNDEF {
        let v = ir_const_u8(jctx(jit), type_);
        ref_ = cmpop(jit, IR_NE, ref_, v);
    }
    let e = jit_const_addr(jit, exit_addr as usize);
    _ir_guard(jctx(jit), ref_, e);
}

pub unsafe fn jit_if_refcounted(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
) -> ir_ref {
    let f = jit_z_type_flags(jit, addr);
    _ir_if(jctx(jit), f)
}

pub unsafe fn jit_if_collectable_ref(
    jit: *mut zend_jit_ctx,
    addr_ref: ir_ref,
) -> ir_ref {
    let v = ir_const_u8(jctx(jit), IS_TYPE_COLLECTABLE);
    let f = jit_z_type_flags_ref(jit, addr_ref);
    let a = binop(jit, IR_AND, IR_U8, f, v);
    _ir_if(jctx(jit), a)
}

pub unsafe fn jit_z_lval_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    _ir_load(jctx(jit), IR_I64 as ir_type, ref_)
}

pub unsafe fn jit_z_dval_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    _ir_load(jctx(jit), IR_DOUBLE as ir_type, ref_)
}

pub unsafe fn zend_jit_spilling_may_cause_conflict(
    jit: *mut zend_jit_ctx,
    var: c_int,
    val: ir_ref,
) -> bool {
    let base = (*jit).ctx.ir_base;
    if (*base.add(val as usize)).op == IR_RLOAD {
        /* Deoptimization */
        return false;
    }
    if (*(*jit).ssa).vars.add(var as usize).read().var
        < (*(*jit).current_op_array).last_var
    {
        /* IS_CV */
        let ssa_var = &*(*(*jit).ssa).vars.add(var as usize);
        if (*base.add(val as usize)).op == IR_LOAD
            && (*base.add((*base.add(val as usize)).op2 as usize)).op
                == crate::ext_opcache_jit_ir::IR_ADD
            && (*base.add(
                (*base.add((*base.add(val as usize)).op2 as usize)).op1 as usize,
            ))
            .op
                == IR_RLOAD
            && (*base.add(
                (*base.add((*base.add(val as usize)).op2 as usize)).op1 as usize,
            ))
            .op2
                == ZREG_FP as ir_ref
            && (*base.add((*base.add(val as usize)).op2 as usize)).op2 < 0
            && (*base
                .add((*base.add((*base.add(val as usize)).op2 as usize)).op2 as usize))
            .val()
            .u64_ as usize
                != ex_num_to_var(ssa_var.var) as usize
            && ex_var_to_num(
                (*base.add(
                    (*base.add((*base.add(val as usize)).op2 as usize)).op2 as usize,
                ))
                .val()
                .u64_ as u32,
            ) < (*(*jit).current_op_array).last_var as u32
        {
            /* binding between different CVs may cause spill conflict */
            return true;
        } else if ssa_var.definition >= 0
            && (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op1_def == var
            && (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op1_use >= 0
            && (*(*jit).ssa)
                .vars
                .add(
                    (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op1_use
                        as usize,
                )
                .read()
                .no_val()
            && !(*(*jit).ssa)
                .vars
                .add(
                    (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op1_use
                        as usize,
                )
                .read()
                .definition_phi
                .is_null()
            && ((*(*(*jit).ssa).cfg.blocks.add(
                (*(*(*jit).ssa)
                    .vars
                    .add(
                        (*(*jit).ssa)
                            .ops
                            .add(ssa_var.definition as usize)
                            .read()
                            .op1_use as usize,
                    )
                    .read()
                    .definition_phi)
                    .block as usize,
            ))
            .flags
                & ZEND_BB_LOOP_HEADER
                != 0)
        {
            /* Avoid moving spill store out of loop */
            return true;
        } else if ssa_var.definition >= 0
            && (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op1_def == var
            && (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op1_use >= 0
            && (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op2_use >= 0
            && (*(*jit).ra.add(
                (*(*jit).ssa).ops.add(ssa_var.definition as usize).read().op2_use
                    as usize,
            ))
            .ref_
                == val
        {
            /* Avoid spill conflict between of ASSIGN.op1_def and ASSIGN.op1_use */
            return true;
        }
        return false;
    }
    true
}

pub unsafe fn zend_jit_def_reg(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    mut val: ir_ref,
) {
    debug_assert!(z_mode(addr) == IS_REG);
    let var = z_ssa_var(addr) as c_int;
    if var == (*jit).delay_var {
        ir_refs_add((*jit).delay_refs, val);
        return;
    }
    debug_assert!(
        !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL
    );
    /* Negative "var" has special meaning for IR */
    if val > 0 {
        if !(*jit).ctx.binding.is_null() {
            let old = ir_binding_find(jctx(jit), val);
            if old != 0
                && old
                    != -(ex_num_to_var(
                        (*(*(*jit).ssa).vars.add(var as usize)).var,
                    ) as ir_ref)
            {
                val = ir_emit2(
                    jctx(jit),
                    ir_opt(
                        IR_COPY as u32,
                        (*(*jit).ctx.ir_base.add(val as usize)).type_ as u32,
                    ),
                    val,
                    1,
                );
            }
        }
        if !zend_jit_spilling_may_cause_conflict(jit, var, val) {
            val = ir_bind(
                jctx(jit),
                -(ex_num_to_var((*(*(*jit).ssa).vars.add(var as usize)).var)
                    as ir_ref),
                val,
            );
        }
    }
    (*(*jit).ra.add(var as usize)).ref_ = val;
    if (*(*jit).ra.add(var as usize)).flags & ZREG_FORWARD as u32 != 0 {
        let mut phi = (*(*(*jit).ssa).vars.add(var as usize)).phi_use_chain;
        (*(*jit).ra.add(var as usize)).flags &= !(ZREG_FORWARD as u32);
        while !phi.is_null() {
            let mut dst_phi = phi;
            let mut src_var = var;
            if (*dst_phi).pi >= 0 {
                (*(*jit).ra.add(src_var as usize)).ref_ = val;
                src_var = (*dst_phi).ssa_var;
                if (*(*jit).ra.add(src_var as usize)).flags & ZREG_FORWARD as u32 == 0
                    || (!(*jit).bb_start_ref.is_null()
                        && *(*jit).bb_start_ref.add((*dst_phi).block as usize) == 0)
                {
                    phi = zend_ssa_next_use_phi((*jit).ssa, var, phi);
                    continue;
                }
                dst_phi = (*(*(*jit).ssa).vars.add(src_var as usize)).phi_use_chain;
                debug_assert!(!dst_phi.is_null());
                debug_assert!(zend_ssa_next_use_phi((*jit).ssa, src_var, dst_phi).is_null());
                (*(*jit).ra.add(src_var as usize)).flags &= !(ZREG_FORWARD as u32);
            }
            if (*(*jit).ra.add((*dst_phi).ssa_var as usize)).ref_ > 0 {
                let phi_insn = (*jit)
                    .ctx
                    .ir_base
                    .add((*(*jit).ra.add((*dst_phi).ssa_var as usize)).ref_ as usize);
                if (*phi_insn).op == IR_PHI {
                    let bb = &*(*(*jit).ssa).cfg.blocks.add((*dst_phi).block as usize);
                    let n = bb.predecessors_count;
                    let mut j = 0;
                    while j < n {
                        if *(*dst_phi).sources.add(j as usize) == src_var {
                            // phi_insn->ops[2 + j] (ir.h ops overlay)
                            let q = (phi_insn as *mut ir_ref).add(2 + j as usize);
                            *q = val;
                        }
                        j += 1;
                    }
                }
            }
            phi = zend_ssa_next_use_phi((*jit).ssa, var, phi);
        }
    }
}

pub unsafe fn zend_jit_use_reg(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
) -> ir_ref {
    let var = z_ssa_var(addr) as c_int;
    debug_assert!(z_mode(addr) == IS_REG);
    debug_assert!(!(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ != 0);
    if (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
        debug_assert!((*(*jit).ra.add(var as usize)).flags & ZREG_LOAD as u32 != 0);
        let mem_addr = zend_addr_mem_zval(
            ZREG_FP as i32,
            ex_num_to_var((*(*(*jit).ssa).vars.add(var as usize)).var) as usize,
        );
        let ref_: ir_ref;
        if (*(*(*jit).ssa).var_info.add(var as usize)).type_ & MAY_BE_ANY
            == MAY_BE_LONG
        {
            let a = jit_zval_addr(jit, mem_addr);
            ref_ = jit_z_lval_ref(jit, a);
        } else if (*(*(*jit).ssa).var_info.add(var as usize)).type_ & MAY_BE_ANY
            == MAY_BE_DOUBLE
        {
            let a = jit_zval_addr(jit, mem_addr);
            ref_ = jit_z_dval_ref(jit, a);
        } else {
            unreachable!()
        }
        zend_jit_def_reg(jit, addr, ref_);
        return ref_;
    }
    (*(*jit).ra.add(z_ssa_var(addr) as usize)).ref_
}

pub unsafe fn zend_jit_gen_pi(jit: *mut zend_jit_ctx, phi: *mut zend_ssa_phi) {
    let src_var = *(*phi).sources.add(0);
    let dst_var = (*phi).ssa_var;
    debug_assert!((*phi).pi >= 0);
    debug_assert!((*(*jit).ra.add(dst_var as usize)).flags & ZREG_LOAD as u32 == 0);
    debug_assert!((*(*jit).ra.add(src_var as usize)).ref_ != 0);
    if (*(*jit).ra.add(src_var as usize)).ref_ == IR_NULL {
        /* Not defined yet */
        if (*(*(*jit).ssa).vars.add(dst_var as usize)).use_chain < 0
            && !(*(*(*jit).ssa).vars.add(dst_var as usize))
                .phi_use_chain
                .is_null()
        {
            let phi2 = (*(*(*jit).ssa).vars.add(dst_var as usize)).phi_use_chain;
            if zend_ssa_next_use_phi((*jit).ssa, dst_var, phi2).is_null() {
                /* This is a Pi forwarded to Phi */
                (*(*jit).ra.add(src_var as usize)).flags |= ZREG_FORWARD as u32;
                return;
            }
        }
        debug_assert!(false);
    }
    /* Reuse register */
    let v = zend_jit_use_reg(jit, zend_addr_reg(src_var));
    zend_jit_def_reg(jit, zend_addr_reg(dst_var), v);
}

pub unsafe fn zend_jit_gen_phi(jit: *mut zend_jit_ctx, phi: *mut zend_ssa_phi) {
    let dst_var = (*phi).ssa_var;
    let bb = &*(*(*jit).ssa).cfg.blocks.add((*phi).block as usize);
    let n = bb.predecessors_count;
    let type_: u8 =
        if (*(*(*jit).ssa).var_info.add((*phi).ssa_var as usize)).type_ & MAY_BE_LONG
            != 0
        {
            IR_I64
        } else {
            IR_DOUBLE
        };
    let merge = *(*jit).bb_start_ref.add((*phi).block as usize);
    let old_insns_count = (*jit).ctx.insns_count;
    let mut same_src_ref: ir_ref = IR_UNUSED;
    let mut phi_inputs_are_the_same = true;
    debug_assert!((*phi).pi < 0);
    debug_assert!((*(*jit).ra.add(dst_var as usize)).flags & ZREG_LOAD as u32 == 0);
    debug_assert!(merge != 0);
    debug_assert!(
        (*(*jit).ctx.ir_base.add(merge as usize)).op == IR_MERGE
            || (*(*jit).ctx.ir_base.add(merge as usize)).op == IR_LOOP_BEGIN
    );
    debug_assert!(
        n == (*(*jit).ctx.ir_base.add(merge as usize)).inputs_count as c_int
    );
    let mut ref_ = ir_emit_n(
        jctx(jit),
        ir_opt(IR_PHI as u32, type_ as u32),
        n + 1,
    );
    ir_set_op(jctx(jit), ref_, 1, merge);
    let mut i = 0;
    while i < n {
        let src_var = *(*phi).sources.add(i as usize);
        debug_assert!((*(*jit).ra.add(src_var as usize)).ref_ != 0);
        if (*(*jit).ra.add(src_var as usize)).ref_ == IR_NULL {
            (*(*jit).ra.add(src_var as usize)).flags |= ZREG_FORWARD as u32;
            phi_inputs_are_the_same = false;
        } else {
            let src_ref = zend_jit_use_reg(jit, zend_addr_reg(src_var));
            if i == 0 {
                same_src_ref = src_ref;
            } else if same_src_ref != src_ref {
                phi_inputs_are_the_same = false;
            }
            ir_set_op(jctx(jit), ref_, i + 2, src_ref);
        }
        i += 1;
    }
    if phi_inputs_are_the_same {
        ref_ = same_src_ref;
        (*jit).ctx.insns_count = old_insns_count;
    }
    zend_jit_def_reg(jit, zend_addr_reg(dst_var), ref_);
}

pub unsafe fn jit_z_lval(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_CONST_ZVAL {
        ir_const_i64(jctx(jit), z_lval_p(z_zv(addr)))
    } else if z_mode(addr) == IS_REG {
        zend_jit_use_reg(jit, addr)
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_z_lval_ref(jit, a)
    }
}

pub unsafe fn jit_set_z_lval(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    lval: ir_ref,
) {
    if z_mode(addr) == IS_REG {
        zend_jit_def_reg(jit, addr, lval);
    } else {
        let a = jit_zval_addr(jit, addr);
        _ir_store(jctx(jit), a, lval);
    }
}

// SIZEOF_ZEND_LONG == 8: jit_Z_W2 / jit_set_Z_W2 are not
// compiled (zend_jit_ir.c:1561-1575).

pub unsafe fn jit_z_dval(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_CONST_ZVAL {
        ir_const_double(jctx(jit), (*z_zv(addr)).value.dval)
    } else if z_mode(addr) == IS_REG {
        zend_jit_use_reg(jit, addr)
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_z_dval_ref(jit, a)
    }
}

pub unsafe fn jit_set_z_dval(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    dval: ir_ref,
) {
    if z_mode(addr) == IS_REG {
        zend_jit_def_reg(jit, addr, dval);
    } else {
        let a = jit_zval_addr(jit, addr);
        _ir_store(jctx(jit), a, dval);
    }
}

pub unsafe fn jit_z_ptr_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    _ir_load(jctx(jit), IR_ADDR as ir_type, ref_)
}

pub unsafe fn jit_z_ptr(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> ir_ref {
    if z_mode(addr) == IS_CONST_ZVAL {
        jit_const_addr(jit, (*z_zv(addr)).value.ptr as usize)
    } else {
        let a = jit_zval_addr(jit, addr);
        jit_z_ptr_ref(jit, a)
    }
}

pub unsafe fn jit_set_z_ptr(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    ptr: ir_ref,
) {
    let a = jit_zval_addr(jit, addr);
    _ir_store(jctx(jit), a, ptr);
}

pub unsafe fn jit_gc_refcount(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    _ir_load(jctx(jit), IR_U32 as ir_type, ref_)
}

pub unsafe fn jit_set_gc_refcount(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
    refcount: u32,
) {
    let v = ir_const_u32(jctx(jit), refcount);
    _ir_store(jctx(jit), ref_, v);
}

pub unsafe fn jit_gc_addref(jit: *mut zend_jit_ctx, ref_: ir_ref) {
    let counter = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
    let one = ir_const_u32(jctx(jit), 1);
    let v = binop(jit, crate::ext_opcache_jit_ir::IR_ADD, IR_U32, counter, one);
    _ir_store(jctx(jit), ref_, v);
}

pub unsafe fn jit_gc_addref2(jit: *mut zend_jit_ctx, ref_: ir_ref) {
    let counter = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
    let two = ir_const_u32(jctx(jit), 2);
    let v = binop(jit, crate::ext_opcache_jit_ir::IR_ADD, IR_U32, counter, two);
    _ir_store(jctx(jit), ref_, v);
}

pub unsafe fn jit_gc_delref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    let mut counter = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
    let one = ir_const_u32(jctx(jit), 1);
    counter = binop(jit, IR_SUB, IR_U32, counter, one);
    _ir_store(jctx(jit), ref_, counter);
    counter
}

pub unsafe fn jit_if_gc_may_not_leak(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
) -> ir_ref {
    let mask = ir_const_u32(
        jctx(jit),
        GC_INFO_MASK | (GC_NOT_COLLECTABLE << GC_FLAGS_SHIFT),
    );
    // offsetof(zend_refcounted, gc.u.type_info) == 4
    let a = jit_add_offset(jit, ref_, 4);
    let v = _ir_load(jctx(jit), IR_U32 as ir_type, a);
    let a2 = binop(jit, IR_AND, IR_U32, v, mask);
    _ir_if(jctx(jit), a2)
}

pub unsafe fn jit_zval_copy_const(
    jit: *mut zend_jit_ctx,
    dst: zend_jit_addr,
    dst_info: u32,
    dst_def_info: u32,
    zv: *mut zval,
    addref: bool,
) {
    let mut ref_: ir_ref = IR_UNUSED;
    if z_type_p(zv) > IS_TRUE {
        if z_type_p(zv) == IS_DOUBLE {
            let v = ir_const_double(jctx(jit), (*zv).value.dval);
            jit_set_z_dval(jit, dst, v);
        } else if z_type_p(zv) == IS_LONG && dst_def_info == MAY_BE_DOUBLE {
            let v = ir_const_double(jctx(jit), z_lval_p(zv) as f64);
            jit_set_z_dval(jit, dst, v);
        } else if z_type_p(zv) == IS_LONG {
            let v = ir_const_i64(jctx(jit), z_lval_p(zv));
            jit_set_z_lval(jit, dst, v);
        } else {
            ref_ = jit_const_addr(jit, (*zv).value.ptr as usize);
            jit_set_z_ptr(jit, dst, ref_);
            if addref && (*zv).u1.v.type_flags & IS_TYPE_REFCOUNTED != 0 {
                jit_gc_addref(jit, ref_);
            }
        }
    }
    if z_mode(dst) != IS_REG {
        if dst_def_info == MAY_BE_DOUBLE {
            if dst_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD) != MAY_BE_DOUBLE
            {
                jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
            }
        } else if dst_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD)
            != 1u32 << z_type_p(zv)
            || dst_info & (MAY_BE_STRING | MAY_BE_ARRAY) != 0
        {
            jit_set_z_type_info(jit, dst, (*zv).u1.type_info);
        }
    }
}

pub unsafe fn jit_if_typed_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    // offsetof(zend_reference, sources.ptr) == 24
    let a = jit_add_offset(jit, ref_, 24);
    let v = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    _ir_if(jctx(jit), v)
}

pub unsafe fn jit_zval_copy(
    jit: *mut zend_jit_ctx,
    dst: zend_jit_addr,
    dst_info: u32,
    src: zend_jit_addr,
    src_info: u32,
    addref: bool,
) {
    let mut ref_: ir_ref = IR_UNUSED;
    if src_info & (MAY_BE_ANY - (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE)) != 0 {
        if src_info & (MAY_BE_ANY | MAY_BE_GUARD) == MAY_BE_LONG {
            let v = jit_z_lval(jit, src);
            jit_set_z_lval(jit, dst, v);
        } else if src_info & (MAY_BE_ANY | MAY_BE_GUARD) == MAY_BE_DOUBLE {
            let v = jit_z_dval(jit, src);
            jit_set_z_dval(jit, dst, v);
        } else {
            ref_ = jit_z_ptr(jit, src);
            jit_set_z_ptr(jit, dst, ref_);
        }
    }
    if has_concrete_type(src_info & MAY_BE_ANY)
        && src_info
            & (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_LONG | MAY_BE_DOUBLE)
            != 0
        && src_info & MAY_BE_GUARD == 0
    {
        if z_mode(dst) != IS_REG
            && dst_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD)
                != src_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD)
        {
            let type_ = concrete_type(src_info) as u8;
            jit_set_z_type_info(jit, dst, type_ as u32);
        }
    } else {
        let type_ = jit_z_type_info(jit, src);
        jit_set_z_type_info_ex(jit, dst, type_);
        if addref {
            if src_info
                & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
                != 0
            {
                let mut if_refcounted: ir_ref = IR_UNUSED;
                if src_info & (MAY_BE_ANY - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
                    let mask = ir_const_u32(jctx(jit), 0xff00);
                    let a = binop(jit, IR_AND, IR_U32, type_, mask);
                    if_refcounted = _ir_if(jctx(jit), a);
                    _ir_if_true(jctx(jit), if_refcounted);
                }
                jit_gc_addref(jit, ref_);
                if src_info & (MAY_BE_ANY - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
                    merge_with_empty_false(jit, if_refcounted);
                }
            }
        }
    }
}

pub unsafe fn jit_zval_copy_2(
    jit: *mut zend_jit_ctx,
    dst2: zend_jit_addr,
    dst: zend_jit_addr,
    dst_info: u32,
    src: zend_jit_addr,
    src_info: u32,
    addref: c_int,
) {
    let mut ref_: ir_ref = IR_UNUSED;
    if src_info & (MAY_BE_ANY - (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE)) != 0 {
        if src_info & (MAY_BE_ANY | MAY_BE_GUARD) == MAY_BE_LONG {
            ref_ = jit_z_lval(jit, src);
            jit_set_z_lval(jit, dst, ref_);
            jit_set_z_lval(jit, dst2, ref_);
        } else if src_info & (MAY_BE_ANY | MAY_BE_GUARD) == MAY_BE_DOUBLE {
            ref_ = jit_z_dval(jit, src);
            jit_set_z_dval(jit, dst, ref_);
            jit_set_z_dval(jit, dst2, ref_);
        } else {
            ref_ = jit_z_ptr(jit, src);
            jit_set_z_ptr(jit, dst, ref_);
            jit_set_z_ptr(jit, dst2, ref_);
        }
    }
    if has_concrete_type(src_info & MAY_BE_ANY)
        && src_info
            & (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_LONG | MAY_BE_DOUBLE)
            != 0
        && src_info & MAY_BE_GUARD == 0
    {
        let type_ = concrete_type(src_info) as u8;
        let type_ref = ir_const_u32(jctx(jit), type_ as u32);
        if z_mode(dst) != IS_REG
            && dst_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD)
                != src_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD)
        {
            jit_set_z_type_info_ex(jit, dst, type_ref);
        }
        if z_mode(dst2) != IS_REG {
            jit_set_z_type_info_ex(jit, dst2, type_ref);
        }
    } else {
        let type_ = jit_z_type_info(jit, src);
        jit_set_z_type_info_ex(jit, dst, type_);
        jit_set_z_type_info_ex(jit, dst2, type_);
        if addref != 0 {
            if src_info
                & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
                != 0
            {
                let mut if_refcounted: ir_ref = IR_UNUSED;
                if src_info & (MAY_BE_ANY - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
                    let mask = ir_const_u32(jctx(jit), 0xff00);
                    let a = binop(jit, IR_AND, IR_U32, type_, mask);
                    if_refcounted = _ir_if(jctx(jit), a);
                    _ir_if_true(jctx(jit), if_refcounted);
                }
                if addref == 2 {
                    jit_gc_addref2(jit, ref_);
                } else {
                    jit_gc_addref(jit, ref_);
                }
                if src_info & (MAY_BE_ANY - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
                    merge_with_empty_false(jit, if_refcounted);
                }
            }
        }
    }
}

pub unsafe fn jit_zval_dtor(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
    op_info: u32,
    opline: *const zend_op,
) {
    if op_info & MAY_BE_GUARD == 0
        && has_concrete_type(
            op_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE),
        )
    {
        let type_ = concrete_type(
            op_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE),
        ) as u8;
        if type_ == IS_STRING {
            // !ZEND_DEBUG in this build
            let func = jit_const_func(jit, _efree as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
            return;
        } else if type_ == IS_ARRAY {
            if op_info
                & (MAY_BE_ARRAY_KEY_STRING
                    | MAY_BE_ARRAY_OF_STRING
                    | MAY_BE_ARRAY_OF_ARRAY
                    | MAY_BE_ARRAY_OF_OBJECT
                    | MAY_BE_ARRAY_OF_RESOURCE
                    | MAY_BE_ARRAY_OF_REF)
                != 0
            {
                if !opline.is_null()
                    && op_info
                        & (MAY_BE_ARRAY_OF_ARRAY
                            | MAY_BE_ARRAY_OF_OBJECT
                            | MAY_BE_ARRAY_OF_RESOURCE
                            | MAY_BE_ARRAY_OF_REF)
                        != 0
                {
                    jit_set_ex_opline(jit, opline);
                }
                let func =
                    jit_const_func(jit, zend_array_destroy as usize, IR_FASTCALL_FUNC);
                _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
            } else {
                let func =
                    jit_const_func(jit, zend_jit_array_free as usize, IR_FASTCALL_FUNC);
                _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
            }
            return;
        } else if type_ == IS_OBJECT {
            if !opline.is_null() {
                jit_set_ex_opline(jit, opline);
            }
            let func =
                jit_const_func(jit, zend_objects_store_del as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
            return;
        }
    }
    if !opline.is_null() {
        jit_set_ex_opline(jit, opline);
    }
    let func = jit_const_func(jit, rc_dtor_func as usize, IR_FASTCALL_FUNC);
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
}

pub unsafe fn jit_zval_ptr_dtor(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
    op_info: u32,
    gc: bool,
    opline: *const zend_op,
) {
    let mut ref_: ir_ref;
    let mut ref2: ir_ref;
    let mut if_refcounted: ir_ref = IR_UNUSED;
    let mut if_not_zero: ir_ref = IR_UNUSED;
    let mut end_inputs: ir_ref = IR_UNUSED;
    if op_info
        & (MAY_BE_STRING
            | MAY_BE_ARRAY
            | MAY_BE_OBJECT
            | MAY_BE_RESOURCE
            | MAY_BE_REF
            | MAY_BE_GUARD)
        != 0
    {
        if op_info
            & ((MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_INDIRECT | MAY_BE_GUARD)
                - (MAY_BE_OBJECT | MAY_BE_RESOURCE))
            != 0
        {
            if_refcounted = jit_if_refcounted(jit, addr);
            _ir_if_false(jctx(jit), if_refcounted);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_true(jctx(jit), if_refcounted);
        }
        ref_ = jit_z_ptr(jit, addr);
        ref2 = jit_gc_delref(jit, ref_);
        if op_info & MAY_BE_GUARD != 0 || rc_may_be_1(op_info) {
            if op_info & MAY_BE_GUARD != 0 || rc_may_be_n(op_info) {
                if_not_zero = _ir_if(jctx(jit), ref2);
                _ir_if_false(jctx(jit), if_not_zero);
            }
            // zval_dtor_func(r);
            jit_zval_dtor(jit, ref_, op_info, opline);
            if if_not_zero != 0 {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_if_true(jctx(jit), if_not_zero);
            }
        }
        if gc
            && (op_info & MAY_BE_GUARD != 0
                || (rc_may_be_n(op_info)
                    && op_info & (MAY_BE_REF | MAY_BE_ARRAY | MAY_BE_OBJECT) != 0))
        {
            let if_may_not_leak: ir_ref;
            if op_info & (MAY_BE_REF | MAY_BE_GUARD) != 0 {
                let if_ref = jit_if_z_type(jit, addr, IS_REFERENCE);
                _ir_if_true(jctx(jit), if_ref);
                // offsetof(zend_reference, val) == 8
                ref2 = jit_add_offset(jit, ref_, 8);
                let if_collectable = jit_if_collectable_ref(jit, ref2);
                _ir_if_false(jctx(jit), if_collectable);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_if_true(jctx(jit), if_collectable);
                ref2 = jit_z_ptr_ref(jit, ref2);
                merge_with_empty_false(jit, if_ref);
                ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
            }
            if_may_not_leak = jit_if_gc_may_not_leak(jit, ref_);
            _ir_if_true(jctx(jit), if_may_not_leak);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_may_not_leak);
            if !opline.is_null() {
                jit_set_ex_opline(jit, opline);
            }
            let func =
                jit_const_func(jit, gc_possible_root as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
        }
        if end_inputs != 0 {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_merge_list(jctx(jit), end_inputs);
        }
    }
}

pub unsafe fn jit_free_op(
    jit: *mut zend_jit_ctx,
    op_type: u8,
    op: znode_op,
    op_info: u32,
    opline: *const zend_op,
) {
    if op_type & (IS_VAR | IS_TMP_VAR) != 0 {
        jit_zval_ptr_dtor(
            jit,
            zend_addr_mem_zval(ZREG_FP as i32, op.var as usize),
            op_info,
            false,
            opline,
        );
    }
}

pub unsafe fn jit_obj_release(jit: *mut zend_jit_ctx, ref_: ir_ref) {
    let mut end_inputs: ir_ref = IR_UNUSED;
    // if (GC_DELREF(obj) == 0) {
    let counter = jit_gc_delref(jit, ref_);
    let if_not_zero = _ir_if(jctx(jit), counter);
    _ir_if_false(jctx(jit), if_not_zero);
    // zend_objects_store_del(obj)
    let func = jit_const_func(jit, zend_objects_store_del as usize, IR_FASTCALL_FUNC);
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
    end_inputs = _ir_end_list(jctx(jit), end_inputs);
    _ir_if_true(jctx(jit), if_not_zero);
    let if_may_not_leak = jit_if_gc_may_not_leak(jit, ref_);
    _ir_if_true(jctx(jit), if_may_not_leak);
    end_inputs = _ir_end_list(jctx(jit), end_inputs);
    _ir_if_false(jctx(jit), if_may_not_leak);
    let func = jit_const_func(jit, gc_possible_root as usize, IR_FASTCALL_FUNC);
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
    end_inputs = _ir_end_list(jctx(jit), end_inputs);
    _ir_merge_list(jctx(jit), end_inputs);
}

// ---- zend_jit_ir.c:1949-3289 (chunk 3: stub bodies,
// ---- init/free ctx, ir_compile, setup_stubs/disasm,
// ---- calc_trace_prologue_size) + zend_jit_stubs table
// ---- (zend_jit_ir.c:375-383, deferred from chunk 1).
//
// Build constants measured 2026-12-24 against the C
// oracle headers: ZEND_VM_KIND == ZEND_VM_KIND_HYBRID
// (4), GCC_GLOBAL_REGS == 1, ZEND_VM_ENTER_BIT == 0,
// HAVE_CAPSTONE not defined. Branches on those are kept
// in C shape with the measured constants; the compiler
// folds them exactly as in C. zend_jit_assign_to_
// variable (zend_jit_ir.c:6526) lands in a later chunk;
// loud abort stub until then (round-582 pattern), so
// the five assign_* stubs are translated but cannot run
// yet and zend_jit_setup_stubs is not callable until
// that chunk. Nothing here enables JIT.

pub const ZEND_VM_KIND_CALL: c_int = 1;
pub const ZEND_VM_KIND_HYBRID: c_int = 4;
pub const ZEND_VM_KIND_TAILCALL: c_int = 5;
pub const ZEND_VM_KIND: c_int = ZEND_VM_KIND_HYBRID;
pub const GCC_GLOBAL_REGS: c_int = 1;
pub const ZEND_VM_ENTER_BIT: usize = 0;
pub const ZEND_HANDLE_EXCEPTION: u8 = 149;
pub const ZEND_CALL_TOP: u32 = 131072;
pub const IS_ARRAY_EX: u32 = 775; // IS_ARRAY | refcounted<<8 | collectable<<8
pub const ZEND_JIT_COUNTER_INIT: i16 = 32531;
pub const ZEND_JIT_CPU_AVX: u32 = 1 << 2;

// executor_globals field offsets (measured offsetof).
pub const EG_CURRENT_EXECUTE_DATA_OFFSET: usize = 512;
pub const EG_VM_INTERRUPT_OFFSET: usize = 574;
pub const EG_TIMED_OUT_OFFSET: usize = 575;
pub const EG_EXCEPTION_OFFSET: usize = 960;
pub const EG_OPLINE_BEFORE_EXCEPTION_OFFSET: usize = 976;
pub const EG_EXCEPTION_OP_OFFSET: usize = 984;
pub const EG_DELAYED_OOM_OFFSET: usize = 1984;
// zend_execute_data field offsets (measured).
pub const EX_FUNC_OFFSET: usize = 24;
pub const EX_THIS_OFFSET: usize = 32;
pub const EX_RUN_TIME_CACHE_OFFSET: usize = 64;
// zend_op field offsets (measured).
pub const OP_HANDLER_OFFSET: usize = 0;
pub const OP_OP1_OFFSET: usize = 8;
pub const OP_OP2_OFFSET: usize = 12;
pub const OP_RESULT_OFFSET: usize = 16;
pub const OP_OPCODE_OFFSET: usize = 28;
pub const OP_OP1_TYPE_OFFSET: usize = 29;
pub const OP_OP2_TYPE_OFFSET: usize = 30;
pub const OP_RESULT_TYPE_OFFSET: usize = 31;

/// jit_EG(field) (non-ZTS): ir_CONST_ADDR(&EG(field)).
pub unsafe fn jit_eg(jit: *mut zend_jit_ctx, offset: usize) -> ir_ref {
    jit_const_addr(jit, (&raw const executor_globals as usize) + offset)
}

/// `zend_jit_op_array_extension` view: orig_handler@160
/// (measured; func_info + op_array precede it).
#[repr(C)]
pub struct zend_jit_op_array_extension {
    pub _pad0: [u8; 160],
    pub orig_handler: *const c_void,
}

/// `zend_jit_op_array_hot_extension` view: counter@160,
/// orig_handlers@168 (measured).
#[repr(C)]
pub struct zend_jit_op_array_hot_extension {
    pub _pad0: [u8; 160],
    pub counter: *mut i16,
    pub orig_handlers: [*const c_void; 1],
}

/// `zend_jit_op_array_trace_extension` view: offset@160
/// (measured).
#[repr(C)]
pub struct zend_jit_op_array_trace_extension {
    pub _pad0: [u8; 160],
    pub offset: usize,
    pub trace_info: [zend_op_trace_info; 1],
}

/// `zend_op_trace_info` view: counter@16 (measured),
/// sizeof == sizeof(zend_op) == 32.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_op_trace_info {
    pub orig_handler: *const c_void,
    pub call_handler: *const c_void,
    pub counter: *mut i16,
    pub trace_flags: u8,
    pub _pad: [u8; 32 - 25],
}

extern "C" {
    fn zend_get_opcode_handler_func(opline: *const zend_op) -> *const c_void;
    fn zend_timeout();
    fn zend_handle_delayed_oom();
    static mut zend_interrupt_function: Option<unsafe extern "C" fn(*mut c_void)>;
    fn zend_throw_error();
    static mut zend_ce_arithmetic_error: *mut c_void;
    static mut zend_ce_division_by_zero_error: *mut c_void;
    fn zend_cannot_pass_by_reference();
    static mut zend_func_info_rid: c_int;
    fn _zend_new_array_0() -> *mut c_void;
    fn _zend_hash_init(
        ht: *mut HashTable,
        n_size: u32,
        p_destructor: *const c_void,
        persistent: bool,
    );
    fn zend_hash_destroy(ht: *mut HashTable);
    fn zend_accel_error_noreturn(level: c_int, format: *const c_char, ...) -> !;
    static mut stderr: *mut libc::FILE;
    fn fprintf(stream: *mut libc::FILE, format: *const c_char, ...) -> c_int;
}

// Deferred helper bodies (zend_jit_helpers.c,
// zend_jit_trace.c, zend_jit.c land in later chunks):
// loud abort stubs until then (round-580 pattern),
// never silent no-ops. The stub builders only take
// their addresses as IR constants, so these are never
// called while JIT stays degraded-disabled.
macro_rules! jit_deferred_abort {
    ($name:ident) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name() {
            extern "C" {
                fn abort() -> !;
            }
            abort()
        }
    };
}
jit_deferred_abort!(zend_jit_exception_in_interrupt_handler_helper);
jit_deferred_abort!(zend_jit_leave_nested_func_helper);
jit_deferred_abort!(zend_jit_leave_top_func_helper);
jit_deferred_abort!(zend_runtime_jit);
jit_deferred_abort!(zend_jit_hot_func);
jit_deferred_abort!(zend_jit_trace_hot_root);
jit_deferred_abort!(zend_jit_undefined_long_key);
jit_deferred_abort!(zend_jit_undefined_string_key);

#[no_mangle]
pub unsafe extern "C" fn zend_jit_trace_exit(
    _exit_num: u32,
    _regs: *mut zend_jit_registers_buf,
) -> c_int {
    extern "C" {
        fn abort() -> !;
    }
    abort()
}

// Globals whose real definitions land with
// zend_jit.c / zend_jit_trace.c; initial values as
// upstream (profile counter rid starts at -1).
#[no_mangle]
pub static mut zend_jit_profile_counter: zend_ulong = 0;
#[no_mangle]
pub static mut zend_jit_profile_counter_rid: c_int = -1;
#[no_mangle]
pub static mut zend_jit_halt_op: *const zend_op = core::ptr::null();

// zend_string_release (zend_string.h:415-422), a
// static inline upstream: GC header is refcount@0,
// type_info@4; GC_FLAGS mask 0x3f0, IS_STR_INTERNED
// is GC_IMMUTABLE (1<<6), IS_STR_PERSISTENT is
// GC_PERSISTENT (1<<7).
pub unsafe fn zend_string_release(s: *mut zend_string) {
    let type_info = *((s as *const u8).add(4) as *const u32);
    let flags = type_info & 0x000003f0;
    if flags & (1 << 6) == 0 {
        // GC_DELREF: --refcount, return new value.
        let refcount = s as *mut u32;
        *refcount -= 1;
        if *refcount == 0 {
            // pefree(s, persistent)
            if flags & (1 << 7) != 0 {
                extern "C" {
                    fn free(ptr: *mut c_void);
                }
                free(s as *mut c_void);
            } else {
                _efree(s as *mut c_void);
            }
        }
    }
}

// zend_jit_assign_to_variable body lands with
// chunk 6 at the end of this module (R586).

// ir_CONST_FUNC_PROTO(zend_throw_error,
//   ir_proto_2(&jit->ctx, IR_VARARG_FUNC, IR_VOID,
//              IR_ADDR, IR_ADDR))
// Argument evaluation order: C evaluates the proto
// before the const-func hash insert inside
// jit_CONST_FUNC_PROTO; keep that order.
unsafe fn jit_throw_error_func(jit: *mut zend_jit_ctx) -> ir_ref {
    let proto = ir_proto_2(
        jctx(jit),
        IR_VARARG_FUNC as u8,
        IR_VOID as ir_type,
        IR_ADDR as ir_type,
        IR_ADDR as ir_type,
    );
    jit_const_func_proto(jit, zend_throw_error as usize, proto)
}

unsafe fn merge_with_empty_true(jit: *mut zend_jit_ctx, if_ref: ir_ref) {
    let end = _ir_end(jctx(jit));
    _ir_if_true(jctx(jit), if_ref);
    _ir_merge_2(jctx(jit), end, _ir_end(jctx(jit)));
}

pub unsafe fn zend_jit_check_timeout(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    exit_addr: *const c_void,
) {
    let eg = jit_eg(jit, EG_VM_INTERRUPT_OFFSET);
    let ref_ = _ir_load(jctx(jit), IR_U8 as ir_type, eg);
    if !exit_addr.is_null() {
        let addr = jit_const_addr(jit, exit_addr as usize);
        _ir_guard_not(jctx(jit), ref_, addr);
    } else if opline.is_null() || (*jit).last_valid_opline == opline {
        let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_interrupt_handler);
        _ir_guard_not(jctx(jit), ref_, addr);
    } else {
        let if_timeout = _ir_if(jctx(jit), ref_);
        _ir_if_true_cold(jctx(jit), if_timeout);
        jit_load_ip_addr(jit, opline);
        let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_interrupt_handler);
        _ir_ijmp(jctx(jit), addr);
        _ir_if_false(jctx(jit), if_timeout);
    }
}

pub unsafe fn zend_jit_vm_enter(jit: *mut zend_jit_ctx, to_opline: ir_ref) {
    // ZEND_VM_ENTER()
    let bit = jit_const_addr(jit, ZEND_VM_ENTER_BIT);
    let val = binop(jit, IR_OR, IR_ADDR, to_opline, bit);
    _ir_return(jctx(jit), val);
}

pub unsafe fn zend_jit_vm_leave(jit: *mut zend_jit_ctx, to_opline: ir_ref) {
    // ZEND_VM_LEAVE()
    let bit = jit_const_addr(jit, ZEND_VM_ENTER_BIT);
    let val = binop(jit, IR_OR, IR_ADDR, to_opline, bit);
    _ir_return(jctx(jit), val);
}

pub unsafe fn zend_jit_tailcall_handler(jit: *mut zend_jit_ctx, mut handler: ir_ref) {
    // IR_TARGET_X86 (32-bit) cast block not compiled on
    // x86_64 (measured: only IR_TARGET_X64 defined).
    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        _ir_tailcall(jctx(jit), IR_OPCODE_HANDLER_RET as ir_type, handler);
    } else {
        let fp = jit_fp(jit);
        let ip = jit_ip(jit);
        crate::ext_opcache_jit_ir::_ir_tailcall_2(
            jctx(jit),
            IR_ADDR as ir_type,
            handler,
            fp,
            ip,
        );
    }
    let _ = &mut handler;
}

/* stubs */

pub unsafe fn zend_jit_exception_handler_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
        // handler is a compile-time value in C:
        // zend_get_opcode_handler_func(EG(exception_op))
        // reads the global at JIT compile time.
        // EG(exception_op) is zend_op[3]; the array decays
        // to &exception_op[0].
        let exception_op_ptr = (&raw const executor_globals as usize
            + EG_EXCEPTION_OP_OFFSET) as *const zend_op;
        let handler = zend_get_opcode_handler_func(exception_op_ptr);
        let func = jit_const_func(jit, handler as usize, 0);
        _ir_call(jctx(jit), IR_VOID as ir_type, func);
        let ip = jit_ip(jit);
        let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        _ir_tailcall(jctx(jit), IR_VOID as ir_type, target);
    } else {
        let exception_op_ptr = (&raw const executor_globals as usize
            + EG_EXCEPTION_OP_OFFSET) as *const zend_op;
        let handler = (*exception_op_ptr).handler;
        if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
            let func = jit_const_opcode_handler_func(
                jit,
                core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
            );
            zend_jit_tailcall_handler(jit, func);
        } else {
            let func = jit_const_opcode_handler_func(
                jit,
                core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
            );
            let fp = jit_fp(jit);
            let ip = jit_ip(jit);
            let ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, fp, ip);
            zend_jit_vm_enter(jit, ref_);
        }
    }
    1
}

pub unsafe fn zend_jit_exception_handler_undef_stub(jit: *mut zend_jit_ctx) -> c_int {
    let mut ref_ = jit_eg(jit, EG_OPLINE_BEFORE_EXCEPTION_OFFSET);
    let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, ref_);
    let addr = jit_add_offset(jit, loaded, OP_RESULT_TYPE_OFFSET);
    let result_type = _ir_load(jctx(jit), IR_U8 as ir_type, addr);
    let mask = ir_const_u8(jctx(jit), IS_TMP_VAR | IS_VAR);
    let cond = binop(jit, IR_AND, IR_U8, result_type, mask);
    let if_result_used = _ir_if(jctx(jit), cond);
    _ir_if_true(jctx(jit), if_result_used);

    let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, ref_);
    let addr = jit_add_offset(jit, loaded, OP_RESULT_OFFSET);
    ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    if size_of::<*const c_void>() == 8 {
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_ADDR as u32), ref_);
    }
    let fp = jit_fp(jit);
    let sum = binop(jit, IR_ADD, IR_ADDR, fp, ref_);
    let val = ir_const_u32(jctx(jit), IS_UNDEF as u32);
    let addr = jit_add_offset(jit, sum, 8); // offsetof(zval, u1.type_info)
    _ir_store(jctx(jit), addr, val);
    merge_with_empty_false(jit, if_result_used);

    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_ijmp(jctx(jit), addr);
    1
}

unsafe fn zend_jit_exception_handler_free_op_stub(
    jit: *mut zend_jit_ctx,
    op_type_offset: usize,
    op_var_offset: usize,
    next_stub: jit_stub_id,
) -> c_int {
    let eg = jit_eg(jit, EG_OPLINE_BEFORE_EXCEPTION_OFFSET);
    let mut ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    let mask = ir_const_u8(jctx(jit), IS_TMP_VAR | IS_VAR);
    let addr = jit_add_offset(jit, ref_, op_type_offset);
    let op_type = _ir_load(jctx(jit), IR_U8 as ir_type, addr);
    let cond = binop(jit, IR_AND, IR_U8, op_type, mask);
    let if_dtor = _ir_if(jctx(jit), cond);
    _ir_if_true(jctx(jit), if_dtor);
    let addr = jit_add_offset(jit, ref_, op_var_offset);
    ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    if size_of::<*const c_void>() == 8 {
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_ADDR as u32), ref_);
    }
    let fp = jit_fp(jit);
    ref_ = binop(jit, IR_ADD, IR_ADDR, fp, ref_);
    let var_addr = zend_addr_ref_zval(ref_);
    jit_zval_ptr_dtor(
        jit,
        var_addr,
        MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN | MAY_BE_REF,
        false,
        core::ptr::null(),
    );
    merge_with_empty_false(jit, if_dtor);

    let addr = jit_stub_addr(jit, next_stub);
    _ir_ijmp(jctx(jit), addr);
    1
}

pub unsafe fn zend_jit_exception_handler_free_op1_op2_stub(
    jit: *mut zend_jit_ctx,
) -> c_int {
    zend_jit_exception_handler_free_op_stub(
        jit,
        OP_OP1_TYPE_OFFSET,
        OP_OP1_OFFSET,
        jit_stub_id::jit_stub_exception_handler_free_op2,
    )
}

pub unsafe fn zend_jit_exception_handler_free_op2_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_exception_handler_free_op_stub(
        jit,
        OP_OP2_TYPE_OFFSET,
        OP_OP2_OFFSET,
        jit_stub_id::jit_stub_exception_handler_undef,
    )
}

pub unsafe fn zend_jit_interrupt_handler_stub(jit: *mut zend_jit_ctx) -> c_int {
    // EX(opline) = opline (gcc evaluates the value first)
    let ip = jit_ip(jit);
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    _ir_store(jctx(jit), ex_opline, ip);

    let zero = ir_const_u8(jctx(jit), 0);
    let eg = jit_eg(jit, EG_VM_INTERRUPT_OFFSET);
    _ir_store(jctx(jit), eg, zero);
    let eg = jit_eg(jit, EG_TIMED_OUT_OFFSET);
    let timed_out = _ir_load(jctx(jit), IR_U8 as ir_type, eg);
    let zero = ir_const_u8(jctx(jit), 0);
    let cond = cmpop(jit, IR_EQ, timed_out, zero);
    let if_timeout = _ir_if(jctx(jit), cond);
    _ir_if_false(jctx(jit), if_timeout);
    let func = jit_const_func(jit, zend_timeout as usize, 0);
    _ir_call(jctx(jit), IR_VOID as ir_type, func); // noreturn
    merge_with_empty_true(jit, if_timeout);

    // if (ZEND_HAS_OOM()) {
    let eg = jit_eg(jit, EG_DELAYED_OOM_OFFSET); // + offsetof(zend_oom_info, state) == 0
    let state = _ir_load(jctx(jit), IR_U8 as ir_type, eg);
    let if_delayed_oom = _ir_if(jctx(jit), state);
    _ir_if_true(jctx(jit), if_delayed_oom);
    let func = jit_const_func(
        jit,
        zend_handle_delayed_oom as usize,
        IR_FASTCALL_FUNC,
    );
    _ir_call(jctx(jit), IR_VOID as ir_type, func);
    let eg = jit_eg(jit, EG_OPLINE_BEFORE_EXCEPTION_OFFSET);
    _ir_store(jctx(jit), eg, IR_NULL);
    // LOAD_OPLINE()
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
    jit_store_ip(jit, val);
    let if_delayed_oom_end = _ir_end(jctx(jit));
    _ir_if_false(jctx(jit), if_delayed_oom);

    if zend_interrupt_function.is_some() {
        let fp = jit_fp(jit);
        let func = jit_const_func(
            jit,
            zend_interrupt_function.map(|f| f as usize).unwrap_or(0),
            0,
        );
        _ir_call_1(jctx(jit), IR_VOID as ir_type, func, fp);
        let eg = jit_eg(jit, EG_EXCEPTION_OFFSET);
        let exception = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
        let if_exception = _ir_if(jctx(jit), exception);
        _ir_if_true(jctx(jit), if_exception);
        let func = jit_const_func(
            jit,
            zend_jit_exception_in_interrupt_handler_helper as usize,
            0,
        );
        _ir_call(jctx(jit), IR_VOID as ir_type, func);
        merge_with_empty_false(jit, if_exception);

        let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
        jit_store_fp(jit, val);
        let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
        jit_store_ip(jit, val);
    }

    let end_now = _ir_end(jctx(jit));
    _ir_merge_2(jctx(jit), end_now, if_delayed_oom_end);

    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        let ip = jit_ip(jit);
        let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        zend_jit_tailcall_handler(jit, target);
    } else {
        let ip = jit_ip(jit);
        zend_jit_vm_enter(jit, ip);
    }
    1
}

pub unsafe fn zend_jit_leave_function_handler_stub(jit: *mut zend_jit_ctx) -> c_int {
    // ZEND_VM_KIND != ZEND_VM_KIND_TAILCALL branch.
    let ex_this = jit_ex(jit, EX_THIS_OFFSET + 8); // This.u1.type_info
    let call_info = _ir_load(jctx(jit), IR_U32 as ir_type, ex_this);
    let mask = ir_const_u32(jctx(jit), ZEND_CALL_TOP);
    let cond = binop(jit, IR_AND, IR_U32, call_info, mask);
    let if_top = _ir_if(jctx(jit), cond);

    _ir_if_false(jctx(jit), if_top);

    if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
        let func = jit_const_func(
            jit,
            zend_jit_leave_nested_func_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_call_1(jctx(jit), IR_VOID as ir_type, func, call_info);
        let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
        jit_store_ip(jit, val);
        let ip = jit_ip(jit);
        let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        _ir_tailcall(jctx(jit), IR_VOID as ir_type, target);
    } else if GCC_GLOBAL_REGS != 0 {
        let func = jit_const_func(
            jit,
            zend_jit_leave_nested_func_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall_1(jctx(jit), IR_VOID as ir_type, func, call_info);
    } else {
        let ip = jit_ip(jit);
        let fp = jit_fp(jit);
        let func = jit_const_func(
            jit,
            zend_jit_leave_nested_func_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall_3(jctx(jit), IR_ADDR as ir_type, func, fp, ip, call_info);
    }

    _ir_if_true(jctx(jit), if_top);

    if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
        let func = jit_const_func(
            jit,
            zend_jit_leave_top_func_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_call_1(jctx(jit), IR_VOID as ir_type, func, call_info);
        let ip = jit_ip(jit);
        let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        _ir_tailcall(jctx(jit), IR_VOID as ir_type, target);
    } else if GCC_GLOBAL_REGS != 0 {
        let func = jit_const_func(
            jit,
            zend_jit_leave_top_func_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall_1(jctx(jit), IR_VOID as ir_type, func, call_info);
    } else {
        let ip = jit_ip(jit);
        let fp = jit_fp(jit);
        let func = jit_const_func(
            jit,
            zend_jit_leave_top_func_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall_3(jctx(jit), IR_ADDR as ir_type, func, fp, ip, call_info);
    }

    1
}

// ir_CALL_2(IR_VOID, ir_CONST_FUNC_PROTO(zend_throw_error,
//   proto), ir_CONST_ADDR(ce), ir_CONST_ADDR(msg));
// gcc evaluates the call arguments right-to-left, so the
// message and ce consts are created before the proto and
// func consts (chunk-2 nested-macro order).
unsafe fn jit_throw_error_call(
    jit: *mut zend_jit_ctx,
    ce: usize,
    msg: *const c_char,
) {
    let msg_ref = jit_const_addr(jit, msg as usize);
    let ce_ref = jit_const_addr(jit, ce);
    let func = jit_throw_error_func(jit);
    _ir_call_2(jctx(jit), IR_VOID as ir_type, func, ce_ref, msg_ref);
}

pub unsafe fn zend_jit_negative_shift_stub(jit: *mut zend_jit_ctx) -> c_int {
    jit_throw_error_call(
        jit,
        zend_ce_arithmetic_error as usize,
        c"Bit shift by negative number".as_ptr(),
    );
    let addr = jit_stub_addr(
        jit,
        jit_stub_id::jit_stub_exception_handler_free_op1_op2,
    );
    _ir_ijmp(jctx(jit), addr);
    1
}

pub unsafe fn zend_jit_mod_by_zero_stub(jit: *mut zend_jit_ctx) -> c_int {
    jit_throw_error_call(
        jit,
        zend_ce_division_by_zero_error as usize,
        c"Modulo by zero".as_ptr(),
    );
    let addr = jit_stub_addr(
        jit,
        jit_stub_id::jit_stub_exception_handler_free_op1_op2,
    );
    _ir_ijmp(jctx(jit), addr);
    1
}

pub unsafe fn zend_jit_invalid_this_stub(jit: *mut zend_jit_ctx) -> c_int {
    jit_throw_error_call(
        jit,
        0, // NULL ce: ir_CONST_ADDR(NULL) is IR_NULL
        c"Using $this when not in object context".as_ptr(),
    );
    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler_undef);
    _ir_ijmp(jctx(jit), addr);
    1
}

pub unsafe fn zend_jit_undefined_function_stub(jit: *mut zend_jit_ctx) -> c_int {
    // JIT: load EX(opline)
    let ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, jit_fp(jit));
    let addr = jit_add_offset(jit, ref_, OP_OP2_OFFSET); // op2.constant
    let mut arg3 = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    if size_of::<*const c_void>() == 8 {
        let sext = ir_fold1(jctx(jit), ir_opt(IR_SEXT as u32, IR_ADDR as u32), arg3);
        let sum = binop(jit, IR_ADD, IR_ADDR, ref_, sext);
        arg3 = _ir_load(jctx(jit), IR_ADDR as ir_type, sum);
    } else {
        arg3 = _ir_load(jctx(jit), IR_ADDR as ir_type, arg3);
    }
    arg3 = jit_add_offset(jit, arg3, 24); // offsetof(zend_string, val)

    // ir_CALL_3 with right-to-left argument evaluation:
    // arg3 already exists, then msg, NULL, proto/func.
    let msg_ref = jit_const_addr(jit, c"Call to undefined function %s()".as_ptr() as usize);
    let null_ref = jit_const_addr(jit, 0);
    let func = jit_throw_error_func(jit);
    _ir_call_3(
        jctx(jit),
        IR_VOID as ir_type,
        func,
        null_ref,
        msg_ref,
        arg3,
    );

    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_ijmp(jctx(jit), addr);
    1
}

pub unsafe fn zend_jit_throw_cannot_pass_by_ref_stub(jit: *mut zend_jit_ctx) -> c_int {
    // JIT: opline = EX(opline)
    let opline = _ir_load(jctx(jit), IR_ADDR as ir_type, jit_fp(jit));

    // JIT: ZVAL_UNDEF(ZEND_CALL_VAR(RX, opline->result.var))
    let addr = jit_add_offset(jit, opline, OP_RESULT_OFFSET);
    let mut ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    if size_of::<*const c_void>() == 8 {
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_ADDR as u32), ref_);
    }
    let rx = jit_ip(jit);
    let sum = binop(jit, IR_ADD, IR_ADDR, rx, ref_);
    let undef = ir_const_u32(jctx(jit), IS_UNDEF as u32);
    jit_set_z_type_info_ref(jit, sum, undef);

    // last EX(call) frame may be delayed
    // JIT: if (EX(call) == RX)
    let ex_call = jit_ex(jit, EX_CALL_OFFSET);
    ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_call);
    let cond = cmpop(jit, IR_EQ, rx, ref_);
    let if_eq = _ir_if(jctx(jit), cond);
    _ir_if_false(jctx(jit), if_eq);

    // JIT: RX->prev_execute_data == EX(call)
    let prev = jit_call(jit, rx, EX_PREV_EXECUTE_DATA_OFFSET);
    _ir_store(jctx(jit), prev, ref_);

    // JIT: EX(call) = RX
    let ex_call = jit_ex(jit, EX_CALL_OFFSET);
    _ir_store(jctx(jit), ex_call, rx);
    merge_with_empty_true(jit, if_eq);

    // JIT: IP = opline
    jit_store_ip(jit, opline);

    // JIT: zend_cannot_pass_by_reference(opline->op2.num)
    let addr = jit_add_offset(jit, opline, OP_OP2_OFFSET);
    let num = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    let func = jit_const_func(
        jit,
        zend_cannot_pass_by_reference as usize,
        IR_FASTCALL_FUNC,
    );
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, num);

    // JIT: if (IP->op1_type == IS_TMP_VAR)
    let ip = jit_ip(jit);
    let addr = jit_add_offset(jit, ip, OP_OP1_TYPE_OFFSET);
    ref_ = _ir_load(jctx(jit), IR_U8 as ir_type, addr);
    let tmp = ir_const_u8(jctx(jit), IS_TMP_VAR);
    let cond = cmpop(jit, IR_EQ, ref_, tmp);
    let if_tmp = _ir_if(jctx(jit), cond);
    _ir_if_true(jctx(jit), if_tmp);

    // JIT: zval_ptr_dtor(EX_VAR(IP->op1.var))
    let ip = jit_ip(jit);
    let addr = jit_add_offset(jit, ip, OP_OP1_OFFSET);
    ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    if size_of::<*const c_void>() == 8 {
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_ADDR as u32), ref_);
    }
    let fp = jit_fp(jit);
    ref_ = binop(jit, IR_ADD, IR_ADDR, fp, ref_);
    jit_zval_ptr_dtor(
        jit,
        zend_addr_ref_zval(ref_),
        MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN | MAY_BE_REF,
        false,
        core::ptr::null(),
    );
    merge_with_empty_false(jit, if_tmp);

    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_ijmp(jctx(jit), addr);
    1
}

unsafe fn zend_jit_icall_leave_throw_common(
    jit: *mut zend_jit_ctx,
    leave: bool,
) -> c_int {
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
    jit_store_ip(jit, val);
    let ip = jit_ip(jit);
    let handle = ir_const_u8(jctx(jit), ZEND_HANDLE_EXCEPTION);
    let addr = jit_add_offset(jit, ip, OP_OPCODE_OFFSET);
    let opcode = _ir_load(jctx(jit), IR_U8 as ir_type, addr);
    let cond = cmpop(jit, IR_EQ, opcode, handle);
    let if_set = _ir_if(jctx(jit), cond);
    _ir_if_false(jctx(jit), if_set);

    // JIT: EG(opline_before_exception) = opline;
    let eg = jit_eg(jit, EG_OPLINE_BEFORE_EXCEPTION_OFFSET);
    _ir_store(jctx(jit), eg, ip);
    merge_with_empty_true(jit, if_set);

    // JIT: opline = EG(exception_op);
    let eg = jit_eg(jit, EG_EXCEPTION_OP_OFFSET);
    jit_store_ip(jit, eg);

    if !leave || GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        let ip = jit_ip(jit);
        let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
        _ir_store(jctx(jit), ex_opline, ip);
        // JIT: HANDLE_EXCEPTION()
        let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
        _ir_ijmp(jctx(jit), addr);
    } else {
        let ip = jit_ip(jit);
        zend_jit_vm_leave(jit, ip);
    }
    1
}

pub unsafe fn zend_jit_icall_throw_stub(jit: *mut zend_jit_ctx) -> c_int {
    // JIT: zend_rethrow_exception(zend_execute_data *)
    zend_jit_icall_leave_throw_common(jit, false)
}

pub unsafe fn zend_jit_leave_throw_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_icall_leave_throw_common(jit, true)
}

pub unsafe fn zend_jit_hybrid_runtime_jit_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID {
        return 0;
    }
    let func = jit_const_opcode_handler_func(
        jit,
        core::mem::transmute::<usize, zend_vm_opcode_handler_t>(
            zend_runtime_jit as usize,
        ),
    );
    _ir_call(jctx(jit), IR_VOID as ir_type, func);
    let ip = jit_ip(jit);
    let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
    _ir_ijmp(jctx(jit), target);
    1
}

pub unsafe fn zend_jit_hybrid_profile_jit_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID {
        return 0;
    }

    let mut addr = jit_const_addr(jit, &raw const zend_jit_profile_counter as usize);
    let loaded = _ir_load(jctx(jit), IR_I64 as ir_type, addr);
    let one = ir_const_i64(jctx(jit), 1);
    let sum = binop(jit, IR_ADD, IR_I64, loaded, one);
    _ir_store(jctx(jit), addr, sum);

    let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
    let func = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
    let ex_rtc = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
    let run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_rtc);
    let reserved = jit_add_offset(
        jit,
        func,
        208 + (zend_func_info_rid as usize) * size_of::<*const c_void>(),
    );
    let jit_extension = _ir_load(jctx(jit), IR_ADDR as ir_type, reserved);

    if zend_jit_profile_counter_rid != 0 {
        addr = jit_add_offset(
            jit,
            run_time_cache,
            (zend_jit_profile_counter_rid as usize) * size_of::<*const c_void>(),
        );
    } else {
        addr = run_time_cache;
    }
    let loaded = _ir_load(jctx(jit), IR_I64 as ir_type, addr);
    let one = ir_const_i64(jctx(jit), 1);
    let sum = binop(jit, IR_ADD, IR_I64, loaded, one);
    _ir_store(jctx(jit), addr, sum);

    addr = jit_add_offset(jit, jit_extension, 160); // orig_handler
    let target = _ir_load(jctx(jit), IR_ADDR as ir_type, addr);
    _ir_ijmp(jctx(jit), target);
    1
}

pub unsafe fn _zend_jit_hybrid_hot_counter_stub(
    jit: *mut zend_jit_ctx,
    cost: u32,
) -> c_int {
    let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
    let func = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
    let reserved = jit_add_offset(
        jit,
        func,
        208 + (zend_func_info_rid as usize) * size_of::<*const c_void>(),
    );
    let jit_extension = _ir_load(jctx(jit), IR_ADDR as ir_type, reserved);
    let counter_addr = jit_add_offset(jit, jit_extension, 160); // counter
    let addr = _ir_load(jctx(jit), IR_ADDR as ir_type, counter_addr);
    let loaded = _ir_load(jctx(jit), IR_I16 as ir_type, addr);
    let cost_ref = crate::ext_opcache_jit_ir::ir_const_i16(jctx(jit), cost as i16);
    let ref_ = binop(jit, IR_SUB, IR_I16, loaded, cost_ref);
    _ir_store(jctx(jit), addr, ref_);
    let zero = crate::ext_opcache_jit_ir::ir_const_i16(jctx(jit), 0);
    let cond = cmpop(jit, IR_LE, ref_, zero);
    let if_overflow = _ir_if(jctx(jit), cond);

    _ir_if_true_cold(jctx(jit), if_overflow);
    let init = crate::ext_opcache_jit_ir::ir_const_i16(jctx(jit), ZEND_JIT_COUNTER_INIT);
    _ir_store(jctx(jit), addr, init);
    // ir_CALL_2(..., jit_FP(jit), jit_IP(jit)): gcc
    // evaluates arguments right-to-left.
    let ip = jit_ip(jit);
    let fp = jit_fp(jit);
    let func_ref = jit_const_func(jit, zend_jit_hot_func as usize, IR_FASTCALL_FUNC);
    _ir_call_2(jctx(jit), IR_VOID as ir_type, func_ref, fp, ip);
    let ip = jit_ip(jit);
    let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
    _ir_ijmp(jctx(jit), target);

    _ir_if_false(jctx(jit), if_overflow);
    let opcodes_addr = jit_add_offset(jit, func, 104); // opcodes
    let opcodes = _ir_load(jctx(jit), IR_ADDR as ir_type, opcodes_addr);
    let ip = jit_ip(jit);
    let diff = binop(jit, IR_SUB, IR_ADDR, ip, opcodes);
    let divisor = jit_const_addr(
        jit,
        size_of::<zend_op>() / size_of::<*const c_void>(),
    );
    let ref_ = binop(jit, IR_DIV, IR_ADDR, diff, divisor);

    let handlers = jit_add_offset(jit, jit_extension, 168); // orig_handlers
    let addr = binop(jit, IR_ADD, IR_ADDR, handlers, ref_);
    let target = _ir_load(jctx(jit), IR_ADDR as ir_type, addr);
    _ir_ijmp(jctx(jit), target);
    1
}

pub unsafe fn zend_jit_hybrid_func_hot_counter_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID || jit_globals.hot_func == 0 {
        return 0;
    }
    _zend_jit_hybrid_hot_counter_stub(
        jit,
        ((ZEND_JIT_COUNTER_INIT as i64 + jit_globals.hot_func - 1)
            / jit_globals.hot_func) as u32,
    )
}

pub unsafe fn zend_jit_hybrid_loop_hot_counter_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID || jit_globals.hot_loop == 0 {
        return 0;
    }
    _zend_jit_hybrid_hot_counter_stub(
        jit,
        ((ZEND_JIT_COUNTER_INIT as i64 + jit_globals.hot_loop - 1)
            / jit_globals.hot_loop) as u32,
    )
}

pub unsafe fn _zend_jit_orig_opline_handler(
    jit: *mut zend_jit_ctx,
    offset: ir_ref,
) -> ir_ref {
    let ip = jit_ip(jit);
    let addr = binop(jit, IR_ADD, IR_ADDR, offset, ip);
    _ir_load(jctx(jit), IR_ADDR as ir_type, addr)
}

pub unsafe fn zend_jit_orig_opline_handler(jit: *mut zend_jit_ctx) -> ir_ref {
    let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
    let func = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
    let reserved = jit_add_offset(
        jit,
        func,
        208 + (zend_func_info_rid as usize) * size_of::<*const c_void>(),
    );
    let jit_extension = _ir_load(jctx(jit), IR_ADDR as ir_type, reserved);
    let offset_addr = jit_add_offset(jit, jit_extension, 160); // offset
    let offset = _ir_load(jctx(jit), IR_ADDR as ir_type, offset_addr);
    _zend_jit_orig_opline_handler(jit, offset)
}

pub unsafe fn _zend_jit_hybrid_trace_counter_stub(
    jit: *mut zend_jit_ctx,
    cost: u32,
) -> c_int {
    let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
    let func = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
    let reserved = jit_add_offset(
        jit,
        func,
        208 + (zend_func_info_rid as usize) * size_of::<*const c_void>(),
    );
    let jit_extension = _ir_load(jctx(jit), IR_ADDR as ir_type, reserved);
    let offset_addr = jit_add_offset(jit, jit_extension, 160); // offset
    let offset = _ir_load(jctx(jit), IR_ADDR as ir_type, offset_addr);
    let ip = jit_ip(jit);
    let sum = binop(jit, IR_ADD, IR_ADDR, offset, ip);
    let counter_addr = jit_add_offset(jit, sum, 16); // trace_info.counter
    let addr = _ir_load(jctx(jit), IR_ADDR as ir_type, counter_addr);
    let loaded = _ir_load(jctx(jit), IR_I16 as ir_type, addr);
    let cost_ref = crate::ext_opcache_jit_ir::ir_const_i16(jctx(jit), cost as i16);
    let ref_ = binop(jit, IR_SUB, IR_I16, loaded, cost_ref);
    _ir_store(jctx(jit), addr, ref_);
    let zero = crate::ext_opcache_jit_ir::ir_const_i16(jctx(jit), 0);
    let cond = cmpop(jit, IR_LE, ref_, zero);
    let if_overflow = _ir_if(jctx(jit), cond);

    _ir_if_true_cold(jctx(jit), if_overflow);
    let init = crate::ext_opcache_jit_ir::ir_const_i16(jctx(jit), ZEND_JIT_COUNTER_INIT);
    _ir_store(jctx(jit), addr, init);
    let ip = jit_ip(jit);
    let fp = jit_fp(jit);
    let func_ref = jit_const_func(
        jit,
        zend_jit_trace_hot_root as usize,
        IR_FASTCALL_FUNC,
    );
    let ret = _ir_call_2(jctx(jit), IR_I32 as ir_type, func_ref, fp, ip);
    let zero = crate::ext_opcache_jit_ir::ir_const_i32(jctx(jit), 0);
    let cond = cmpop(jit, IR_LT, ret, zero);
    let if_halt = _ir_if(jctx(jit), cond);
    _ir_if_false(jctx(jit), if_halt);

    let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    jit_store_fp(jit, val);
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    let ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
    jit_store_ip(jit, ref_);
    let ip = jit_ip(jit);
    let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
    _ir_ijmp(jctx(jit), target);

    _ir_if_false(jctx(jit), if_overflow);
    let target = _zend_jit_orig_opline_handler(jit, offset);
    _ir_ijmp(jctx(jit), target);

    _ir_if_true(jctx(jit), if_halt);
    let handler = (*zend_jit_halt_op).handler;
    let func_ref = jit_const_opcode_handler_func(
        jit,
        core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
    );
    _ir_ijmp(jctx(jit), func_ref);
    1
}

pub unsafe fn zend_jit_hybrid_func_trace_counter_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID || jit_globals.hot_func == 0 {
        return 0;
    }
    _zend_jit_hybrid_trace_counter_stub(
        jit,
        ((ZEND_JIT_COUNTER_INIT as i64 + jit_globals.hot_func - 1)
            / jit_globals.hot_func) as u32,
    )
}

pub unsafe fn zend_jit_hybrid_ret_trace_counter_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID || jit_globals.hot_return == 0 {
        return 0;
    }
    _zend_jit_hybrid_trace_counter_stub(
        jit,
        ((ZEND_JIT_COUNTER_INIT as i64 + jit_globals.hot_return - 1)
            / jit_globals.hot_return) as u32,
    )
}

pub unsafe fn zend_jit_hybrid_loop_trace_counter_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND != ZEND_VM_KIND_HYBRID || jit_globals.hot_loop == 0 {
        return 0;
    }
    _zend_jit_hybrid_trace_counter_stub(
        jit,
        ((ZEND_JIT_COUNTER_INIT as i64 + jit_globals.hot_loop - 1)
            / jit_globals.hot_loop) as u32,
    )
}

pub unsafe fn zend_jit_trace_halt_stub(jit: *mut zend_jit_ctx) -> c_int {
    if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
        let handler = (*zend_jit_halt_op).handler;
        let func = jit_const_opcode_handler_func(
            jit,
            core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
        );
        _ir_tailcall(jctx(jit), IR_VOID as ir_type, func);
    } else if GCC_GLOBAL_REGS != 0 {
        jit_store_ip(jit, IR_NULL);
        _ir_return(jctx(jit), IR_UNUSED);
    } else {
        let bit = jit_const_addr(jit, ZEND_VM_ENTER_BIT);
        _ir_return(jctx(jit), bit); // ZEND_VM_RETURN
    }
    1
}

pub unsafe fn zend_jit_trace_escape_stub(jit: *mut zend_jit_ctx) -> c_int {
    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        let ip = jit_ip(jit);
        let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        zend_jit_tailcall_handler(jit, target);
    } else {
        let ip = jit_ip(jit);
        zend_jit_vm_enter(jit, ip);
    }
    1
}

pub unsafe fn zend_jit_trace_exit_stub(jit: *mut zend_jit_ctx) -> c_int {
    // EX(opline) = opline (gcc evaluates the value first)
    let ip = jit_ip(jit);
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    _ir_store(jctx(jit), ex_opline, ip);

    let func = jit_const_func(jit, zend_jit_trace_exit as usize, IR_FASTCALL_FUNC);
    let ret = _ir_exitcall(jctx(jit), func);

    let zero = crate::ext_opcache_jit_ir::ir_const_i32(jctx(jit), 0);
    let cond = cmpop(jit, IR_EQ, ret, zero);
    let if_zero = _ir_if(jctx(jit), cond);

    _ir_if_true(jctx(jit), if_zero);

    let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    jit_store_fp(jit, val);
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    let mut ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
    jit_store_ip(jit, ref_);

    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        let ip = jit_ip(jit);
        let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        zend_jit_tailcall_handler(jit, target);
    } else {
        zend_jit_vm_enter(jit, ref_);
    }

    _ir_if_false(jctx(jit), if_zero);

    let zero = crate::ext_opcache_jit_ir::ir_const_i32(jctx(jit), 0);
    let cond = cmpop(jit, IR_GE, ret, zero);
    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_trace_halt);
    _ir_guard(jctx(jit), cond, addr);

    let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    jit_store_fp(jit, val);

    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
    jit_store_ip(jit, ref_);

    // check for interrupt (try to avoid this ???)
    zend_jit_check_timeout(jit, core::ptr::null(), core::ptr::null());

    let addr = zend_jit_orig_opline_handler(jit);
    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        zend_jit_tailcall_handler(jit, addr);
    } else {
        // IR_TARGET_X86 cast block not compiled on x86_64.
        let ip = jit_ip(jit);
        let fp = jit_fp(jit);
        ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, addr, fp, ip);
        zend_jit_vm_enter(jit, ref_);
    }
    1
}

pub unsafe fn zend_jit_undefined_offset_stub(jit: *mut zend_jit_ctx) -> c_int {
    if GCC_GLOBAL_REGS != 0 {
        let func = jit_const_func(
            jit,
            zend_jit_undefined_long_key as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall(jctx(jit), IR_VOID as ir_type, func);
    } else {
        let fp = jit_fp(jit);
        let func = jit_const_func(
            jit,
            zend_jit_undefined_long_key as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall_1(jctx(jit), IR_VOID as ir_type, func, fp);
    }
    1
}

pub unsafe fn zend_jit_undefined_key_stub(jit: *mut zend_jit_ctx) -> c_int {
    if GCC_GLOBAL_REGS != 0 {
        let func = jit_const_func(
            jit,
            zend_jit_undefined_string_key as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall(jctx(jit), IR_VOID as ir_type, func);
    } else {
        let fp = jit_fp(jit);
        let func = jit_const_func(
            jit,
            zend_jit_undefined_string_key as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_tailcall_1(jctx(jit), IR_VOID as ir_type, func, fp);
    }
    1
}

pub unsafe fn zend_jit_cannot_add_element_stub(jit: *mut zend_jit_ctx) -> c_int {
    let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
    let opline = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
    let mask = ir_const_u8(jctx(jit), IS_TMP_VAR | IS_VAR);
    let addr = jit_add_offset(jit, opline, OP_RESULT_TYPE_OFFSET);
    let result_type = _ir_load(jctx(jit), IR_U8 as ir_type, addr);
    let cond = binop(jit, IR_AND, IR_U8, result_type, mask);
    let if_result_used = _ir_if(jctx(jit), cond);
    _ir_if_true(jctx(jit), if_result_used);

    let addr = jit_add_offset(jit, opline, OP_RESULT_OFFSET);
    let mut ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, addr);
    if size_of::<*const c_void>() == 8 {
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_ADDR as u32), ref_);
    }
    let fp = jit_fp(jit);
    let sum = binop(jit, IR_ADD, IR_ADDR, fp, ref_);
    let undef = ir_const_u32(jctx(jit), IS_UNDEF as u32);
    jit_set_z_type_info_ref(jit, sum, undef);
    merge_with_empty_false(jit, if_result_used);

    jit_throw_error_call(
        jit,
        0,
        c"Cannot add element to the array as the next element is already occupied"
            .as_ptr(),
    );
    _ir_return(jctx(jit), IR_UNUSED);
    1
}

unsafe fn zend_jit_assign_stub(
    jit: *mut zend_jit_ctx,
    val_type: u8,
    val_info: u32,
) -> c_int {
    let var = _ir_param(jctx(jit), IR_ADDR as ir_type, c"var".as_ptr(), 1);
    let val = _ir_param(jctx(jit), IR_ADDR as ir_type, c"val".as_ptr(), 2);
    let var_addr = zend_addr_ref_zval(var);
    let val_addr = zend_addr_ref_zval(val);
    if zend_jit_assign_to_variable(
        jit,
        core::ptr::null(),
        var_addr,
        var_addr,
        u32::MAX, // -1
        u32::MAX, // -1
        val_type,
        val_addr,
        val_info,
        0,
        0,
        false,
    ) == 0
    {
        return 0;
    }
    _ir_return(jctx(jit), IR_UNUSED);
    1
}

pub unsafe fn zend_jit_assign_const_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_assign_stub(jit, IS_CONST, MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN)
}

pub unsafe fn zend_jit_assign_tmp_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_assign_stub(jit, IS_TMP_VAR, MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN)
}

pub unsafe fn zend_jit_assign_var_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_assign_stub(
        jit,
        IS_VAR,
        MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN | MAY_BE_REF,
    )
}

pub unsafe fn zend_jit_assign_cv_noref_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_assign_stub(
        jit,
        IS_CV,
        MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN, /*|MAY_BE_UNDEF*/
    )
}

pub unsafe fn zend_jit_new_array_stub(jit: *mut zend_jit_ctx) -> c_int {
    let var = _ir_param(jctx(jit), IR_ADDR as ir_type, c"var".as_ptr(), 1);
    let var_addr = zend_addr_ref_zval(var);
    let func = jit_const_func(jit, _zend_new_array_0 as usize, IR_FASTCALL_FUNC);
    let ref_ = _ir_call(jctx(jit), IR_ADDR as ir_type, func);

    jit_set_z_ptr(jit, var_addr, ref_);
    jit_set_z_type_info(jit, var_addr, IS_ARRAY_EX);
    _ir_return(jctx(jit), ref_);
    1
}

pub unsafe fn zend_jit_assign_cv_stub(jit: *mut zend_jit_ctx) -> c_int {
    zend_jit_assign_stub(
        jit,
        IS_CV,
        MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN | MAY_BE_REF, /*|MAY_BE_UNDEF*/
    )
}

// JIT_STUBS(JIT_STUB) table (zend_jit_ir.c:240-283,
// 375-383); JIT_STUB_PREFIX is "JIT$$" on this
// target (zend_jit.c:70).
pub const JIT_STUB_PREFIX: &str = "JIT$$";

pub static zend_jit_stubs: [zend_jit_stub; jit_stub_id::jit_last_stub as usize] = [
    zend_jit_stub { name: c"JIT$$exception_handler".as_ptr(), stub: Some(zend_jit_exception_handler_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$exception_handler_undef".as_ptr(), stub: Some(zend_jit_exception_handler_undef_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$exception_handler_free_op2".as_ptr(), stub: Some(zend_jit_exception_handler_free_op2_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$exception_handler_free_op1_op2".as_ptr(), stub: Some(zend_jit_exception_handler_free_op1_op2_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$interrupt_handler".as_ptr(), stub: Some(zend_jit_interrupt_handler_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$leave_function_handler".as_ptr(), stub: Some(zend_jit_leave_function_handler_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$negative_shift".as_ptr(), stub: Some(zend_jit_negative_shift_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$mod_by_zero".as_ptr(), stub: Some(zend_jit_mod_by_zero_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$invalid_this".as_ptr(), stub: Some(zend_jit_invalid_this_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$undefined_function".as_ptr(), stub: Some(zend_jit_undefined_function_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$throw_cannot_pass_by_ref".as_ptr(), stub: Some(zend_jit_throw_cannot_pass_by_ref_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$icall_throw".as_ptr(), stub: Some(zend_jit_icall_throw_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$leave_throw".as_ptr(), stub: Some(zend_jit_leave_throw_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$hybrid_runtime_jit".as_ptr(), stub: Some(zend_jit_hybrid_runtime_jit_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$hybrid_profile_jit".as_ptr(), stub: Some(zend_jit_hybrid_profile_jit_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$hybrid_func_hot_counter".as_ptr(), stub: Some(zend_jit_hybrid_func_hot_counter_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$hybrid_loop_hot_counter".as_ptr(), stub: Some(zend_jit_hybrid_loop_hot_counter_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$hybrid_func_trace_counter".as_ptr(), stub: Some(zend_jit_hybrid_func_trace_counter_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$hybrid_ret_trace_counter".as_ptr(), stub: Some(zend_jit_hybrid_ret_trace_counter_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$hybrid_loop_trace_counter".as_ptr(), stub: Some(zend_jit_hybrid_loop_trace_counter_stub), flags: IR_SKIP_PROLOGUE | IR_START_BR_TARGET },
    zend_jit_stub { name: c"JIT$$trace_halt".as_ptr(), stub: Some(zend_jit_trace_halt_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$trace_escape".as_ptr(), stub: Some(zend_jit_trace_escape_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$trace_exit".as_ptr(), stub: Some(zend_jit_trace_exit_stub), flags: IR_SKIP_PROLOGUE },
    zend_jit_stub { name: c"JIT$$undefined_offset".as_ptr(), stub: Some(zend_jit_undefined_offset_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$undefined_key".as_ptr(), stub: Some(zend_jit_undefined_key_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$cannot_add_element".as_ptr(), stub: Some(zend_jit_cannot_add_element_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$assign_const".as_ptr(), stub: Some(zend_jit_assign_const_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$assign_tmp".as_ptr(), stub: Some(zend_jit_assign_tmp_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$assign_var".as_ptr(), stub: Some(zend_jit_assign_var_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$assign_cv_noref".as_ptr(), stub: Some(zend_jit_assign_cv_noref_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$assign_cv".as_ptr(), stub: Some(zend_jit_assign_cv_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
    zend_jit_stub { name: c"JIT$$new_array".as_ptr(), stub: Some(zend_jit_new_array_stub), flags: IR_FUNCTION | IR_FASTCALL_FUNC as u32 },
];

// ir_snapshot_create_t wrapper for jit_SNAPSHOT
// (zend_jit_ir.c:885: ctx->snapshot_create =
// (ir_snapshot_create_t)jit_SNAPSHOT).
unsafe extern "C" fn jit_snapshot_create(ctx: *mut ir_ctx, addr: ir_ref) {
    jit_snapshot(ctx as *mut zend_jit_ctx, addr)
}

const IR_GEN_ENDBR: u32 = 8192; // __CET__ & 1 (measured __CET__ == 3)
const IR_OPT_CODEGEN: u32 = 8388608;
const IR_NO_STACK_COMBINE: u32 = 4096;
const IR_X86_AVX: u32 = 32;

pub unsafe fn zend_jit_init_ctx(jit: *mut zend_jit_ctx, mut flags: u32) {
    // (__CET__ & 1) != 0 in this build.
    flags |= IR_GEN_ENDBR;
    flags |= crate::ext_opcache_jit_ir::IR_OPT_FOLDING
        | crate::ext_opcache_jit_ir::IR_OPT_CFG
        | IR_OPT_CODEGEN;

    ir_init(jctx(jit), flags, 256, 1024);
    (*jit).ctx.ret_type = -1;

    // IR_TARGET_X64
    (*jit).ctx.mflags |= default_mflags;
    if jit_globals.opt_flags & allowed_opt_flags & ZEND_JIT_CPU_AVX != 0 {
        (*jit).ctx.mflags |= IR_X86_AVX;
    }

    (*jit).ctx.fixed_regset = (1 << ZREG_FP) | (1 << ZREG_IP);
    if flags & IR_FUNCTION == 0 {
        (*jit).ctx.flags |= IR_NO_STACK_COMBINE;
        if ZEND_VM_KIND == ZEND_VM_KIND_CALL || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
            (*jit).ctx.flags |= IR_FUNCTION;
            /* Stack must be 16 byte aligned */
            /* TODO: select stack size ??? */
            // IR_TARGET_X86_64 (non-tailcall, non-Windows)
            (*jit).ctx.fixed_stack_frame_size = (size_of::<*const c_void>() * 9) as i32;
            /* 6 saved registers and 3 spill slots (8 bytes) */
            if GCC_GLOBAL_REGS != 0 {
                (*jit).ctx.fixed_save_regset =
                    IR_REGSET_PRESERVED & !((1 << ZREG_FP) | (1 << ZREG_IP));
            } else if ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
                (*jit).ctx.fixed_regset |= 1 << IR_REG_FP;
            } else {
                (*jit).ctx.fixed_save_regset = IR_REGSET_PRESERVED;
            }
            (*jit).ctx.fixed_call_stack_size = 16;
        } else {
            // ZEND_VM_HYBRID_JIT_RED_ZONE_SIZE is defined for
            // this build (measured 48 via the probe oracle).
            (*jit).ctx.fixed_stack_red_zone = 48;
            if (*jit).ctx.fixed_stack_red_zone > 16 {
                (*jit).ctx.fixed_stack_frame_size =
                    (*jit).ctx.fixed_stack_red_zone - 16;
                (*jit).ctx.fixed_call_stack_size = 16;
            }
            (*jit).ctx.flags |= crate::ext_opcache_jit_ir::IR_MERGE_EMPTY_ENTRIES;
            (*jit).ctx.fixed_regset |= 1 << IR_REG_FP; /* prevent %rbp (%r5) usage */
        }
    }

    (*jit).ctx.snapshot_create = Some(jit_snapshot_create);

    (*jit).op_array = core::ptr::null();
    (*jit).current_op_array = core::ptr::null();
    (*jit).ssa = core::ptr::null_mut();
    (*jit).name = core::ptr::null_mut();
    (*jit).last_valid_opline = core::ptr::null();
    (*jit).use_last_valid_opline = false;
    (*jit).track_last_valid_opline = false;
    (*jit).reuse_ip = false;
    (*jit).delayed_call_level = 0;
    delayed_call_chain = false;
    (*jit).b = -1;
    // non-ZTS: no tls field
    (*jit).fp = IR_UNUSED;
    (*jit).poly_func_ref = IR_UNUSED;
    (*jit).poly_this_ref = IR_UNUSED;
    (*jit).trace_loop_ref = IR_UNUSED;
    (*jit).return_inputs = IR_UNUSED;
    (*jit).bb_start_ref = core::ptr::null_mut();
    (*jit).bb_predecessors = core::ptr::null_mut();
    (*jit).bb_edges = core::ptr::null_mut();
    (*jit).trace = core::ptr::null_mut();
    (*jit).ra = core::ptr::null_mut();
    (*jit).delay_var = -1;
    (*jit).delay_refs = core::ptr::null_mut();
    (*jit).eg_exception_addr = 0;
    _zend_hash_init(&raw mut (*jit).addr_hash, 64, core::ptr::null(), false);
    (*jit).stub_addr = [0; jit_stub_id::jit_last_stub as usize];

    _ir_start(jctx(jit));
}

pub unsafe fn zend_jit_free_ctx(jit: *mut zend_jit_ctx) -> c_int {
    if !(*jit).name.is_null() {
        zend_string_release((*jit).name);
    }
    zend_hash_destroy(&raw mut (*jit).addr_hash);
    ir_free(jctx(jit));
    1
}

// ZEND_JIT_DEBUG_* (zend_jit.h:54-85, measured).
pub const ZEND_JIT_DEBUG_ASM: i64 = 1 << 0;
pub const ZEND_JIT_DEBUG_ASM_STUBS: i64 = 1 << 3;
pub const ZEND_JIT_DEBUG_PERF: i64 = 1 << 4;
pub const ZEND_JIT_DEBUG_PERF_DUMP: i64 = 1 << 5;
pub const ZEND_JIT_DEBUG_GDB: i64 = 1 << 8;
pub const ZEND_JIT_DEBUG_ASM_ADDR: i64 = 1 << 10;
pub const ZEND_JIT_DEBUG_IR_SRC: i64 = 1 << 24;
pub const ZEND_JIT_DEBUG_IR_FINAL: i64 = 1 << 25;
pub const ZEND_JIT_DEBUG_IR_AFTER_SCCP: i64 = 1 << 26;
pub const ZEND_JIT_DEBUG_IR_AFTER_CFG: i64 = 1 << 27;
pub const ZEND_JIT_DEBUG_IR_AFTER_GCM: i64 = 1 << 28;
pub const ZEND_JIT_DEBUG_IR_AFTER_SCHEDULE: i64 = 1 << 29;
pub const ZEND_JIT_DEBUG_IR_AFTER_REGS: i64 = 1 << 30;
pub const ZEND_JIT_DEBUG_IR_CODEGEN: i64 = 1 << 31;

pub unsafe fn zend_jit_ir_compile(
    ctx: *mut ir_ctx,
    size: *mut usize,
    name: *const c_char,
) -> *mut c_void {
    if jit_globals.debug & ZEND_JIT_DEBUG_IR_SRC != 0 {
        if !name.is_null() {
            fprintf(stderr, c"%s: ; after folding\n".as_ptr(), name);
        }
        ir_save(ctx, 0, stderr);
    }

    // ZEND_DEBUG is not defined in this build: no
    // ir_check calls.

    ir_build_def_use_lists(ctx);

    ir_sccp(ctx);

    if jit_globals.debug & ZEND_JIT_DEBUG_IR_AFTER_SCCP != 0 {
        if !name.is_null() {
            fprintf(stderr, c"%s: ; after SCCP\n".as_ptr(), name);
        }
        ir_save(ctx, 0, stderr);
    }

    ir_build_cfg(ctx);
    ir_build_dominators_tree(ctx);
    ir_find_loops(ctx);

    if jit_globals.debug & ZEND_JIT_DEBUG_IR_AFTER_CFG != 0 {
        if !name.is_null() {
            fprintf(stderr, c"%s: ; after CFG\n".as_ptr(), name);
        }
        ir_save(ctx, crate::ext_opcache_jit_ir::IR_SAVE_CFG, stderr);
    }

    ir_gcm(ctx);

    if jit_globals.debug & ZEND_JIT_DEBUG_IR_AFTER_GCM != 0 {
        if !name.is_null() {
            fprintf(stderr, c"%s: ; after GCM\n".as_ptr(), name);
        }
        ir_save(
            ctx,
            crate::ext_opcache_jit_ir::IR_SAVE_CFG
                | crate::ext_opcache_jit_ir::IR_SAVE_CFG_MAP,
            stderr,
        );
    }

    ir_schedule(ctx);

    if jit_globals.debug & ZEND_JIT_DEBUG_IR_AFTER_SCHEDULE != 0 {
        if !name.is_null() {
            fprintf(stderr, c"%s: ; after schedule\n".as_ptr(), name);
        }
        ir_save(ctx, crate::ext_opcache_jit_ir::IR_SAVE_CFG, stderr);
    }

    ir_match(ctx);
    // !IR_TARGET_AARCH64
    (*ctx).flags &= !crate::ext_opcache_jit_ir_ra::IR_USE_FRAME_POINTER;
    /* don't use FRAME_POINTER even with ALLOCA, TODO: cleanup this ??? */
    ir_assign_virtual_registers(ctx);
    ir_compute_live_ranges(ctx);
    ir_coalesce(ctx);
    ir_reg_alloc(ctx);

    if jit_globals.debug & ZEND_JIT_DEBUG_IR_AFTER_REGS != 0 {
        if !name.is_null() {
            fprintf(stderr, c"%s: ; after register allocation\n".as_ptr(), name);
        }
        ir_save(
            ctx,
            crate::ext_opcache_jit_ir::IR_SAVE_CFG
                | crate::ext_opcache_jit_ir::IR_SAVE_RULES
                | crate::ext_opcache_jit_ir::IR_SAVE_REGS,
            stderr,
        );
        ir_dump_live_ranges(ctx, stderr);
    }

    ir_schedule_blocks(ctx);

    if jit_globals.debug & (ZEND_JIT_DEBUG_IR_FINAL | ZEND_JIT_DEBUG_IR_CODEGEN) != 0 {
        if jit_globals.debug & ZEND_JIT_DEBUG_IR_CODEGEN != 0 {
            if !name.is_null() {
                fprintf(stderr, c"%s: ; codegen\n".as_ptr(), name);
            }
            ir_dump_codegen(ctx, stderr);
        } else {
            if !name.is_null() {
                fprintf(stderr, c"%s: ; final\n".as_ptr(), name);
            }
            ir_save(
                ctx,
                crate::ext_opcache_jit_ir::IR_SAVE_CFG
                    | crate::ext_opcache_jit_ir::IR_SAVE_RULES
                    | crate::ext_opcache_jit_ir::IR_SAVE_REGS,
                stderr,
            );
        }
    }

    let mut code_buffer = ir_code_buffer {
        start: dasm_buf,
        end: dasm_end,
        pos: *dasm_ptr,
    };
    (*ctx).code_buffer = &raw mut code_buffer;

    let entry = ir_emit_code(ctx, size);

    *dasm_ptr = code_buffer.pos;

    entry
}

pub const ACCEL_LOG_FATAL: c_int = 0;

pub unsafe fn zend_jit_setup_stubs() {
    let mut jit: zend_jit_ctx = core::mem::zeroed();
    let mut i: u32 = 0;
    while (i as usize) < zend_jit_stubs.len() {
        zend_jit_init_ctx(&raw mut jit, zend_jit_stubs[i as usize].flags);

        if zend_jit_stubs[i as usize].stub.unwrap()(&raw mut jit) == 0 {
            zend_jit_free_ctx(&raw mut jit);
            zend_jit_stub_handlers[i as usize] = core::ptr::null_mut();
            i += 1;
            continue;
        }

        let mut size: usize = 0;
        let entry = zend_jit_ir_compile(
            &raw mut jit.ctx,
            &raw mut size,
            zend_jit_stubs[i as usize].name,
        );
        if entry.is_null() {
            zend_jit_free_ctx(&raw mut jit);
            zend_accel_error_noreturn(
                ACCEL_LOG_FATAL,
                c"Could not enable JIT: could not compile stub".as_ptr(),
            );
        }

        zend_jit_stub_handlers[i as usize] = entry;

        if jit_globals.debug
            & (ZEND_JIT_DEBUG_ASM
                | ZEND_JIT_DEBUG_ASM_STUBS
                | ZEND_JIT_DEBUG_GDB
                | ZEND_JIT_DEBUG_PERF
                | ZEND_JIT_DEBUG_PERF_DUMP)
            != 0
        {
            // HAVE_CAPSTONE is not defined: no disasm
            // symbol registration / disassembly.
            // !_WIN32
            if jit_globals.debug & ZEND_JIT_DEBUG_GDB != 0 {
                ir_gdb_register(zend_jit_stubs[i as usize].name, entry, size, 0, 0);
            }

            if jit_globals.debug & (ZEND_JIT_DEBUG_PERF | ZEND_JIT_DEBUG_PERF_DUMP) != 0 {
                ir_perf_map_register(zend_jit_stubs[i as usize].name, entry, size);
                if jit_globals.debug & ZEND_JIT_DEBUG_PERF_DUMP != 0 {
                    ir_perf_jitdump_register(
                        zend_jit_stubs[i as usize].name,
                        entry,
                        size,
                    );
                }
            }
        }
        zend_jit_free_ctx(&raw mut jit);
        i += 1;
    }
}

pub unsafe fn zend_jit_setup_disasm() {
    // HAVE_CAPSTONE is not defined in this build: the
    // whole body (zend_jit_ir.c:3049-3258) is compiled
    // out, exactly as in C.
}

pub unsafe fn zend_jit_calc_trace_prologue_size() {
    let mut jit_ctx: zend_jit_ctx = core::mem::zeroed();
    let jit = &raw mut jit_ctx;

    zend_jit_init_ctx(
        jit,
        if ZEND_VM_KIND == ZEND_VM_KIND_CALL || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
            0
        } else {
            IR_START_BR_TARGET
        },
    );

    if GCC_GLOBAL_REGS == 0 {
        if ZEND_VM_KIND != ZEND_VM_KIND_TAILCALL {
            let execute_data_ref =
                _ir_param(jctx(jit), IR_ADDR as ir_type, c"execute_data".as_ptr(), 1);
            let opline_ref =
                _ir_param(jctx(jit), IR_ADDR as ir_type, c"opline".as_ptr(), 2);
            jit_store_fp(jit, execute_data_ref);
            jit_store_ip(jit, opline_ref);
        }
        (*jit).ctx.flags |= IR_FASTCALL_FUNC as u32;
    }

    _ir_unreachable(jctx(jit));

    let mut size: usize = 0;
    let entry = zend_jit_ir_compile(&raw mut (*jit).ctx, &raw mut size, c"JIT$trace_prologue".as_ptr());
    zend_jit_free_ctx(jit);

    if entry.is_null() {
        zend_accel_error_noreturn(
            ACCEL_LOG_FATAL,
            c"Could not enable JIT: could not compile prologue".as_ptr(),
        );
    }

    zend_jit_trace_prologue_size = size;
}

// ---- zend_jit_ir.c:3290-4676 (chunk 4: hybrid sp_adj,
// ---- setup/shutdown, PHP control-flow reconstruction,
// ---- bb_start/bb_end, cond_jmp/set_cond, exception and
// ---- undef checks, recv/osr/continue entries, handler/
// ---- tail_handler/call, spill/load/store var family,
// ---- update_regs).
//
// Build constants measured 2026-12-24 against the C
// oracle headers: ZEND_VM_KIND == ZEND_VM_KIND_HYBRID,
// GCC_GLOBAL_REGS == 1, ZEND_USE_ABS_CONST_ADDR == 0
// (RT_CONSTANT is opline-relative), HAVE_CAPSTONE not
// defined, _WIN64/ZTS blocks not compiled. Branches on
// those are kept in C shape. zend_jit_jmp_frameless_
// helper and zend_jit_undefined_op_helper
// (zend_jit_helpers.c) land with the helpers chunk;
// loud abort stubs until then (round-582 pattern), so
// zend_jit_jmp_frameless / zend_jit_type_check_undef /
// zend_jit_zval_check_undef are translated but cannot
// run yet, and zend_jit_setup is not callable until
// zend_jit_assign_to_variable lands (setup_stubs).
// Nothing here enables JIT.

pub const ZEND_BB_ENTRY: u32 = 1 << 4;
pub const ZEND_BB_RECV_ENTRY: u32 = 1 << 12;
pub const ZEND_BB_REACHABLE: u32 = 1 << 31;
pub const ZEND_FUNC_RECURSIVE_DIRECTLY: u32 = 1 << 8;
pub const IS_SMART_BRANCH_JMPZ: u8 = 1 << 4;
pub const ZEND_JMP_FL_HIT: zend_long = 2;
pub const IR_X86_CLDEMOTE: u32 = 1 << 8;
pub const HASH_FLAG_PACKED: u32 = 1 << 2;
// opcode numbers (zend_vm_opcodes.h, measured)
pub const ZEND_ASSIGN_DIM: u8 = 23;
pub const ZEND_ASSIGN_OBJ: u8 = 24;
pub const ZEND_ASSIGN_STATIC_PROP: u8 = 25;
pub const ZEND_ASSIGN_DIM_OP: u8 = 27;
pub const ZEND_ASSIGN_OBJ_OP: u8 = 28;
pub const ZEND_ASSIGN_STATIC_PROP_OP: u8 = 29;
pub const ZEND_ASSIGN_OBJ_REF: u8 = 32;
pub const ZEND_ASSIGN_STATIC_PROP_REF: u8 = 33;
pub const ZEND_DO_FCALL: u8 = 60;
pub const ZEND_RETURN: u8 = 62;
pub const ZEND_INCLUDE_OR_EVAL: u8 = 73;
pub const ZEND_FE_RESET_R: u8 = 77;
pub const ZEND_CATCH: u8 = 107;
pub const ZEND_THROW: u8 = 108;
pub const ZEND_DO_UCALL: u8 = 130;
pub const ZEND_DO_FCALL_BY_NAME: u8 = 131;
pub const ZEND_GENERATOR_CREATE: u8 = 139;
pub const ZEND_YIELD: u8 = 160;
pub const ZEND_FAST_CALL: u8 = 162;
pub const ZEND_FAST_RET: u8 = 163;
pub const ZEND_YIELD_FROM: u8 = 166;
pub const ZEND_SWITCH_LONG: u8 = 187;
pub const ZEND_SWITCH_STRING: u8 = 188;
pub const ZEND_MATCH: u8 = 195;
pub const ZEND_MATCH_ERROR: u8 = 197;
pub const ZEND_VERIFY_NEVER_TYPE: u8 = 201;
pub const ZEND_FRAMELESS_ICALL_3: u8 = 207;
pub const ZEND_DECLARE_ATTRIBUTED_CONST: u8 = 210;
// EG(uninitialized_zval) offset (measured offsetof = 0)
pub const EG_UNINITIALIZED_ZVAL_OFFSET: usize = 0;

extern "C" {
    fn execute_ex(execute_data: *mut c_void);
    static mut zend_touch_vm_stack_data: Option<unsafe extern "C" fn(*mut c_void)>;
    fn zend_cpu_supports(feature: c_int) -> c_int;
}

// zend_jit_helpers.c bodies land with the helpers
// chunk; loud abort stubs until then (round-582
// pattern), never silent no-ops. The builders below
// only take their addresses as IR constants.
jit_deferred_abort!(zend_jit_jmp_frameless_helper);
jit_deferred_abort!(zend_jit_undefined_op_helper);

// Z_LOAD/Z_STORE (zend_jit_internal.h:66-73): macros
// over the caller's jit->ra.
pub unsafe fn z_load(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> u32 {
    if !(*jit).ra.is_null() && (*(*jit).ra.add(z_ssa_var(addr) as usize)).ref_ != 0 {
        (*(*jit).ra.add(z_ssa_var(addr) as usize)).flags & (ZREG_LOAD as u32)
    } else {
        0
    }
}
pub unsafe fn z_store(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> u32 {
    if !(*jit).ra.is_null() && (*(*jit).ra.add(z_ssa_var(addr) as usize)).ref_ != 0 {
        (*(*jit).ra.add(z_ssa_var(addr) as usize)).flags & (ZREG_STORE as u32)
    } else {
        0
    }
}

// ir_MERGE_WITH (ir_builder.h:632)
unsafe fn merge_with(jit: *mut zend_jit_ctx, src2: ir_ref) {
    let end = _ir_end(jctx(jit));
    _ir_merge_2(jctx(jit), end, src2);
}

// !defined(ZEND_WIN32) && !defined(IR_TARGET_AARCH64)
// block (zend_jit_ir.c:3291-3342).
pub static mut zend_jit_hybrid_vm_sp_adj: usize = 0;

#[repr(C)]
pub struct zend_jit_unwind_arg {
    pub cnt: c_int,
    pub _pad: c_int,
    pub cfa: [usize; 3],
}

extern "C" {
    fn _Unwind_Backtrace(
        trace: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>,
        arg: *mut c_void,
    ) -> c_int;
    fn _Unwind_GetCFA(ctx: *mut c_void) -> usize;
}

pub unsafe extern "C" fn zend_jit_unwind_cb(ctx: *mut c_void, a: *mut c_void) -> c_int {
    let arg = a as *mut zend_jit_unwind_arg;
    (*arg).cfa[(*arg).cnt as usize] = _Unwind_GetCFA(ctx);
    (*arg).cnt += 1;
    if (*arg).cnt == 3 {
        return 5; // _URC_END_OF_STACK
    }
    0 // _URC_NO_REASON
}

pub unsafe extern "C" fn zend_jit_touch_vm_stack_data(_vm_stack_data: *mut c_void) {
    let mut arg: zend_jit_unwind_arg = core::mem::zeroed();
    _Unwind_Backtrace(
        Some(zend_jit_unwind_cb),
        &raw mut arg as *mut c_void,
    );
    if arg.cnt == 3 {
        zend_jit_hybrid_vm_sp_adj = arg.cfa[2] - arg.cfa[1];
    }
}

#[inline(never)]
pub unsafe fn zend_jit_set_sp_adj_vm() {
    let orig_zend_touch_vm_stack_data = zend_touch_vm_stack_data;
    zend_touch_vm_stack_data = Some(zend_jit_touch_vm_stack_data);
    execute_ex(core::ptr::null_mut()); // set sp_adj[SP_ADJ_VM]
    zend_touch_vm_stack_data = orig_zend_touch_vm_stack_data;
}

// zend_cpu_supports_sse2/avx (zend_cpuinfo.h static
// inlines over zend_cpu_supports; feature values
// measured in zend_cpuinfo.rs) and
// zend_cpu_supports_cldemote (PHP_HAVE_BUILTIN_CPU_
// SUPPORTS + GCC >= 11 in this build: __builtin_cpu_
// supports("cldemote"), CPUID.7:ECX bit 25).
pub unsafe fn zend_cpu_supports_sse2() -> c_int {
    zend_cpu_supports(2214592512u32 as c_int)
}
pub unsafe fn zend_cpu_supports_avx() -> c_int {
    zend_cpu_supports(268435456)
}
pub unsafe fn zend_cpu_supports_cldemote() -> c_int {
    let cpuid = ::core::arch::x86_64::__cpuid_count(7, 0);
    ((cpuid.ecx >> 25) & 1) as c_int
}

pub unsafe fn zend_jit_setup(reattached: bool) {
    // IR_TARGET_X86 block not compiled on x86_64.
    // IR_TARGET_X64:
    allowed_opt_flags = 0;
    if zend_cpu_supports_avx() != 0 {
        allowed_opt_flags |= ZEND_JIT_CPU_AVX;
    }
    if zend_cpu_supports_cldemote() != 0 {
        default_mflags |= IR_X86_CLDEMOTE;
    }
    // ZTS block not compiled (non-ZTS build).
    if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
        zend_jit_set_sp_adj_vm(); // set zend_jit_hybrid_vm_sp_adj
    }
    if jit_globals.debug & (ZEND_JIT_DEBUG_ASM | ZEND_JIT_DEBUG_ASM_STUBS) != 0 {
        zend_jit_setup_disasm();
    }
    if jit_globals.debug & ZEND_JIT_DEBUG_PERF_DUMP != 0 {
        ir_perf_jitdump_open();
    }
    let debug = jit_globals.debug;
    if debug & ZEND_JIT_DEBUG_ASM_STUBS == 0 {
        jit_globals.debug &= !(ZEND_JIT_DEBUG_IR_SRC
            | ZEND_JIT_DEBUG_IR_FINAL
            | ZEND_JIT_DEBUG_IR_CODEGEN
            | ZEND_JIT_DEBUG_IR_AFTER_SCCP
            | ZEND_JIT_DEBUG_IR_AFTER_CFG
            | ZEND_JIT_DEBUG_IR_AFTER_GCM
            | ZEND_JIT_DEBUG_IR_AFTER_SCHEDULE
            | ZEND_JIT_DEBUG_IR_AFTER_REGS);
    }
    zend_jit_calc_trace_prologue_size();
    if !reattached {
        zend_jit_setup_stubs();
    }
    jit_globals.debug = debug;
    // _WIN64 unwinder block not compiled.
}

pub unsafe fn zend_jit_shutdown_ir() {
    if jit_globals.debug & ZEND_JIT_DEBUG_PERF_DUMP != 0 {
        ir_perf_jitdump_close();
    }
    if jit_globals.debug & ZEND_JIT_DEBUG_GDB != 0 {
        ir_gdb_unregister_all();
    }
    // HAVE_CAPSTONE not defined: no ir_disasm_free.
}

/* PHP control flow reconstruction helpers */
pub unsafe fn jit_if_ex(jit: *mut zend_jit_ctx, condition: ir_ref, true_block: ir_ref) -> ir_ref {
    let ref_ = _ir_if(jctx(jit), condition);
    /* op3 is used as a temporary storage for PHP BB number to reconstruct PHP control flow.
     *
     * It's used in jit_IF_TRUE_FALSE_ex() to select IF_TRUE or IF_FALSE instructions
     * to start target block
     */
    ir_set_op(jctx(jit), ref_, 3, true_block);
    ref_
}

pub unsafe fn jit_if_true_false_ex(jit: *mut zend_jit_ctx, if_ref: ir_ref, true_block: ir_ref) {
    debug_assert!(jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE);
    debug_assert!(if_ref != 0);
    debug_assert!((*(*jit).ctx.ir_base.add(if_ref as usize)).op == IR_IF);
    debug_assert!((*(*jit).ctx.ir_base.add(if_ref as usize)).op3 != 0);
    if (*(*jit).ctx.ir_base.add(if_ref as usize)).op3 == true_block {
        _ir_if_true(jctx(jit), if_ref);
    } else {
        _ir_if_false(jctx(jit), if_ref);
    }
}

pub unsafe fn _zend_jit_add_predecessor_ref(
    jit: *mut zend_jit_ctx,
    b: c_int,
    pred: c_int,
    mut ref_: ir_ref,
) {
    debug_assert!(jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE);
    let bb = (*(*jit).ssa).cfg.blocks.add(b as usize);
    let mut p = (*(*jit).ssa)
        .cfg
        .predecessors
        .add((*bb).predecessor_offset as usize);
    let mut r = (*jit).bb_edges.add(*(*jit).bb_predecessors.add(b as usize) as usize);
    let mut i = 0;
    while i < (*bb).predecessors_count {
        if *p == pred {
            debug_assert!(*r == IR_UNUSED || *r == ref_);
            let header = *(*jit).bb_start_ref.add(b as usize);
            if header != 0 {
                /* this is back edge */
                debug_assert!((*(*jit).ctx.ir_base.add(header as usize)).op == IR_LOOP_BEGIN);
                if (*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_END {
                    (*(*jit).ctx.ir_base.add(ref_ as usize)).op = IR_LOOP_END;
                } else if (*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_IF {
                    jit_if_true_false_ex(jit, ref_, b);
                    ref_ = _ir_loop_end(jctx(jit));
                } else if (*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_SWITCH {
                    zend_jit_case_start(jit, pred, b, ref_);
                    ref_ = _ir_loop_end(jctx(jit));
                } else if (*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_UNREACHABLE {
                    _ir_begin(jctx(jit), ref_);
                    ref_ = _ir_loop_end(jctx(jit));
                } else {
                    unreachable!()
                }
                _ir_merge_set_op(jctx(jit), header, i + 1, ref_);
            }
            *r = ref_;
            return;
        }
        i += 1;
        p = p.add(1);
        r = r.add(1);
    }
    unreachable!()
}

pub unsafe fn _zend_jit_merge_smart_branch_inputs(
    jit: *mut zend_jit_ctx,
    true_label: u32,
    false_label: u32,
    true_inputs: ir_ref,
    false_inputs: ir_ref,
) {
    let mut true_path = IR_UNUSED;
    let mut false_path = IR_UNUSED;

    debug_assert!(jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE);
    if true_inputs != 0 {
        debug_assert!((*(*jit).ctx.ir_base.add(true_inputs as usize)).op == IR_END);
        if (*(*jit).ctx.ir_base.add(true_inputs as usize)).op2 == 0 {
            true_path = true_inputs;
        } else {
            _ir_merge_list(jctx(jit), true_inputs);
            true_path = _ir_end(jctx(jit));
        }
    }
    if false_inputs != 0 {
        debug_assert!((*(*jit).ctx.ir_base.add(false_inputs as usize)).op == IR_END);
        if (*(*jit).ctx.ir_base.add(false_inputs as usize)).op2 == 0 {
            false_path = false_inputs;
        } else {
            _ir_merge_list(jctx(jit), false_inputs);
            false_path = _ir_end(jctx(jit));
        }
    }

    if true_label == false_label && true_path != 0 && false_path != 0 {
        _ir_merge_2(jctx(jit), true_path, false_path);
        let end = _ir_end(jctx(jit));
        _zend_jit_add_predecessor_ref(jit, true_label as c_int, (*jit).b, end);
    } else if true_path == 0 && false_path == 0 {
        /* dead code */
        true_path = _ir_end(jctx(jit));
        _zend_jit_add_predecessor_ref(jit, true_label as c_int, (*jit).b, true_path);
    } else {
        if true_path != 0 {
            _zend_jit_add_predecessor_ref(jit, true_label as c_int, (*jit).b, true_path);
        }
        if false_path != 0 {
            _zend_jit_add_predecessor_ref(jit, false_label as c_int, (*jit).b, false_path);
        }
    }

    (*jit).b = -1;
}

pub unsafe fn _zend_jit_fix_merges(jit: *mut zend_jit_ctx) {
    debug_assert!(jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE);
    let count = (*(*jit).ssa).cfg.blocks_count;
    let mut p = (*jit).bb_start_ref;
    let mut i = 0;
    while i < count {
        let ref_ = *p;
        if ref_ != 0 {
            let insn = (*jit).ctx.ir_base.add(ref_ as usize);
            if (*insn).op == IR_MERGE || (*insn).op == IR_LOOP_BEGIN {
                let n = (*insn).inputs_count as ir_ref;
                /* Remove IS_UNUSED inputs */
                let mut j: ir_ref = 0;
                let mut k: ir_ref = 0;
                // insn->ops + 1 (ir.h: ops overlays op1..)
                let mut q = &raw mut (*insn).op1;
                let mut r = q;
                while j < n {
                    if *q != 0 {
                        if q != r {
                            *r = *q;
                            let mut phi = insn.add(1 + ((n >> 2) as usize));
                            while (*phi).op == IR_PI {
                                phi = phi.add(1);
                            }
                            while (*phi).op == IR_PHI {
                                crate::ext_opcache_jit_ir::ir_insn_set_op(
                                    phi,
                                    k + 2,
                                    ir_insn_op(phi, j + 2),
                                );
                                phi = phi.add(1 + (((n + 1) >> 2) as usize));
                            }
                        }
                        k += 1;
                        r = r.add(1);
                    }
                    j += 1;
                    q = q.add(1);
                }
                if k != n {
                    /* BEGIN reads op2 as a label, so clear the vacated inputs */
                    while r != q {
                        *r = IR_UNUSED;
                        r = r.add(1);
                    }
                    if k <= 1 {
                        (*insn).op = IR_BEGIN;
                        (*insn).inputs_count = 0;
                    } else {
                        (*insn).inputs_count = k as u16;
                    }
                    let mut n2 = 1 + (n >> 2);
                    let mut k2 = 1 + (k >> 2);
                    while k2 != n2 {
                        // (insn+k2)->optx = IR_NOP
                        let tail = insn.add(k2 as usize);
                        (*tail).op = IR_NOP;
                        (*tail).type_ = 0;
                        (*tail).inputs_count = 0;
                        k2 += 1;
                    }
                    let mut phi = insn.add(1 + ((n >> 2) as usize));
                    while (*phi).op == IR_PI {
                        phi = phi.add(1);
                    }
                    while (*phi).op == IR_PHI {
                        if k <= 1 {
                            (*phi).op = IR_COPY;
                            (*phi).op1 = (*phi).op2;
                            (*phi).op2 = 1;
                            (*phi).inputs_count = 0;
                        } else {
                            (*phi).inputs_count = (k + 1) as u16;
                        }
                        n2 = 1 + ((n + 1) >> 2);
                        k2 = 1 + ((k + 1) >> 2);
                        while k2 != n2 {
                            let tail = phi.add(k2 as usize);
                            (*tail).op = IR_NOP;
                            (*tail).type_ = 0;
                            (*tail).inputs_count = 0;
                            k2 += 1;
                        }
                        phi = phi.add(1 + (((n + 1) >> 2) as usize));
                    }
                }
            }
        }
        i += 1;
        p = p.add(1);
    }
}

pub unsafe fn zend_jit_case_start(
    jit: *mut zend_jit_ctx,
    switch_b: c_int,
    case_b: c_int,
    switch_ref: ir_ref,
) {
    let bb = (*(*jit).ssa).cfg.blocks.add(switch_b as usize);
    let opline = (*(*jit).op_array)
        .opcodes
        .add(((*bb).start + (*bb).len - 1) as usize);

    if (*opline).opcode == ZEND_SWITCH_LONG
        || (*opline).opcode == ZEND_SWITCH_STRING
        || (*opline).opcode == ZEND_MATCH
    {
        // HashTable *jumptable = Z_ARRVAL_P(RT_CONSTANT(opline, opline->op2));
        // RT_CONSTANT (non-abs): (zval*)((char*)opline + (int32_t)node.constant)
        let zv_const = (opline as *const u8).add((*opline).op2.constant as i32 as isize as usize)
            as *const zval;
        let jumptable = (*zv_const).value.ptr as *mut HashTable;
        // ZEND_OFFSET_TO_OPLINE(opline, opline->extended_value)
        let default_opline = (opline as *const u8)
            .add((*opline).extended_value as i32 as isize as usize)
            as *const zend_op;
        let default_b = *(*(*jit).ssa)
            .cfg
            .map
            .add(default_opline.offset_from((*(*jit).op_array).opcodes) as usize)
            as c_int;
        let mut list = IR_UNUSED;
        let mut first = true;

        // ZEND_HASH_FOREACH_VAL(jumptable, zv): packed
        // iterates arPacked zvals, non-packed Bucket.val
        // (Bucket sizeof 32, val@0 measured); HashTable
        // u.flags@8, arData/arPacked@16 (measured).
        let ht_flags = *((jumptable as *const u8).add(8) as *const u32);
        let ar_packed = *((jumptable as *const u8).add(16) as *const *mut zval);
        let n_used = *(jumptable as *const u32) as usize; // nNumUsed@0
        let mut idx_i = 0usize;
        while idx_i < n_used {
            let zv: *mut zval = if ht_flags & HASH_FLAG_PACKED != 0 {
                ar_packed.add(idx_i)
            } else {
                (ar_packed as *mut u8).add(idx_i * 32) as *mut zval
            };
            if z_type_p(zv) != IS_UNDEF {
                let target = (opline as *const u8).add(z_lval_p(zv) as i32 as isize as usize)
                    as *const zend_op;
                let b = *(*(*jit).ssa)
                    .cfg
                    .map
                    .add(target.offset_from((*(*jit).op_array).opcodes) as usize)
                    as c_int;
                if b == case_b {
                    if !first {
                        list = _ir_end_list(jctx(jit), list);
                    }
                    let idx = if ht_flags & HASH_FLAG_PACKED != 0 {
                        ir_const_i64(jctx(jit), idx_i as i64)
                    } else {
                        ir_const_i64(jctx(jit), idx_i as i64)
                    };
                    _ir_case_val(jctx(jit), switch_ref, idx);
                    first = false;
                }
            }
            idx_i += 1;
        }
        if default_b == case_b {
            if !first {
                list = _ir_end_list(jctx(jit), list);
            }
            if (*(*jit).ctx.ir_base.add(switch_ref as usize)).op3 != 0 {
                /* op3 may contain a list of additional "default" path inputs for MATCH */
                let ref_ = (*(*jit).ctx.ir_base.add(switch_ref as usize)).op3;
                (*(*jit).ctx.ir_base.add(switch_ref as usize)).op3 = IS_UNDEF as ir_ref;
                debug_assert!((*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_END);
                let mut end = ref_;
                while (*(*jit).ctx.ir_base.add(end as usize)).op2 != 0 {
                    debug_assert!((*(*jit).ctx.ir_base.add(end as usize)).op == IR_END);
                    end = (*(*jit).ctx.ir_base.add(end as usize)).op2;
                }
                (*(*jit).ctx.ir_base.add(end as usize)).op2 = list;
                list = ref_;
            }
            _ir_case_default(jctx(jit), switch_ref);
        }
        if list != 0 {
            list = _ir_end_list(jctx(jit), list);
            _ir_merge_list(jctx(jit), list);
        }
    } else {
        unreachable!()
    }
}

pub unsafe fn zend_jit_bb_start(jit: *mut zend_jit_ctx, b: c_int) -> c_int {
    debug_assert!(jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE);
    debug_assert!(b < (*(*jit).ssa).cfg.blocks_count);
    let bb = (*(*jit).ssa).cfg.blocks.add(b as usize);
    debug_assert!((*bb).flags & ZEND_BB_REACHABLE != 0);
    let n = (*bb).predecessors_count;
    let mut bb_start: ir_ref;

    if n == 0 {
        /* pass */
        debug_assert!(ctx_control(jctx(jit)) != 0);
        // ZEND_DEBUG block not compiled (release build).
        bb_start = 1;
        if (*(*jit).ssa).cfg.flags & ZEND_FUNC_RECURSIVE_DIRECTLY != 0 {
            /* prvent END/BEGIN merging */
            let end = _ir_end(jctx(jit));
            let begin = ir_emit1(jctx(jit), IR_BEGIN as u32, end);
            crate::ext_opcache_jit_ir::set_ctx_control(jctx(jit), begin);
            bb_start = ctx_control(jctx(jit));
        }
    } else if n == 1 {
        debug_assert!(ctx_control(jctx(jit)) == 0);
        let pred = *(*(*jit).ssa)
            .cfg
            .predecessors
            .add((*bb).predecessor_offset as usize);
        let ref_ = *(*jit).bb_edges.add(*(*jit).bb_predecessors.add(b as usize) as usize);
        if ref_ == IR_UNUSED {
            if ctx_control(jctx(jit)) == 0 {
                _ir_begin(jctx(jit), IR_UNUSED); /* unreachable block */
            }
        } else {
            let op = (*(*jit).ctx.ir_base.add(ref_ as usize)).op;
            if op == IR_IF {
                if ctx_control(jctx(jit)) == 0 {
                    jit_if_true_false_ex(jit, ref_, b);
                } else {
                    let entry_path = _ir_end(jctx(jit));
                    jit_if_true_false_ex(jit, ref_, b);
                    merge_with(jit, entry_path);
                }
            } else if op == IR_SWITCH {
                zend_jit_case_start(jit, pred, b, ref_);
            } else {
                if ctx_control(jctx(jit)) == 0 {
                    debug_assert!(op == IR_END || op == IR_UNREACHABLE || op == IR_RETURN);
                    if (*(*(*jit).ssa).cfg.blocks.add(b as usize)).flags & ZEND_BB_RECV_ENTRY != 0
                        && (*(*jit).ssa).cfg.flags & ZEND_FUNC_RECURSIVE_DIRECTLY != 0
                    {
                        /* prvent END/BEGIN merging */
                        let begin = ir_emit1(jctx(jit), IR_BEGIN as u32, ref_);
                        crate::ext_opcache_jit_ir::set_ctx_control(jctx(jit), begin);
                    } else {
                        _ir_begin(jctx(jit), ref_);
                    }
                } else {
                    merge_with(jit, ref_);
                }
            }
        }
        bb_start = ctx_control(jctx(jit));
    } else {
        let mut forward_edges_count = 0;
        let mut back_edges_count = 0;
        let mut entry_path = IR_UNUSED;
        // ALLOCA_FLAG(use_heap) / do_alloca: heap buffer
        // via emalloc (alloca only affects lifetime).
        let pred_refs = _emalloc((n as usize) * core::mem::size_of::<ir_ref>()) as *mut ir_ref;

        debug_assert!(ctx_control(jctx(jit)) == 0);
        if ctx_control(jctx(jit)) != 0 {
            entry_path = _ir_end(jctx(jit));
        }
        let mut i = 0;
        let mut p = (*(*jit).ssa)
            .cfg
            .predecessors
            .add((*bb).predecessor_offset as usize);
        while i < n {
            let pred = *p;
            if *(*jit).bb_start_ref.add(pred as usize) != 0 {
                /* forward edge */
                forward_edges_count += 1;
                let ref_ = *(*jit)
                    .bb_edges
                    .add((*(*jit).bb_predecessors.add(b as usize) + i) as usize);
                if ref_ == IR_UNUSED {
                    /* dead edge */
                    *pred_refs.add(i as usize) = IR_UNUSED;
                } else {
                    let op = (*(*jit).ctx.ir_base.add(ref_ as usize)).op;
                    if op == IR_IF {
                        jit_if_true_false_ex(jit, ref_, b);
                        *pred_refs.add(i as usize) = _ir_end(jctx(jit));
                    } else if op == IR_SWITCH {
                        zend_jit_case_start(jit, pred, b, ref_);
                        *pred_refs.add(i as usize) = _ir_end(jctx(jit));
                    } else {
                        debug_assert!(op == IR_END || op == IR_UNREACHABLE || op == IR_RETURN);
                        *pred_refs.add(i as usize) = ref_;
                    }
                }
            } else {
                /* backward edge */
                back_edges_count += 1;
                *pred_refs.add(i as usize) = IR_UNUSED;
            }
            p = p.add(1);
            i += 1;
        }

        if (*bb).flags & ZEND_BB_LOOP_HEADER != 0 {
            debug_assert!(back_edges_count != 0);
            debug_assert!(forward_edges_count != 0);
            _ir_merge_n(jctx(jit), n, pred_refs);
            (*(*jit).ctx.ir_base.add(ctx_control(jctx(jit)) as usize)).op = IR_LOOP_BEGIN;
            bb_start = ctx_control(jctx(jit));
            if entry_path != 0 {
                merge_with(jit, entry_path);
            }
        } else {
            // ZEND_ASSERT(back_edges_count != 0) is
            // commented out upstream.
            /* edges from exceptional blocks may be counted as back edges */
            _ir_merge_n(jctx(jit), n, pred_refs);
            bb_start = ctx_control(jctx(jit));
            if entry_path != 0 {
                merge_with(jit, entry_path);
            }
        }
        _efree(pred_refs as *mut c_void);
    }
    (*jit).b = b;
    *(*jit).bb_start_ref.add(b as usize) = bb_start;

    if (*bb).flags & ZEND_BB_ENTRY != 0
        || ((*bb).idom >= 0
            && *(*jit).bb_start_ref.add((*bb).idom as usize) < (*jit).ctx.fold_cse_limit)
    {
        (*jit).ctx.fold_cse_limit = bb_start;
    }

    1
}

pub unsafe fn zend_jit_bb_end(jit: *mut zend_jit_ctx, b: c_int) -> c_int {
    debug_assert!(jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE);
    if (*jit).b != b {
        return 1;
    }

    let bb = (*(*jit).ssa).cfg.blocks.add(b as usize);
    debug_assert!((*bb).successors_count != 0);
    let succ: c_int;
    if (*bb).successors_count == 1 {
        succ = *(*bb).successors.add(0);
    } else {
        let opline = (*(*jit).op_array)
            .opcodes
            .add(((*bb).start + (*bb).len - 1) as usize);
        /* Use only the following successor of SWITCH and FE_RESET_R */
        debug_assert!(
            (*opline).opcode == ZEND_SWITCH_LONG
                || (*opline).opcode == ZEND_SWITCH_STRING
                || (*opline).opcode == ZEND_MATCH
                || (*opline).opcode == ZEND_FE_RESET_R
        );
        succ = b + 1;
    }
    let end = _ir_end(jctx(jit));
    _zend_jit_add_predecessor_ref(jit, succ, b, end);
    (*jit).b = -1;
    1
}

pub unsafe fn jit_cmp_ip(jit: *mut zend_jit_ctx, op: u8, next_opline: *const zend_op) -> ir_ref {
    // #if 1 branch upstream.
    let ref_ = jit_ip32(jit);
    let c = ir_const_u32(jctx(jit), next_opline as usize as u32);
    cmpop(jit, op, ref_, c)
}

pub unsafe fn zend_jit_jmp_frameless(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    exit_addr: *const c_void,
    guard: zend_long,
) -> c_int {
    // JIT: CACHED_PTR(opline->extended_value)
    let ex_rtc = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
    let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_rtc);
    let cache_slot_ref = jit_add_offset(jit, rtc, (*opline).extended_value as usize);
    let cache_result = _ir_load(jctx(jit), IR_LONG as ir_type, cache_slot_ref);

    // JIT: if (UNEXPECTED(!result))
    let if_ref = _ir_if(jctx(jit), cache_result);
    _ir_if_false_cold(jctx(jit), if_ref);
    // zval *func_name_zv = RT_CONSTANT(opline, opline->op1)
    let func_name_zv = (opline as *const u8).add((*opline).op1.constant as i32 as isize as usize);
    // C evaluates ir_CALL_2 arguments right-to-left:
    // ir_CONST_ADDR before ir_CONST_FC_FUNC.
    let name_ref = jit_const_addr(jit, func_name_zv as usize);
    let func = jit_const_func(jit, zend_jit_jmp_frameless_helper as usize, IR_FASTCALL_FUNC);
    let function_result = _ir_call_2(
        jctx(jit),
        IR_LONG as ir_type,
        func,
        name_ref,
        cache_slot_ref,
    );
    merge_with_empty_true(jit, if_ref);

    let phi_result = _ir_phi_2(jctx(jit), IR_LONG as ir_type, function_result, cache_result);

    if !exit_addr.is_null() {
        // ir_GUARD arguments evaluate right-to-left.
        let addr = jit_const_addr(jit, exit_addr as usize);
        let c = ir_const_i64(jctx(jit), guard);
        let eq = cmpop(jit, IR_EQ, phi_result, c);
        _ir_guard(jctx(jit), eq, addr);
    } else {
        debug_assert!((*jit).b >= 0);
        let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);
        // JIT: if (result == ZEND_JMP_FL_HIT)
        let c = ir_const_i64(jctx(jit), ZEND_JMP_FL_HIT);
        let eq = cmpop(jit, IR_EQ, phi_result, c);
        let ref_ = jit_if_ex(jit, eq, *(*bb).successors.add(0));
        _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(0), (*jit).b, ref_);
        _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(1), (*jit).b, ref_);
        (*jit).b = -1;
    }

    1
}

pub unsafe fn zend_jit_cond_jmp(
    jit: *mut zend_jit_ctx,
    next_opline: *const zend_op,
    target_block: c_int,
) -> c_int {
    debug_assert!((*jit).b >= 0);
    let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);

    debug_assert!((*bb).successors_count == 2);
    if *(*bb).successors.add(0) == *(*bb).successors.add(1) {
        let end = _ir_end(jctx(jit));
        _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(0), (*jit).b, end);
        (*jit).b = -1;
        zend_jit_set_last_valid_opline(jit, next_opline);
        return 1;
    }

    let cmp = jit_cmp_ip(jit, IR_NE, next_opline);
    let ref_ = jit_if_ex(jit, cmp, target_block);

    _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(0), (*jit).b, ref_);
    _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(1), (*jit).b, ref_);

    (*jit).b = -1;
    zend_jit_set_last_valid_opline(jit, next_opline);

    1
}

pub unsafe fn zend_jit_set_cond(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    next_opline: *const zend_op,
    var: u32,
) -> c_int {
    let op = if (*opline).result_type & IS_SMART_BRANCH_JMPZ != 0 {
        IR_EQ
    } else {
        IR_NE
    };
    // ir_ADD_U32 arguments evaluate right-to-left:
    // ir_CONST_U32(IS_FALSE) before jit_CMP_IP.
    let c = ir_const_u32(jctx(jit), IS_FALSE as u32);
    let cmp = jit_cmp_ip(jit, op, next_opline);
    let zext = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), cmp);
    let ref_ = binop(jit, IR_ADD, IR_U32, zext, c);

    // EX_VAR(var) = ...
    let fp = jit_fp(jit);
    let dst = jit_add_offset(jit, fp, (var as usize) + 8); // offsetof(zval, u1.type_info)
    _ir_store(jctx(jit), dst, ref_);

    zend_jit_reset_last_valid_opline(jit);
    zend_jit_set_ip(jit, next_opline.sub(1))
}

/* PHP JIT handlers */
pub unsafe fn zend_jit_check_exception(jit: *mut zend_jit_ctx) {
    // ir_GUARD_NOT arguments evaluate right-to-left:
    // jit_STUB_ADDR before jit_EG_exception/load.
    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    let eg = jit_eg_exception(jit);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    _ir_guard_not(jctx(jit), val, addr);
}

pub unsafe fn zend_jit_check_exception_undef_result(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
) {
    let addr = jit_stub_addr(
        jit,
        if (*opline).result_type & (IS_TMP_VAR | IS_VAR) != 0 {
            jit_stub_id::jit_stub_exception_handler_undef
        } else {
            jit_stub_id::jit_stub_exception_handler
        },
    );
    let eg = jit_eg_exception(jit);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    _ir_guard_not(jctx(jit), val, addr);
}

pub unsafe fn zend_jit_type_check_undef(
    jit: *mut zend_jit_ctx,
    type_: ir_ref,
    var: u32,
    opline: *const zend_op,
    check_exception: bool,
    in_cold_path: bool,
    undef_result: bool,
) {
    let if_def = _ir_if(jctx(jit), type_);
    if !in_cold_path {
        _ir_if_false_cold(jctx(jit), if_def);
    } else {
        _ir_if_false(jctx(jit), if_def);
    }
    if !opline.is_null() {
        jit_set_ex_opline(jit, opline);
    }
    // ir_CALL_1 arguments evaluate right-to-left.
    let c = ir_const_u32(jctx(jit), var);
    let func = jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, c);
    if check_exception {
        if undef_result {
            zend_jit_check_exception_undef_result(jit, opline);
        } else {
            zend_jit_check_exception(jit);
        }
    }
    merge_with_empty_true(jit, if_def);
}

pub unsafe fn zend_jit_zval_check_undef(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
    var: u32,
    opline: *const zend_op,
    check_exception: bool,
) -> ir_ref {
    let t = jit_z_type_ref(jit, ref_);
    let if_def = _ir_if(jctx(jit), t);
    _ir_if_false_cold(jctx(jit), if_def);

    if !opline.is_null() {
        jit_set_ex_opline(jit, opline);
    }

    // ir_CALL_1 arguments evaluate right-to-left.
    let c = ir_const_u32(jctx(jit), var);
    let func = jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, c);

    if check_exception {
        zend_jit_check_exception(jit);
    }

    let ref2 = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);

    merge_with_empty_true(jit, if_def);

    _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_)
}

pub unsafe fn zend_jit_recv_entry(jit: *mut zend_jit_ctx, b: c_int) {
    let bb = (*(*jit).ssa).cfg.blocks.add(b as usize);
    debug_assert!((*bb).predecessors_count > 0);

    let pred = *(*jit).bb_predecessors.add(b as usize);
    let ref_ = *(*jit).bb_edges.add(pred as usize);

    debug_assert!(ref_ != 0);
    debug_assert!((*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_END);

    /* Insert a MERGE block with additional ENTRY input between predecessor and this one */
    _ir_entry(jctx(jit), ref_, (*bb).start);
    if GCC_GLOBAL_REGS == 0 && ZEND_VM_KIND != ZEND_VM_KIND_TAILCALL {
        /* 2 and 3 are hardcoded reference to IR_PARAMs */
        debug_assert!((*(*jit).ctx.ir_base.add(2)).op == IR_PARAM);
        debug_assert!((*(*jit).ctx.ir_base.add(2)).op3 == 1);
        jit_store_fp(jit, 2);
        debug_assert!((*(*jit).ctx.ir_base.add(3)).op == IR_PARAM);
        debug_assert!((*(*jit).ctx.ir_base.add(3)).op3 == 2);
        jit_store_ip(jit, 3);
    }

    merge_with(jit, ref_);
    *(*jit).bb_edges.add(pred as usize) = _ir_end(jctx(jit));
}

pub unsafe fn zend_jit_osr_entry(jit: *mut zend_jit_ctx, b: c_int) {
    let bb = (*(*jit).ssa).cfg.blocks.add(b as usize);
    let ref_ = _ir_end(jctx(jit));

    /* Insert a MERGE block with additional ENTRY input between predecessor and this one */
    _ir_entry(jctx(jit), ref_, (*bb).start);
    if GCC_GLOBAL_REGS == 0 && ZEND_VM_KIND != ZEND_VM_KIND_TAILCALL {
        /* 2 and 3 are hardcoded reference to IR_PARAMs */
        debug_assert!((*(*jit).ctx.ir_base.add(2)).op == IR_PARAM);
        debug_assert!((*(*jit).ctx.ir_base.add(2)).op3 == 1);
        jit_store_fp(jit, 2);
        debug_assert!((*(*jit).ctx.ir_base.add(3)).op == IR_PARAM);
        debug_assert!((*(*jit).ctx.ir_base.add(3)).op3 == 2);
        jit_store_ip(jit, 3);
    }

    merge_with(jit, ref_);
}

pub unsafe fn zend_jit_continue_entry(
    jit: *mut zend_jit_ctx,
    src: ir_ref,
    label: u32,
) -> ir_ref {
    _ir_entry(jctx(jit), src, label as ir_ref);
    if GCC_GLOBAL_REGS == 0 && ZEND_VM_KIND != ZEND_VM_KIND_TAILCALL {
        /* 2 and 3 are hardcoded reference to IR_PARAMs */
        debug_assert!((*(*jit).ctx.ir_base.add(2)).op == IR_PARAM);
        debug_assert!((*(*jit).ctx.ir_base.add(2)).op3 == 1);
        jit_store_fp(jit, 2);
        debug_assert!((*(*jit).ctx.ir_base.add(3)).op == IR_PARAM);
        debug_assert!((*(*jit).ctx.ir_base.add(3)).op3 == 2);
        jit_store_ip(jit, 3);
    }
    _ir_end(jctx(jit))
}

pub unsafe fn zend_jit_handler(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    may_throw: c_int,
) -> c_int {
    zend_jit_set_ip(jit, opline);
    if GCC_GLOBAL_REGS != 0 {
        let handler = zend_get_opcode_handler_func(opline);
        let func = jit_const_func(jit, handler as usize, 0);
        _ir_call(jctx(jit), IR_VOID as ir_type, func);
    } else if ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        let handler = zend_get_opcode_handler_func(opline);
        let func = jit_const_func(jit, handler as usize, IR_FASTCALL_FUNC);
        let fp = jit_fp(jit);
        let ip = jit_ip(jit);
        let mut ip_ref = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, fp, ip);
        if zend_interrupt_function.is_some() {
            let c = jit_const_addr(jit, !ZEND_VM_ENTER_BIT);
            ip_ref = binop(jit, IR_AND, IR_ADDR, ip_ref, c);
        }
        jit_store_ip(jit, ip_ref);
    } else {
        let handler = (*opline).handler;
        let func = jit_const_func(jit, handler as usize, IR_FASTCALL_FUNC);
        let fp = jit_fp(jit);
        let ip = jit_ip(jit);
        let mut ip_ref = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, fp, ip);
        if zend_interrupt_function.is_some() {
            let c = jit_const_addr(jit, !ZEND_VM_ENTER_BIT);
            ip_ref = binop(jit, IR_AND, IR_ADDR, ip_ref, c);
        }
        jit_store_ip(jit, ip_ref);
    }
    if may_throw != 0 {
        zend_jit_check_exception(jit);
    }
    /* Skip the following OP_DATA */
    match (*opline).opcode {
        ZEND_ASSIGN_DIM
        | ZEND_ASSIGN_OBJ
        | ZEND_ASSIGN_STATIC_PROP
        | ZEND_ASSIGN_DIM_OP
        | ZEND_ASSIGN_OBJ_OP
        | ZEND_ASSIGN_STATIC_PROP_OP
        | ZEND_ASSIGN_STATIC_PROP_REF
        | ZEND_ASSIGN_OBJ_REF
        | ZEND_FRAMELESS_ICALL_3
        | ZEND_DECLARE_ATTRIBUTED_CONST => {
            zend_jit_set_last_valid_opline(jit, opline.add(2));
        }
        _ => {
            zend_jit_set_last_valid_opline(jit, opline.add(1));
        }
    }
    1
}

pub unsafe fn zend_jit_tail_handler(jit: *mut zend_jit_ctx, opline: *const zend_op) -> c_int {
    zend_jit_set_ip(jit, opline);
    if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
        if (*opline).opcode == ZEND_DO_UCALL
            || (*opline).opcode == ZEND_DO_FCALL_BY_NAME
            || (*opline).opcode == ZEND_DO_FCALL
            || (*opline).opcode == ZEND_RETURN
        {
            /* Use inlined HYBRID VM handler */
            let handler = (*opline).handler;
            let func = jit_const_func(jit, handler as usize, 0);
            _ir_tailcall(jctx(jit), IR_VOID as ir_type, func);
        } else {
            let handler = zend_get_opcode_handler_func(opline);
            let func = jit_const_func(jit, handler as usize, 0);
            _ir_call(jctx(jit), IR_VOID as ir_type, func);
            let ip = jit_ip(jit);
            let ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
            _ir_tailcall(jctx(jit), IR_VOID as ir_type, ref_);
        }
    } else {
        let handler = (*opline).handler;
        if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
            let func = jit_const_opcode_handler_func(
                jit,
                core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
            );
            zend_jit_tailcall_handler(jit, func);
        } else if (*(*jit).ssa).cfg.flags & ZEND_FUNC_RECURSIVE_DIRECTLY != 0
            && ((*opline).opcode == ZEND_CATCH
                || (*opline).opcode == ZEND_FAST_CALL
                || (*opline).opcode == ZEND_FAST_RET
                || (*opline).opcode == ZEND_MATCH_ERROR
                || (*opline).opcode == ZEND_THROW
                || (*opline).opcode == ZEND_VERIFY_NEVER_TYPE)
        {
            let func = jit_const_opcode_handler_func(
                jit,
                core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
            );
            let fp = jit_fp(jit);
            let ip = jit_ip(jit);
            let ip_ref = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, fp, ip);
            zend_jit_vm_enter(jit, ip_ref);
        } else {
            let func = jit_const_opcode_handler_func(
                jit,
                core::mem::transmute::<*const c_void, zend_vm_opcode_handler_t>(handler),
            );
            let fp = jit_fp(jit);
            let ip = jit_ip(jit);
            crate::ext_opcache_jit_ir::_ir_tailcall_2(
                jctx(jit),
                IR_ADDR as ir_type,
                func,
                fp,
                ip,
            );
        }
    }
    if (*jit).b >= 0 {
        let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);
        if (*bb).successors_count > 0
            && ((*opline).opcode == ZEND_DO_FCALL
                || (*opline).opcode == ZEND_DO_UCALL
                || (*opline).opcode == ZEND_DO_FCALL_BY_NAME
                || (*opline).opcode == ZEND_INCLUDE_OR_EVAL
                || (*opline).opcode == ZEND_GENERATOR_CREATE
                || (*opline).opcode == ZEND_YIELD
                || (*opline).opcode == ZEND_YIELD_FROM
                || (*opline).opcode == ZEND_FAST_CALL)
        {
            /* Add a fake control edge from UNREACHABLE to the following ENTRY */
            let succ: c_int;
            if (*bb).successors_count == 1 {
                succ = *(*bb).successors.add(0);
                debug_assert!(
                    (*(*(*jit).ssa).cfg.blocks.add(succ as usize)).flags & ZEND_BB_ENTRY != 0
                );
            } else {
                /* Use only the following successor of FAST_CALL */
                debug_assert!((*opline).opcode == ZEND_FAST_CALL);
                succ = (*jit).b + 1;
                /* we need an entry */
                (*(*(*jit).ssa).cfg.blocks.add(succ as usize)).flags |= ZEND_BB_ENTRY;
            }
            let mut ref_ = (*jit).ctx.insns_count - 1;
            debug_assert!(
                (*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_UNREACHABLE
                    || (*(*jit).ctx.ir_base.add(ref_ as usize)).op == IR_RETURN
            );
            ref_ = zend_jit_continue_entry(
                jit,
                ref_,
                (*(*(*jit).ssa).cfg.blocks.add(succ as usize)).start as u32,
            );
            _zend_jit_add_predecessor_ref(jit, succ, (*jit).b, ref_);
        }
        (*jit).b = -1;
        zend_jit_reset_last_valid_opline(jit);
    }
    1
}

pub unsafe fn zend_jit_call(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    _next_block: u32,
) -> c_int {
    zend_jit_tail_handler(jit, opline)
}

// STACK_MEM_TYPE(JIT_G(current_frame)->stack, slot)
// read/write (zend_jit_internal.h macro over the
// current trace frame; caller checks non-null).
unsafe fn jit_current_stack_mem_type(slot: u32) -> u8 {
    stack_mem_type(
        &raw mut (*jit_globals.current_frame).stack as *mut zend_jit_trace_stack,
        slot,
    )
}
unsafe fn jit_set_current_stack_mem_type(slot: u32, type_: u8) {
    (*(&raw mut (*jit_globals.current_frame).stack as *mut zend_jit_trace_stack)
        .add(slot as usize))
    .mem_type = type_;
}

pub unsafe fn zend_jit_spill_store(
    jit: *mut zend_jit_ctx,
    src: zend_jit_addr,
    dst: zend_jit_addr,
    info: u32,
    set_type: bool,
) -> c_int {
    debug_assert!(z_mode(src) == IS_REG);
    debug_assert!(z_mode(dst) == IS_MEM_ZVAL);

    if info & MAY_BE_ANY == MAY_BE_LONG {
        let val = zend_jit_use_reg(jit, src);
        jit_set_z_lval(jit, dst, val);
        if set_type
            && (z_reg(dst) != ZREG_FP
                || jit_globals.current_frame.is_null()
                || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_LONG)
        {
            jit_set_z_type_info(jit, dst, IS_LONG as u32);
        }
    } else if info & MAY_BE_ANY == MAY_BE_DOUBLE {
        let val = zend_jit_use_reg(jit, src);
        jit_set_z_dval(jit, dst, val);
        if set_type
            && (z_reg(dst) != ZREG_FP
                || jit_globals.current_frame.is_null()
                || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_DOUBLE)
        {
            jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
        }
    } else {
        unreachable!()
    }
    1
}

pub unsafe fn zend_jit_spill_store_inv(
    jit: *mut zend_jit_ctx,
    src: zend_jit_addr,
    dst: zend_jit_addr,
    info: u32,
) -> c_int {
    debug_assert!(z_mode(src) == IS_REG);
    debug_assert!(z_mode(dst) == IS_MEM_ZVAL);

    if z_load(jit, src) != 0 || z_store(jit, src) != 0 {
        /* it's not necessary to store register if it was previously loaded or already stored */
        return 1;
    }

    if info & MAY_BE_ANY == MAY_BE_LONG {
        let val = zend_jit_use_reg(jit, src);
        jit_set_z_lval(jit, dst, val);
        if z_reg(dst) != ZREG_FP || jit_globals.current_frame.is_null() {
            jit_set_z_type_info(jit, dst, IS_LONG as u32);
        } else if jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_LONG {
            /* invalidate memory type */
            jit_set_current_stack_mem_type(ex_var_to_num(z_offset(dst)), IS_UNKNOWN);
            jit_set_z_type_info(jit, dst, IS_LONG as u32);
        }
    } else if info & MAY_BE_ANY == MAY_BE_DOUBLE {
        let val = zend_jit_use_reg(jit, src);
        jit_set_z_dval(jit, dst, val);
        if z_reg(dst) != ZREG_FP || jit_globals.current_frame.is_null() {
            jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
        } else if jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_DOUBLE {
            /* invalidate memory type */
            jit_set_current_stack_mem_type(ex_var_to_num(z_offset(dst)), IS_UNKNOWN);
            jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
        }
    } else {
        unreachable!()
    }
    1
}

pub unsafe fn zend_jit_load_reg(
    jit: *mut zend_jit_ctx,
    src: zend_jit_addr,
    dst: zend_jit_addr,
    info: u32,
) -> c_int {
    debug_assert!(z_mode(src) == IS_MEM_ZVAL);
    debug_assert!(z_mode(dst) == IS_REG);

    if info & MAY_BE_ANY == MAY_BE_LONG {
        let val = jit_z_lval(jit, src);
        zend_jit_def_reg(jit, dst, val);
    } else if info & MAY_BE_ANY == MAY_BE_DOUBLE {
        let val = jit_z_dval(jit, src);
        zend_jit_def_reg(jit, dst, val);
    } else {
        unreachable!()
    }
    1
}

pub unsafe fn zend_jit_store_var(
    jit: *mut zend_jit_ctx,
    info: u32,
    var: c_int,
    ssa_var: c_int,
    set_type: bool,
) -> c_int {
    let src = zend_addr_reg(ssa_var);
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);
    zend_jit_spill_store(jit, src, dst, info, set_type)
}

pub unsafe fn zend_jit_store_ref(
    jit: *mut zend_jit_ctx,
    info: u32,
    var: c_int,
    src: ir_ref,
    set_type: bool,
) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);

    if info & MAY_BE_ANY == MAY_BE_LONG {
        jit_set_z_lval(jit, dst, src);
        if set_type
            && (z_reg(dst) != ZREG_FP
                || jit_globals.current_frame.is_null()
                || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_LONG)
        {
            jit_set_z_type_info(jit, dst, IS_LONG as u32);
        }
    } else if info & MAY_BE_ANY == MAY_BE_DOUBLE {
        jit_set_z_dval(jit, dst, src);
        if set_type
            && (z_reg(dst) != ZREG_FP
                || jit_globals.current_frame.is_null()
                || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_DOUBLE)
        {
            jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
        }
    } else {
        unreachable!()
    }
    1
}

pub unsafe fn zend_jit_deopt_rload(
    jit: *mut zend_jit_ctx,
    type_: ir_type,
    reg: i32,
) -> ir_ref {
    let mut ref_ = ctx_control(jctx(jit));
    loop {
        let insn = (*jit).ctx.ir_base.add(ref_ as usize);
        if (*insn).op == IR_RLOAD && (*insn).op2 == reg {
            debug_assert!((*insn).type_ as ir_type == type_);
            return ref_;
        } else if (*insn).op == IR_START {
            break;
        }
        ref_ = (*insn).op1;
    }
    _ir_rload(jctx(jit), type_, reg)
}

/* Same as zend_jit_deopt_rload(), but 'reg' may be spilled on C stack */
pub unsafe fn zend_jit_deopt_rload_spilled(
    jit: *mut zend_jit_ctx,
    type_: ir_type,
    reg: i8,
    offset: i32,
) -> ir_ref {
    debug_assert!(reg >= 0);

    if ir_reg_spilled(reg) {
        let base = zend_jit_deopt_rload(jit, type_, ir_reg_num(reg) as i32);
        let addr = jit_add_offset(jit, base, offset as usize);
        _ir_load(jctx(jit), type_, addr)
    } else {
        zend_jit_deopt_rload(jit, type_, reg as i32)
    }
}

pub unsafe fn zend_jit_store_const_long(
    jit: *mut zend_jit_ctx,
    var: c_int,
    val: zend_long,
) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);
    let src = ir_const_i64(jctx(jit), val);

    if !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
        zend_jit_def_reg(jit, zend_addr_reg(var), src);
    }
    jit_set_z_lval(jit, dst, src);
    jit_set_z_type_info(jit, dst, IS_LONG as u32);
    1
}

pub unsafe fn zend_jit_store_const_double(
    jit: *mut zend_jit_ctx,
    var: c_int,
    val: f64,
) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);
    let src = ir_const_double(jctx(jit), val);

    if !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
        zend_jit_def_reg(jit, zend_addr_reg(var), src);
    }
    jit_set_z_dval(jit, dst, src);
    jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
    1
}

pub unsafe fn zend_jit_store_type(jit: *mut zend_jit_ctx, var: c_int, type_: u8) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);
    debug_assert!(type_ <= IS_DOUBLE);
    jit_set_z_type_info(jit, dst, type_ as u32);
    1
}

pub unsafe fn zend_jit_store_reg(
    jit: *mut zend_jit_ctx,
    info: u32,
    var: c_int,
    reg: i8,
    in_mem: bool,
    set_type: bool,
) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);

    if info & MAY_BE_ANY == MAY_BE_LONG {
        let src = zend_jit_deopt_rload(jit, IR_LONG as ir_type, reg as i32);
        if !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
            zend_jit_def_reg(jit, zend_addr_reg(var), src);
        } else if !in_mem {
            jit_set_z_lval(jit, dst, src);
            if set_type
                && (z_reg(dst) != ZREG_FP
                    || jit_globals.current_frame.is_null()
                    || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_LONG)
            {
                jit_set_z_type_info(jit, dst, IS_LONG as u32);
            }
        }
    } else if info & MAY_BE_ANY == MAY_BE_DOUBLE {
        let src = zend_jit_deopt_rload(jit, IR_DOUBLE as ir_type, reg as i32);
        if !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
            zend_jit_def_reg(jit, zend_addr_reg(var), src);
        } else if !in_mem {
            jit_set_z_dval(jit, dst, src);
            if set_type
                && (z_reg(dst) != ZREG_FP
                    || jit_globals.current_frame.is_null()
                    || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_DOUBLE)
            {
                jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
            }
        }
    } else {
        unreachable!()
    }
    1
}

pub unsafe fn zend_jit_store_spill_slot(
    jit: *mut zend_jit_ctx,
    info: u32,
    var: c_int,
    reg: i8,
    offset: i32,
    set_type: bool,
) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);

    if info & MAY_BE_ANY == MAY_BE_LONG {
        let base = _ir_rload(jctx(jit), IR_ADDR as ir_type, reg as ir_ref);
        let addr = jit_add_offset(jit, base, offset as usize);
        let src = _ir_load(jctx(jit), IR_LONG as ir_type, addr);
        if !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
            zend_jit_def_reg(jit, zend_addr_reg(var), src);
        } else {
            jit_set_z_lval(jit, dst, src);
            if set_type
                && (z_reg(dst) != ZREG_FP
                    || jit_globals.current_frame.is_null()
                    || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_LONG)
            {
                jit_set_z_type_info(jit, dst, IS_LONG as u32);
            }
        }
    } else if info & MAY_BE_ANY == MAY_BE_DOUBLE {
        let base = _ir_rload(jctx(jit), IR_ADDR as ir_type, reg as ir_ref);
        let addr = jit_add_offset(jit, base, offset as usize);
        let src = _ir_load(jctx(jit), IR_DOUBLE as ir_type, addr);
        if !(*jit).ra.is_null() && (*(*jit).ra.add(var as usize)).ref_ == IR_NULL {
            zend_jit_def_reg(jit, zend_addr_reg(var), src);
        } else {
            jit_set_z_dval(jit, dst, src);
            if set_type
                && (z_reg(dst) != ZREG_FP
                    || jit_globals.current_frame.is_null()
                    || jit_current_stack_mem_type(ex_var_to_num(z_offset(dst))) != IS_DOUBLE)
            {
                jit_set_z_type_info(jit, dst, IS_DOUBLE as u32);
            }
        }
    } else {
        unreachable!()
    }
    1
}

pub unsafe fn zend_jit_store_var_type(jit: *mut zend_jit_ctx, var: c_int, type_: u32) -> c_int {
    let dst = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);
    jit_set_z_type_info(jit, dst, type_);
    1
}

pub unsafe fn zend_jit_zval_try_addref(jit: *mut zend_jit_ctx, var_addr: zend_jit_addr) -> c_int {
    let if_refcounted = jit_if_refcounted(jit, var_addr);
    _ir_if_false(jctx(jit), if_refcounted);
    let end1 = _ir_end(jctx(jit));
    _ir_if_true(jctx(jit), if_refcounted);
    let ptr = jit_z_ptr(jit, var_addr);
    jit_gc_addref(jit, ptr);
    merge_with(jit, end1);
    1
}

pub unsafe fn zend_jit_store_var_if_necessary(
    jit: *mut zend_jit_ctx,
    var: c_int,
    src: zend_jit_addr,
    info: u32,
) -> c_int {
    if z_mode(src) == IS_REG && z_store(jit, src) != 0 {
        let dst = zend_addr_mem_zval(ZREG_FP as i32, var as usize);
        return zend_jit_spill_store(jit, src, dst, info, true);
    }
    1
}

pub unsafe fn zend_jit_store_var_if_necessary_ex(
    jit: *mut zend_jit_ctx,
    var: c_int,
    src: zend_jit_addr,
    info: u32,
    old: zend_jit_addr,
    old_info: u32,
) -> c_int {
    if z_mode(src) == IS_REG && z_store(jit, src) != 0 {
        let dst = zend_addr_mem_zval(ZREG_FP as i32, var as usize);
        let mut set_type = true;

        if info & (MAY_BE_ANY | MAY_BE_REF | MAY_BE_UNDEF)
            == old_info & (MAY_BE_ANY | MAY_BE_REF | MAY_BE_UNDEF)
        {
            if z_mode(old) != IS_REG || z_load(jit, old) != 0 || z_store(jit, old) != 0 {
                if !jit_globals.current_frame.is_null() {
                    let mem_type = jit_current_stack_mem_type(ex_var_to_num(var as u32));
                    if mem_type != IS_UNKNOWN
                        && info & (MAY_BE_ANY | MAY_BE_REF | MAY_BE_UNDEF)
                            == (1u32 << mem_type)
                    {
                        set_type = false;
                    }
                } else {
                    set_type = false;
                }
            }
        }
        return zend_jit_spill_store(jit, src, dst, info, set_type);
    }
    1
}

pub unsafe fn zend_jit_load_var(
    jit: *mut zend_jit_ctx,
    info: u32,
    var: c_int,
    ssa_var: c_int,
) -> c_int {
    let src = zend_addr_mem_zval(ZREG_FP as i32, ex_num_to_var(var) as usize);
    let dst = zend_addr_reg(ssa_var);
    zend_jit_load_reg(jit, src, dst, info)
}

pub unsafe fn zend_jit_invalidate_var_if_necessary(
    jit: *mut zend_jit_ctx,
    op_type: u8,
    addr: zend_jit_addr,
    op: znode_op,
) -> c_int {
    if op_type & (IS_TMP_VAR | IS_VAR) != 0
        && z_mode(addr) == IS_REG
        && z_load(jit, addr) == 0
        && z_store(jit, addr) == 0
    {
        /* Invalidate operand type to prevent incorrect destuction by exception_handler_free_op1_op2() */
        let dst = zend_addr_mem_zval(ZREG_FP as i32, op.var as usize);
        jit_set_z_type_info(jit, dst, IS_UNDEF as u32);
    }
    1
}

pub unsafe fn zend_jit_update_regs(
    jit: *mut zend_jit_ctx,
    var: u32,
    src: zend_jit_addr,
    mut dst: zend_jit_addr,
    info: u32,
) -> c_int {
    if !zend_jit_same_addr(src, dst) {
        if z_mode(src) == IS_REG {
            if z_mode(dst) == IS_REG {
                let val = zend_jit_use_reg(jit, src);
                zend_jit_def_reg(jit, dst, val);
                if z_load(jit, src) == 0 && z_store(jit, src) == 0 && z_store(jit, dst) != 0 {
                    let var_addr = zend_addr_mem_zval(ZREG_FP as i32, var as usize);
                    if zend_jit_spill_store(
                        jit,
                        dst,
                        var_addr,
                        info,
                        jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
                            || jit_globals.current_frame.is_null()
                            || jit_current_stack_mem_type(ex_var_to_num(var)) == IS_UNKNOWN
                            || (1u32
                                << jit_current_stack_mem_type(ex_var_to_num(var)))
                                != (info & MAY_BE_ANY),
                    ) == 0
                    {
                        return 0;
                    }
                }
            } else if z_mode(dst) == IS_MEM_ZVAL {
                if z_load(jit, src) == 0 && z_store(jit, src) == 0 {
                    if zend_jit_spill_store(
                        jit,
                        src,
                        dst,
                        info,
                        jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
                            || jit_globals.current_frame.is_null()
                            || jit_current_stack_mem_type(ex_var_to_num(var)) == IS_UNKNOWN
                            || (1u32
                                << jit_current_stack_mem_type(ex_var_to_num(var)))
                                != (info & MAY_BE_ANY),
                    ) == 0
                    {
                        return 0;
                    }
                }
            } else {
                unreachable!()
            }
        } else if z_mode(src) == IS_MEM_ZVAL {
            if z_mode(dst) == IS_REG {
                if zend_jit_load_reg(jit, src, dst, info) == 0 {
                    return 0;
                }
            } else {
                unreachable!()
            }
        } else {
            unreachable!()
        }
    } else if z_mode(dst) == IS_REG && z_store(jit, dst) != 0 {
        dst = zend_addr_mem_zval(ZREG_FP as i32, var as usize);
        if zend_jit_spill_store(
            jit,
            src,
            dst,
            info,
            jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
                || jit_globals.current_frame.is_null()
                || jit_current_stack_mem_type(ex_var_to_num(var)) == IS_UNKNOWN
                || (1u32 << jit_current_stack_mem_type(ex_var_to_num(var)))
                    != (info & MAY_BE_ANY),
        ) == 0
        {
            return 0;
        }
    }
    1
}

// ---- zend_jit_ir.c:4672-5097 (chunk 5 part A:
// ---- jit_observer_fcall_is_unobserved_start/end,
// ---- jit_observer_fcall_begin/end, zend_jit_inc_dec)
//
// Faithful hand translation, x86_64 / non-ZTS /
// SIZEOF_ZEND_LONG == 8 as built: the #ifndef ZTS
// internal-function run_time_cache branch IS compiled
// (zend_jit_ir.c:4695-4699); no ZTS/TLS branch exists
// in this range. The SIZEOF_ZEND_LONG == 4 halves of
// the overflow double-constant stores
// (zend_jit_ir.c:4908-4913, 4924-4929, 4944-4949,
// 4960-4965) are not compiled, exactly as in C.
// ZEND_ASSERT maps to debug_assert!, ZEND_UNREACHABLE
// to unreachable!() (existing chunk convention).
//
// New in this part (all offsets measured 2026-12-24
// against the C headers via offsetof/sizeof probes):
//   constants: ZEND_ACC_CALL_VIA_TRAMPOLINE (1<<18),
//     ZEND_ACC_CLOSURE (1<<22), ZEND_ACC_GENERATOR
//     (1<<24), ZEND_INTERNAL_FUNCTION (1),
//     ZEND_USER_FUNCTION (2), ZEND_PRE_INC (34),
//     ZEND_PRE_DEC (35), ZEND_POST_INC (36),
//     ZEND_POST_DEC (37), IS_UNUSED (0, operand type;
//     distinct from IS_UNDEF), ZEND_LONG_MAX/MIN,
//     ZEND_OBSERVER_NONE_OBSERVED (3, (void*)3),
//     FUNC_TYPE_OFFSET (0), FUNC_FN_FLAGS_OFFSET (4),
//     OP_ARRAY_RUN_TIME_CACHE_OFFSET (56,
//     offsetof(zend_op_array, run_time_cache__ptr);
//     same offset in zend_function.common),
//     CG_MAP_PTR_BASE_OFFSET (512,
//     offsetof(zend_compiler_globals, map_ptr_base),
//     sizeof(zend_compiler_globals) == 616),
//     EG_CURRENT_OBSERVED_FRAME_OFFSET (536),
//     ZEND_REFERENCE_VAL_OFFSET (8).
//   struct jit_observer_fcall_is_unobserved_data
//     (zend_jit_ir.c:4672-4675, just above the range).
//   jit_cg(): jit_CG(field) non-ZTS equivalent,
//     mirroring jit_eg() (ir_CONST_ADDR(&CG(field)) =
//     jit_const_addr(compiler_globals + offset)).
//   func_type()/func_fn_flags()/
//     func_run_time_cache_ptr(): raw field reads on
//     the zend_function view (which has no common
//     member) at the measured offsets above.
//     ZEND_MAP_PTR_IS_OFFSET(ptr) is (ptr & 1) != 0
//     and ZEND_MAP_PTR(ptr) is the run_time_cache__ptr
//     value itself (zend_map_ptr.h, PTR_OR_OFFSET).
//     ZEND_USER_CODE(type) is type !=
//     ZEND_INTERNAL_FUNCTION; ZEND_OBSERVER_HANDLE(f)
//     picks the op_array/internal extension int by it.
//     RETURN_VALUE_USED(opline) is result_type !=
//     IS_UNUSED. Z_MODE/Z_LOAD/Z_STORE are the
//     existing z_mode/z_load/z_store.
//   extern (real Zend symbols, address taken as IR
//     constants or read at JIT-compile time):
//     compiler_globals [u8; 616],
//     zend_observer_fcall_op_array_extension: c_int,
//     zend_observer_fcall_internal_function_extension:
//       c_int,
//     zend_observer_fcall_begin_prechecked,
//     zend_observer_fcall_end_prechecked,
//     increment_function, decrement_function.
//   deferred loud abort stubs (bodies land with
//     zend_jit_helpers.c / zend_jit_trace.c; only
//     their addresses are taken, except
//     zend_jit_trace_get_exit_point which is called
//     at JIT-compile time, so inc_dec cannot run
//     until the trace chunk lands):
//     zend_jit_pre_inc, zend_jit_pre_dec
//     (no plain post_inc/post_dec helpers upstream),
//     zend_jit_pre_inc_typed_ref,
//     zend_jit_pre_dec_typed_ref,
//     zend_jit_post_inc_typed_ref,
//     zend_jit_post_dec_typed_ref (jit_deferred_abort!),
//     zend_jit_trace_get_exit_point (signature stub).
//   IR_ADD_OV / IR_SUB_OV / IR_OVERFLOW are not in
//     the module's use list yet; referenced fully
//     qualified as crate::ext_opcache_jit_ir::IR_*
//     (integrator may instead add them to the use).
//
// Depends on existing helpers: jctx, binop, cmpop,
// merge_with, merge_with_empty_false,
// merge_with_empty_true, jit_const_addr,
// jit_const_func, jit_add_offset, jit_call, jit_eg,
// jit_if_z_type, jit_if_not_z_type, jit_if_z_type_ref,
// jit_if_typed_ref, jit_z_lval, jit_set_z_lval,
// jit_z_dval, jit_set_z_dval, jit_z_ptr_ref,
// jit_zval_addr, jit_zval_copy, jit_set_z_type_info,
// jit_set_ex_opline (= jit_SET_EX_OPLINE),
// zend_jit_check_exception,
// zend_jit_store_var_if_necessary{,_ex},
// zend_jit_trace_get_exit_addr, zend_jit_undefined_op_
// helper (existing deferred stub), stack_info,
// set_stack_info, set_stack_type, set_stack_ref,
// ex_var_to_num, zend_addr_ref_zval, z_mode, z_load,
// z_store; and from ext_opcache_jit_ir: _ir_if,
// _ir_if_true, _ir_if_false, _ir_if_false_cold,
// _ir_if_true_cold, _ir_end, _ir_end_list,
// _ir_merge_list, _ir_phi_2, _ir_call_1, _ir_call_2,
// _ir_load, _ir_guard, _ir_guard_not, ir_const_u8,
// ir_const_u32, ir_const_i64 (= ir_CONST_LONG),
// ir_const_double, ir_fold1 (ir_OVERFLOW), ir_opt,
// IR_ADDR/IR_BOOL/IR_DOUBLE/IR_I64 (= IR_LONG)/
// IR_U8/IR_U32/IR_VOID/IR_ADD/IR_AND/IR_EQ/IR_SUB/
// IR_NULL/IR_UNUSED, IR_FASTCALL_FUNC, IR_LONG.
//
// Builder-macro mapping: ir_LOAD_A/U8/U32 is _ir_load
// with IR_ADDR/IR_U8/IR_U32; ir_ADD_OFFSET is
// jit_add_offset; ir_ADD_A / ir_AND_A / ir_AND_U8 /
// ir_AND_U32 are binop(IR_ADD/IR_AND, IR_ADDR/IR_U8/
// IR_U32); ir_EQ is cmpop(IR_EQ); ir_BINARY_OP_L/D
// are binop(op, IR_LONG/IR_DOUBLE); ir_CONST_ADDR is
// jit_const_addr; ir_CONST_FC_FUNC is jit_const_func
// with IR_FASTCALL_FUNC; ir_CALL_1/2, ir_IF,
// ir_IF_TRUE/FALSE{,_cold}, ir_END, ir_END_list
// (assigns back), ir_MERGE_list, ir_MERGE_WITH,
// ir_MERGE_WITH_EMPTY_{TRUE,FALSE}, ir_PHI_2,
// ir_GUARD{,_NOT} are the existing _ir_*/merge_*
// equivalents; jit_CALL(rx, field) is
// jit_call(jit, rx, EX_<FIELD>_OFFSET) with the
// existing EX_FUNC_OFFSET (24) /
// EX_RUN_TIME_CACHE_OFFSET (64); jit_EG(field) is
// jit_eg(jit, EG_<FIELD>_OFFSET).
//
// Doubts / probe-check points:
// - Nested builder-call argument evaluation order
//   follows the existing chunks' measured convention
//   (C arguments evaluate right-to-left under gcc):
//   the right operand's const/load chain is emitted
//   before the left operand is combined (e.g.
//   ir_CONST_U32 before the ir_LOAD_U32 chain in
//   ir_AND_U32, ir_CONST_ADDR before ir_OVERFLOW in
//   ir_GUARD_NOT, ir_CONST_U32(op1.var) before
//   ir_CONST_FC_FUNC in the undefined-op call). The
//   probe's byte comparison is the arbiter per site.
// - zend_jit_trace_get_exit_point returns uint32_t
//   upstream (zend_jit.c:110) although the C locals
//   here are int32_t; kept as u32 to match the
//   existing zend_jit_trace_get_exit_addr(u32).
// - ZEND_OBSERVER_HANDLE(func) * sizeof(void*) with
//   a -1 extension value wraps as size_t in C; the
//   (ext as usize).wrapping_mul(8) below keeps that.
// - data = { .ir_end_inputs = IR_UNUSED } zero-
//   initializes if_unobserved in C; both fields start
//   at IR_UNUSED here.

pub const ZEND_ACC_CALL_VIA_TRAMPOLINE: u32 = 1 << 18;
pub const ZEND_ACC_CLOSURE: u32 = 1 << 22;
pub const ZEND_ACC_GENERATOR: u32 = 1 << 24;
pub const ZEND_INTERNAL_FUNCTION: u8 = 1;
pub const ZEND_USER_FUNCTION: u8 = 2;
pub const ZEND_PRE_INC: u8 = 34;
pub const ZEND_PRE_DEC: u8 = 35;
pub const ZEND_POST_INC: u8 = 36;
pub const ZEND_POST_DEC: u8 = 37;
pub const IS_UNUSED: u8 = 0;
pub const ZEND_LONG_MAX: zend_long = zend_long::MAX;
pub const ZEND_LONG_MIN: zend_long = zend_long::MIN;
// ZEND_OBSERVER_NONE_OBSERVED ((void *) 3)
pub const ZEND_OBSERVER_NONE_OBSERVED: usize = 3;
// zend_function / zend_op_array field offsets (measured).
pub const FUNC_TYPE_OFFSET: usize = 0;
pub const FUNC_FN_FLAGS_OFFSET: usize = 4;
pub const OP_ARRAY_RUN_TIME_CACHE_OFFSET: usize = 56;
// compiler_globals / executor_globals field offsets
// (measured offsetof).
pub const CG_MAP_PTR_BASE_OFFSET: usize = 512;
pub const EG_CURRENT_OBSERVED_FRAME_OFFSET: usize = 536;
// offsetof(zend_reference, val) == 8 (measured).
pub const ZEND_REFERENCE_VAL_OFFSET: usize = 8;

extern "C" {
    /// compiler_globals (zend_compile.c);
    /// CG(map_ptr_base) is at measured offset 512,
    /// sizeof(zend_compiler_globals) == 616.
    static mut compiler_globals: [u8; 616];
    static mut zend_observer_fcall_op_array_extension: c_int;
    static mut zend_observer_fcall_internal_function_extension: c_int;
    fn zend_observer_fcall_begin_prechecked();
    fn zend_observer_fcall_end_prechecked();
    fn increment_function();
    fn decrement_function();
}

// zend_jit_helpers.c bodies land with the helpers
// chunk; loud abort stubs until then (round-582
// pattern), never silent no-ops. The builders below
// only take their addresses as IR constants.
jit_deferred_abort!(zend_jit_pre_inc);
jit_deferred_abort!(zend_jit_pre_dec);
jit_deferred_abort!(zend_jit_pre_inc_typed_ref);
jit_deferred_abort!(zend_jit_pre_dec_typed_ref);
jit_deferred_abort!(zend_jit_post_inc_typed_ref);
jit_deferred_abort!(zend_jit_post_dec_typed_ref);

/// zend_jit_trace_get_exit_point (zend_jit_trace.c)
/// lands with the trace chunk; loud abort stub until
/// then (round-582 pattern), never a silent no-op.
/// Unlike the helpers above it is called at
/// JIT-compile time, so zend_jit_inc_dec cannot run
/// until that chunk lands.
pub unsafe fn zend_jit_trace_get_exit_point(
    _to_opline: *const zend_op,
    _flags: u32,
) -> u32 {
    extern "C" {
        fn abort() -> !;
    }
    abort()
}

/// jit_CG(field) (non-ZTS): ir_CONST_ADDR(&CG(field)).
pub unsafe fn jit_cg(jit: *mut zend_jit_ctx, offset: usize) -> ir_ref {
    jit_const_addr(jit, (&raw const compiler_globals as usize) + offset)
}

// func->type / func->common.fn_flags /
// ZEND_MAP_PTR(func->common.run_time_cache) raw reads
// at the measured offsets (the zend_function view has
// no common member).
unsafe fn func_type(func: *const zend_function) -> u8 {
    *((func as *const u8).add(FUNC_TYPE_OFFSET))
}
unsafe fn func_fn_flags(func: *const zend_function) -> u32 {
    *((func as *const u8).add(FUNC_FN_FLAGS_OFFSET) as *const u32)
}
unsafe fn func_run_time_cache_ptr(func: *const zend_function) -> usize {
    *((func as *const u8).add(OP_ARRAY_RUN_TIME_CACHE_OFFSET) as *const usize)
}

/// `jit_observer_fcall_is_unobserved_data`
/// (zend_jit_ir.c:4672-4675).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct jit_observer_fcall_is_unobserved_data {
    pub if_unobserved: ir_ref,
    pub ir_end_inputs: ir_ref,
}

pub unsafe fn jit_observer_fcall_is_unobserved_start(
    jit: *mut zend_jit_ctx,
    func: *const zend_function,
    observer_handler: *mut ir_ref,
    rx: ir_ref,
    func_ref: ir_ref,
) -> jit_observer_fcall_is_unobserved_data {
    let run_time_cache: ir_ref;
    // { .ir_end_inputs = IR_UNUSED }: the remaining
    // field is zero-initialized in C.
    let mut data = jit_observer_fcall_is_unobserved_data {
        if_unobserved: IR_UNUSED,
        ir_end_inputs: IR_UNUSED,
    };
    if !func.is_null() {
        debug_assert!(
            func_fn_flags(func)
                & (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_GENERATOR)
                == 0
        );
    } else {
        // JIT: if (function->common.fn_flags & (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_GENERATOR)) {
        debug_assert!(rx != IR_UNUSED);
        // ir_AND_U32 arguments evaluate right-to-left:
        // ir_CONST_U32 before the ir_LOAD_U32 chain.
        let c = ir_const_u32(
            jctx(jit),
            ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_GENERATOR,
        );
        let a = jit_add_offset(jit, func_ref, FUNC_FN_FLAGS_OFFSET);
        let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
        let and = binop(jit, IR_AND, IR_U32, flags, c);
        let if_trampoline_or_generator = _ir_if(jctx(jit), and);
        _ir_if_true(jctx(jit), if_trampoline_or_generator);
        data.ir_end_inputs = _ir_end_list(jctx(jit), data.ir_end_inputs);
        _ir_if_false(jctx(jit), if_trampoline_or_generator);
    }
    if !func.is_null()
        && func_fn_flags(func) & ZEND_ACC_CLOSURE == 0
        // ZEND_MAP_PTR_IS_OFFSET(func->common.run_time_cache)
        && func_run_time_cache_ptr(func) & 1 != 0
    {
        // JIT: ZEND_MAP_PTR_GET_IMM(func->common.runtime_cache)
        let cg = jit_cg(jit, CG_MAP_PTR_BASE_OFFSET);
        let base = _ir_load(jctx(jit), IR_ADDR as ir_type, cg);
        // (uintptr_t)ZEND_MAP_PTR(func->common.run_time_cache)
        let a = jit_add_offset(jit, base, func_run_time_cache_ptr(func));
        run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    // #ifndef ZTS (this build): internal functions only.
    } else if !func.is_null() && rx == IS_UNUSED as ir_ref {
        // ZEND_ASSERT(!ZEND_USER_CODE(func->type))
        debug_assert!(func_type(func) == ZEND_INTERNAL_FUNCTION);
        let c = jit_const_addr(jit, func as usize);
        let a = jit_add_offset(jit, c, OP_ARRAY_RUN_TIME_CACHE_OFFSET);
        run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    } else {
        // Closures may be duplicated and have a different runtime cache. Use the regular run_time_cache access pattern for these
        // ZEND_USER_CODE(func->type): not a closure and
        // definitely not an internal function.
        if !func.is_null() && func_type(func) != ZEND_INTERNAL_FUNCTION {
            let a = jit_call(jit, rx, EX_RUN_TIME_CACHE_OFFSET);
            run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        } else {
            // JIT: ZEND_MAP_PTR_GET(func->common.runtime_cache)
            let a = jit_call(jit, rx, EX_FUNC_OFFSET);
            let func_loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            let a = jit_add_offset(
                jit,
                func_loaded,
                OP_ARRAY_RUN_TIME_CACHE_OFFSET,
            );
            let mut run_time_cache_inner =
                _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            // ir_AND_A arguments evaluate right-to-left:
            // ir_CONST_ADDR(1) before the AND.
            let c = jit_const_addr(jit, 1);
            let and = binop(jit, IR_AND, IR_ADDR, run_time_cache_inner, c);
            let if_odd = _ir_if(jctx(jit), and);
            _ir_if_true(jctx(jit), if_odd);

            // ir_ADD_A(run_time_cache, ir_LOAD_A(jit_CG(map_ptr_base)))
            let cg = jit_cg(jit, CG_MAP_PTR_BASE_OFFSET);
            let base = _ir_load(jctx(jit), IR_ADDR as ir_type, cg);
            let sum = binop(jit, IR_ADD, IR_ADDR, run_time_cache_inner, base);
            let run_time_cache2 = _ir_load(jctx(jit), IR_ADDR as ir_type, sum);

            let if_odd_end = _ir_end(jctx(jit));
            _ir_if_false(jctx(jit), if_odd);

            // JIT: if (func->common.runtime_cache != NULL) {
            let eq = cmpop(jit, IR_EQ, run_time_cache_inner, IR_NULL);
            let if_rt_cache = _ir_if(jctx(jit), eq);
            _ir_if_true(jctx(jit), if_rt_cache);
            data.ir_end_inputs = _ir_end_list(jctx(jit), data.ir_end_inputs);
            _ir_if_false(jctx(jit), if_rt_cache);

            merge_with(jit, if_odd_end);
            run_time_cache_inner = _ir_phi_2(
                jctx(jit),
                IR_ADDR as ir_type,
                run_time_cache_inner,
                run_time_cache2,
            );
            run_time_cache = run_time_cache_inner;
        }
    }
    // JIT: observer_handler = runtime_cache + ZEND_OBSERVER_HANDLE(function)
    if !func.is_null() {
        // ZEND_OBSERVER_HANDLE(func) * sizeof(void *)
        let handle = if func_type(func) != ZEND_INTERNAL_FUNCTION {
            zend_observer_fcall_op_array_extension
        } else {
            zend_observer_fcall_internal_function_extension
        };
        *observer_handler = jit_add_offset(
            jit,
            run_time_cache,
            (handle as usize).wrapping_mul(::core::mem::size_of::<*mut c_void>()),
        );
    } else {
        // JIT: (func->type == ZEND_INTERNAL_FUNCTION ? zend_observer_fcall_internal_function_extension : zend_observer_fcall_op_array_extension) * sizeof(void *)
        let a = jit_add_offset(jit, func_ref, FUNC_TYPE_OFFSET);
        let tmp = _ir_load(jctx(jit), IR_U8 as ir_type, a);
        // ir_AND_U8 arguments evaluate right-to-left:
        // ir_CONST_U8 before the AND.
        let c = ir_const_u8(jctx(jit), ZEND_INTERNAL_FUNCTION);
        let and = binop(jit, IR_AND, IR_U8, tmp, c);
        let if_internal_func = _ir_if(jctx(jit), and);
        _ir_if_true(jctx(jit), if_internal_func);

        let observer_handler_internal = jit_add_offset(
            jit,
            run_time_cache,
            (zend_observer_fcall_internal_function_extension as usize)
                .wrapping_mul(::core::mem::size_of::<*mut c_void>()),
        );

        let if_internal_func_end = _ir_end(jctx(jit));
        _ir_if_false(jctx(jit), if_internal_func);

        let observer_handler_user = jit_add_offset(
            jit,
            run_time_cache,
            (zend_observer_fcall_op_array_extension as usize)
                .wrapping_mul(::core::mem::size_of::<*mut c_void>()),
        );

        merge_with(jit, if_internal_func_end);
        *observer_handler = _ir_phi_2(
            jctx(jit),
            IR_ADDR as ir_type,
            observer_handler_user,
            observer_handler_internal,
        );
    }

    // JIT: if (*observer_handler == ZEND_OBSERVER_NONE_OBSERVED) {
    // ir_EQ arguments evaluate right-to-left:
    // ir_CONST_ADDR before the ir_LOAD_A.
    let c = jit_const_addr(jit, ZEND_OBSERVER_NONE_OBSERVED);
    let handler = _ir_load(jctx(jit), IR_ADDR as ir_type, *observer_handler);
    let eq = cmpop(jit, IR_EQ, handler, c);
    data.if_unobserved = _ir_if(jctx(jit), eq);
    _ir_if_false(jctx(jit), data.if_unobserved);
    data
}

/* For frameless the true branch of if_unobserved is used and this function not called. */
pub unsafe fn jit_observer_fcall_is_unobserved_end(
    jit: *mut zend_jit_ctx,
    data: *mut jit_observer_fcall_is_unobserved_data,
) {
    (*data).ir_end_inputs = _ir_end_list(jctx(jit), (*data).ir_end_inputs);
    _ir_if_true(jctx(jit), (*data).if_unobserved);
    (*data).ir_end_inputs = _ir_end_list(jctx(jit), (*data).ir_end_inputs);
    _ir_merge_list(jctx(jit), (*data).ir_end_inputs);
}

pub unsafe fn jit_observer_fcall_begin(
    jit: *mut zend_jit_ctx,
    rx: ir_ref,
    observer_handler: ir_ref,
) {
    let func = jit_const_func(
        jit,
        zend_observer_fcall_begin_prechecked as usize,
        IR_FASTCALL_FUNC,
    );
    _ir_call_2(jctx(jit), IR_VOID as ir_type, func, rx, observer_handler);
}

pub unsafe fn jit_observer_fcall_end(
    jit: *mut zend_jit_ctx,
    rx: ir_ref,
    res_ref: ir_ref,
) {
    // JIT: if (execute_data == EG(current_observed_frame)) {
    let eg = jit_eg(jit, EG_CURRENT_OBSERVED_FRAME_OFFSET);
    let frame = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    let eq = cmpop(jit, IR_EQ, rx, frame);
    let has_end_observer = _ir_if(jctx(jit), eq);
    _ir_if_true(jctx(jit), has_end_observer);
    let func = jit_const_func(
        jit,
        zend_observer_fcall_end_prechecked as usize,
        IR_FASTCALL_FUNC,
    );
    _ir_call_2(jctx(jit), IR_VOID as ir_type, func, rx, res_ref);
    merge_with_empty_false(jit, has_end_observer);
}

pub unsafe fn zend_jit_inc_dec(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    op1_addr: zend_jit_addr,
    op1_def_info: u32,
    op1_def_addr: zend_jit_addr,
    res_use_info: u32,
    res_info: u32,
    res_addr: zend_jit_addr,
    may_overflow: c_int,
    may_throw: c_int,
) -> c_int {
    let mut if_long: ir_ref = IR_UNUSED;
    let mut op1_lval_ref: ir_ref = IR_UNUSED;
    let mut ref_: ir_ref;
    let mut op: u8;

    if op1_info & ((MAY_BE_UNDEF | MAY_BE_ANY) - MAY_BE_LONG) != 0 {
        if_long = jit_if_z_type(jit, op1_addr, IS_LONG);
        _ir_if_true(jctx(jit), if_long);
    }
    if (*opline).opcode == ZEND_POST_INC || (*opline).opcode == ZEND_POST_DEC {
        op1_lval_ref = jit_z_lval(jit, op1_addr);
        jit_set_z_lval(jit, res_addr, op1_lval_ref);
        if z_mode(res_addr) != IS_REG {
            jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
        }
    }
    if z_mode(op1_def_addr) == IS_MEM_ZVAL
        && z_mode(op1_addr) == IS_REG
        && z_load(jit, op1_addr) == 0
        && z_store(jit, op1_addr) == 0
    {
        jit_set_z_type_info(jit, op1_def_addr, IS_LONG as u32);
    }
    if (*opline).opcode == ZEND_PRE_INC || (*opline).opcode == ZEND_POST_INC {
        op = if may_overflow != 0 {
            crate::ext_opcache_jit_ir::IR_ADD_OV
        } else {
            IR_ADD
        };
    } else {
        op = if may_overflow != 0 {
            crate::ext_opcache_jit_ir::IR_SUB_OV
        } else {
            IR_SUB
        };
    }
    if op1_lval_ref == 0 {
        op1_lval_ref = jit_z_lval(jit, op1_addr);
    }
    // ir_BINARY_OP_L arguments evaluate right-to-left:
    // ir_CONST_LONG(1) before the binary op.
    let one = ir_const_i64(jctx(jit), 1);
    ref_ = binop(jit, op, IR_LONG, op1_lval_ref, one);
    if op1_def_info & MAY_BE_LONG != 0 {
        jit_set_z_lval(jit, op1_def_addr, ref_);
    }
    if may_overflow != 0
        && ((op1_def_info & (MAY_BE_ANY | MAY_BE_GUARD)
            == (MAY_BE_LONG | MAY_BE_GUARD))
            || ((*opline).result_type != IS_UNUSED
                && (res_info & (MAY_BE_ANY | MAY_BE_GUARD))
                    == (MAY_BE_LONG | MAY_BE_GUARD)))
    {
        let exit_point: u32;
        let exit_addr: *const c_void;
        let stack: *mut zend_jit_trace_stack;
        let old_op1_info: u32;
        let mut old_res_info: u32 = 0;

        // JIT_G(current_frame)->stack
        stack = &raw mut (*jit_globals.current_frame).stack
            as *mut zend_jit_trace_stack;
        old_op1_info = stack_info(stack, ex_var_to_num((*opline).op1.var));
        set_stack_type(
            stack,
            ex_var_to_num((*opline).op1.var),
            IS_DOUBLE,
            false,
        );
        if (*opline).opcode == ZEND_PRE_INC
            || (*opline).opcode == ZEND_POST_INC
        {
            let c = ir_const_double(jctx(jit), ZEND_LONG_MAX as f64 + 1.0);
            set_stack_ref(stack, ex_var_to_num((*opline).op1.var), c);
        } else {
            let c = ir_const_double(jctx(jit), ZEND_LONG_MIN as f64 - 1.0);
            set_stack_ref(stack, ex_var_to_num((*opline).op1.var), c);
        }
        if (*opline).result_type != IS_UNUSED {
            old_res_info =
                stack_info(stack, ex_var_to_num((*opline).result.var));
            if (*opline).opcode == ZEND_PRE_INC {
                set_stack_type(
                    stack,
                    ex_var_to_num((*opline).result.var),
                    IS_DOUBLE,
                    false,
                );
                let c = ir_const_double(jctx(jit), ZEND_LONG_MAX as f64 + 1.0);
                set_stack_ref(stack, ex_var_to_num((*opline).result.var), c);
            } else if (*opline).opcode == ZEND_PRE_DEC {
                set_stack_type(
                    stack,
                    ex_var_to_num((*opline).result.var),
                    IS_DOUBLE,
                    false,
                );
                let c = ir_const_double(jctx(jit), ZEND_LONG_MIN as f64 - 1.0);
                set_stack_ref(stack, ex_var_to_num((*opline).result.var), c);
            } else if (*opline).opcode == ZEND_POST_INC {
                set_stack_type(
                    stack,
                    ex_var_to_num((*opline).result.var),
                    IS_LONG,
                    false,
                );
                let c = ir_const_i64(jctx(jit), ZEND_LONG_MAX);
                set_stack_ref(stack, ex_var_to_num((*opline).result.var), c);
            } else if (*opline).opcode == ZEND_POST_DEC {
                set_stack_type(
                    stack,
                    ex_var_to_num((*opline).result.var),
                    IS_LONG,
                    false,
                );
                let c = ir_const_i64(jctx(jit), ZEND_LONG_MIN);
                set_stack_ref(stack, ex_var_to_num((*opline).result.var), c);
            }
        }

        exit_point = zend_jit_trace_get_exit_point(opline.add(1), 0);
        exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if exit_addr.is_null() {
            return 0;
        }
        // ir_GUARD_NOT arguments evaluate right-to-left:
        // ir_CONST_ADDR before ir_OVERFLOW.
        let addr = jit_const_addr(jit, exit_addr as usize);
        let overflow = ir_fold1(
            jctx(jit),
            ir_opt(
                crate::ext_opcache_jit_ir::IR_OVERFLOW as u32,
                IR_BOOL as u32,
            ),
            ref_,
        );
        _ir_guard_not(jctx(jit), overflow, addr);

        if ((*opline).opcode == ZEND_PRE_INC
            || (*opline).opcode == ZEND_PRE_DEC)
            && (*opline).result_type != IS_UNUSED
        {
            jit_set_z_lval(jit, res_addr, ref_);
            if z_mode(res_addr) != IS_REG {
                jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
            }
        }

        set_stack_info(stack, ex_var_to_num((*opline).op1.var), old_op1_info);
        if (*opline).result_type != IS_UNUSED {
            set_stack_info(
                stack,
                ex_var_to_num((*opline).result.var),
                old_res_info,
            );
        }
    } else if may_overflow != 0 {
        let if_overflow: ir_ref;
        let mut merge_inputs: ir_ref = IR_UNUSED;

        if (op1_def_info & (MAY_BE_ANY | MAY_BE_GUARD))
            == (MAY_BE_DOUBLE | MAY_BE_GUARD)
            || ((*opline).result_type != IS_UNUSED
                && (res_info & (MAY_BE_ANY | MAY_BE_GUARD))
                    == (MAY_BE_DOUBLE | MAY_BE_GUARD))
        {
            let exit_point: u32;
            let exit_addr: *const c_void;
            let stack: *mut zend_jit_trace_stack;
            let mut old_res_info: u32 = 0;
            let old_op1_info: u32;

            // JIT_G(current_frame)->stack
            stack = &raw mut (*jit_globals.current_frame).stack
                as *mut zend_jit_trace_stack;
            if (*opline).result_type != IS_UNUSED {
                old_res_info =
                    stack_info(stack, ex_var_to_num((*opline).result.var));
                set_stack_type(
                    stack,
                    ex_var_to_num((*opline).result.var),
                    IS_LONG,
                    false,
                );
                if (*opline).opcode == ZEND_PRE_INC
                    || (*opline).opcode == ZEND_PRE_DEC
                {
                    set_stack_ref(
                        stack,
                        ex_var_to_num((*opline).result.var),
                        ref_,
                    );
                } else {
                    set_stack_ref(
                        stack,
                        ex_var_to_num((*opline).result.var),
                        op1_lval_ref,
                    );
                }
            }
            old_op1_info = stack_info(stack, ex_var_to_num((*opline).op1.var));
            set_stack_type(
                stack,
                ex_var_to_num((*opline).op1.var),
                IS_LONG,
                false,
            );
            set_stack_ref(stack, ex_var_to_num((*opline).op1.var), ref_);

            exit_point = zend_jit_trace_get_exit_point(opline.add(1), 0);
            exit_addr = zend_jit_trace_get_exit_addr(exit_point);
            if exit_addr.is_null() {
                return 0;
            }
            // ir_GUARD arguments evaluate right-to-left:
            // ir_CONST_ADDR before ir_OVERFLOW.
            let addr = jit_const_addr(jit, exit_addr as usize);
            let overflow = ir_fold1(
                jctx(jit),
                ir_opt(
                    crate::ext_opcache_jit_ir::IR_OVERFLOW as u32,
                    IR_BOOL as u32,
                ),
                ref_,
            );
            _ir_guard(jctx(jit), overflow, addr);

            if (*opline).result_type != IS_UNUSED {
                set_stack_info(
                    stack,
                    ex_var_to_num((*opline).result.var),
                    old_res_info,
                );
            }
            set_stack_info(
                stack,
                ex_var_to_num((*opline).op1.var),
                old_op1_info,
            );
        } else {
            let overflow = ir_fold1(
                jctx(jit),
                ir_opt(
                    crate::ext_opcache_jit_ir::IR_OVERFLOW as u32,
                    IR_BOOL as u32,
                ),
                ref_,
            );
            if_overflow = _ir_if(jctx(jit), overflow);
            _ir_if_false(jctx(jit), if_overflow);
            if ((*opline).opcode == ZEND_PRE_INC
                || (*opline).opcode == ZEND_PRE_DEC)
                && (*opline).result_type != IS_UNUSED
            {
                jit_set_z_lval(jit, res_addr, ref_);
                if z_mode(res_addr) != IS_REG {
                    jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
                }
            }
            merge_inputs = _ir_end_list(jctx(jit), merge_inputs);

            /* overflow => cold path */
            _ir_if_true_cold(jctx(jit), if_overflow);
        }

        if (*opline).opcode == ZEND_PRE_INC
            || (*opline).opcode == ZEND_POST_INC
        {
            if z_mode(op1_def_addr) == IS_REG {
                let c = ir_const_double(jctx(jit), ZEND_LONG_MAX as f64 + 1.0);
                jit_set_z_dval(jit, op1_def_addr, c);
            } else {
                // SIZEOF_ZEND_LONG == 8 branch.
                let c = ir_const_i64(jctx(jit), 0x43e0000000000000);
                jit_set_z_lval(jit, op1_def_addr, c);
                jit_set_z_type_info(jit, op1_def_addr, IS_DOUBLE as u32);
            }
        } else {
            if z_mode(op1_def_addr) == IS_REG {
                let c = ir_const_double(jctx(jit), ZEND_LONG_MIN as f64 - 1.0);
                jit_set_z_dval(jit, op1_def_addr, c);
            } else {
                // SIZEOF_ZEND_LONG == 8 branch.
                let c = ir_const_i64(jctx(jit), 0xc3e0000000000000u64 as i64);
                jit_set_z_lval(jit, op1_def_addr, c);
                jit_set_z_type_info(jit, op1_def_addr, IS_DOUBLE as u32);
            }
        }
        if ((*opline).opcode == ZEND_PRE_INC
            || (*opline).opcode == ZEND_PRE_DEC)
            && (*opline).result_type != IS_UNUSED
        {
            if (*opline).opcode == ZEND_PRE_INC {
                if z_mode(res_addr) == IS_REG {
                    let c =
                        ir_const_double(jctx(jit), ZEND_LONG_MAX as f64 + 1.0);
                    jit_set_z_dval(jit, res_addr, c);
                } else {
                    // SIZEOF_ZEND_LONG == 8 branch.
                    let c = ir_const_i64(jctx(jit), 0x43e0000000000000);
                    jit_set_z_lval(jit, res_addr, c);
                    jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
                }
            } else {
                if z_mode(res_addr) == IS_REG {
                    let c =
                        ir_const_double(jctx(jit), ZEND_LONG_MIN as f64 - 1.0);
                    jit_set_z_dval(jit, res_addr, c);
                } else {
                    // SIZEOF_ZEND_LONG == 8 branch.
                    let c =
                        ir_const_i64(jctx(jit), 0xc3e0000000000000u64 as i64);
                    jit_set_z_lval(jit, res_addr, c);
                    jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
                }
            }
        }

        if merge_inputs != 0 {
            merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
            _ir_merge_list(jctx(jit), merge_inputs);
        }
    } else {
        if ((*opline).opcode == ZEND_PRE_INC
            || (*opline).opcode == ZEND_PRE_DEC)
            && (*opline).result_type != IS_UNUSED
        {
            jit_set_z_lval(jit, res_addr, ref_);
            if z_mode(res_addr) != IS_REG {
                jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
            }
        }
    }
    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0 {
        let mut merge_inputs: ir_ref = _ir_end(jctx(jit));

        /* !is_long => cold path */
        _ir_if_false_cold(jctx(jit), if_long);
        if op1_info
            & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE))
            != 0
        {
            jit_set_ex_opline(jit, opline);
            if op1_info & MAY_BE_UNDEF != 0 {
                let if_def: ir_ref;

                if_def = jit_if_not_z_type(jit, op1_addr, IS_UNDEF);
                _ir_if_false_cold(jctx(jit), if_def);

                // zend_error_unchecked(E_WARNING, "Undefined variable $%S", CV_DEF_OF(EX_VAR_TO_NUM(opline->op1.var)));
                // ir_CALL_1 arguments evaluate
                // right-to-left: ir_CONST_U32 before
                // ir_CONST_FC_FUNC.
                let var = ir_const_u32(jctx(jit), (*opline).op1.var);
                let func = jit_const_func(
                    jit,
                    zend_jit_undefined_op_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_1(jctx(jit), IR_VOID as ir_type, func, var);

                jit_set_z_type_info(jit, op1_def_addr, IS_NULL as u32);
                merge_with_empty_true(jit, if_def);

                op1_info |= MAY_BE_NULL;
            }

            ref_ = jit_zval_addr(jit, op1_addr);

            if op1_info & MAY_BE_REF != 0 {
                let if_ref: ir_ref;
                let if_typed: ir_ref;
                let func: ir_ref;
                let mut ref2: ir_ref;
                let arg2: ir_ref;

                // jit_if_Z_TYPE_ref arguments evaluate
                // right-to-left: ir_CONST_U8 first.
                let c = ir_const_u8(jctx(jit), IS_REFERENCE);
                if_ref = jit_if_z_type_ref(jit, ref_, c);
                _ir_if_true(jctx(jit), if_ref);
                ref2 = jit_z_ptr_ref(jit, ref_);

                if_typed = jit_if_typed_ref(jit, ref2);
                _ir_if_true(jctx(jit), if_typed);

                // RETURN_VALUE_USED(opline)
                if (*opline).result_type != IS_UNUSED {
                    debug_assert!(z_mode(res_addr) != IS_REG);
                    arg2 = jit_zval_addr(jit, res_addr);
                } else {
                    arg2 = IR_NULL;
                }
                if (*opline).opcode == ZEND_PRE_INC {
                    func = jit_const_func(
                        jit,
                        zend_jit_pre_inc_typed_ref as usize,
                        IR_FASTCALL_FUNC,
                    );
                } else if (*opline).opcode == ZEND_PRE_DEC {
                    func = jit_const_func(
                        jit,
                        zend_jit_pre_dec_typed_ref as usize,
                        IR_FASTCALL_FUNC,
                    );
                } else if (*opline).opcode == ZEND_POST_INC {
                    func = jit_const_func(
                        jit,
                        zend_jit_post_inc_typed_ref as usize,
                        IR_FASTCALL_FUNC,
                    );
                } else if (*opline).opcode == ZEND_POST_DEC {
                    func = jit_const_func(
                        jit,
                        zend_jit_post_dec_typed_ref as usize,
                        IR_FASTCALL_FUNC,
                    );
                } else {
                    unreachable!()
                }

                _ir_call_2(jctx(jit), IR_VOID as ir_type, func, ref2, arg2);
                zend_jit_check_exception(jit);
                merge_inputs = _ir_end_list(jctx(jit), merge_inputs);

                _ir_if_false(jctx(jit), if_typed);
                ref2 = jit_add_offset(jit, ref2, ZEND_REFERENCE_VAL_OFFSET);
                merge_with_empty_false(jit, if_ref);
                ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
            }

            if (*opline).opcode == ZEND_POST_INC
                || (*opline).opcode == ZEND_POST_DEC
            {
                jit_zval_copy(
                    jit,
                    res_addr,
                    res_use_info,
                    zend_addr_ref_zval(ref_),
                    op1_info,
                    true,
                );
            }
            if (*opline).opcode == ZEND_PRE_INC
                || (*opline).opcode == ZEND_POST_INC
            {
                if (*opline).opcode == ZEND_PRE_INC
                    && (*opline).result_type != IS_UNUSED
                {
                    let arg2 = jit_zval_addr(jit, res_addr);
                    let func = jit_const_func(
                        jit,
                        zend_jit_pre_inc as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_2(jctx(jit), IR_VOID as ir_type, func, ref_, arg2);
                } else {
                    let func = jit_const_func(
                        jit,
                        increment_function as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
                }
            } else {
                if (*opline).opcode == ZEND_PRE_DEC
                    && (*opline).result_type != IS_UNUSED
                {
                    let arg2 = jit_zval_addr(jit, res_addr);
                    let func = jit_const_func(
                        jit,
                        zend_jit_pre_dec as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_2(jctx(jit), IR_VOID as ir_type, func, ref_, arg2);
                } else {
                    let func = jit_const_func(
                        jit,
                        decrement_function as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
                }
            }
            if may_throw != 0 {
                zend_jit_check_exception(jit);
            }
        } else {
            ref_ = jit_z_dval(jit, op1_addr);
            if (*opline).opcode == ZEND_POST_INC
                || (*opline).opcode == ZEND_POST_DEC
            {
                jit_set_z_dval(jit, res_addr, ref_);
                jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
            }
            if (*opline).opcode == ZEND_PRE_INC
                || (*opline).opcode == ZEND_POST_INC
            {
                op = IR_ADD;
            } else {
                op = IR_SUB;
            }
            // ir_BINARY_OP_D arguments evaluate
            // right-to-left: ir_CONST_DOUBLE(1.0) first.
            let one = ir_const_double(jctx(jit), 1.0);
            ref_ = binop(jit, op, IR_DOUBLE, ref_, one);
            jit_set_z_dval(jit, op1_def_addr, ref_);
            if ((*opline).opcode == ZEND_PRE_INC
                || (*opline).opcode == ZEND_PRE_DEC)
                && (*opline).result_type != IS_UNUSED
            {
                jit_set_z_dval(jit, res_addr, ref_);
                jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
            }
        }
        merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
        _ir_merge_list(jctx(jit), merge_inputs);
    }
    if zend_jit_store_var_if_necessary_ex(
        jit,
        (*opline).op1.var as c_int,
        op1_def_addr,
        op1_def_info,
        op1_addr,
        op1_info,
    ) == 0
    {
        return 0;
    }
    if (*opline).result_type != IS_UNUSED {
        if zend_jit_store_var_if_necessary(
            jit,
            (*opline).result.var as c_int,
            res_addr,
            res_info,
        ) == 0
        {
            return 0;
        }
    }
    1
}

// ---- zend_jit_ir.c:5098-5685 (chunk 5 part B: math) ----
//
// Translates zend_jit_math_long_long (5098-5262),
// zend_jit_math_long_double (5264-5296),
// zend_jit_math_double_long (5298-5332),
// zend_jit_math_double_double (5334-5369),
// zend_jit_math_helper (5371-5671) and zend_jit_math
// (5673-5684), x86_64 / non-ZTS / SIZEOF_ZEND_LONG == 8
// as built. The SIZEOF_ZEND_LONG == 4 alternatives in
// zend_jit_math_long_long (jit_set_Z_W2 stores) are not
// compiled on this target, exactly as in the C build;
// they are noted at the two sites. No goto in this range.
//
// New constants: ZEND_ADD/ZEND_SUB/ZEND_MUL/ZEND_DIV
// (zend_vm_opcodes.h:126-129), ZEND_LONG_MAX/ZEND_LONG_MIN
// (zend_long.h:35-36, INT64_MAX/INT64_MIN on this target).
// ZEND_ASSIGN_DIM_OP already exists in chunk 4.
//
// New externs: add_function/sub_function/mul_function/
// div_function (zend_operators.h:55-59, ZEND_FASTCALL;
// the real #[no_mangle] definitions live in
// zend_operators.rs, only their addresses are taken as
// IR constants here, return value ignored as in C).
//
// Deferred symbol: zend_jit_trace_get_exit_point is
// static in the C TU (forward declaration zend_jit.c:110,
// body in zend_jit_trace.c) and lands with the trace
// chunk; loud abort stub with the full signature until
// then (round-582 zend_jit_assign_to_variable pattern),
// never a silent no-op. So the MAY_BE_GUARD overflow
// paths of zend_jit_math_long_long cannot run yet.
// Integration note: sibling parts of this chunk that
// also call zend_jit_trace_get_exit_point must not add
// a second copy of this stub.
//
// Import additions needed in the module head
// (crate::ext_opcache_jit_ir): IR_ADD_OV, IR_SUB_OV,
// IR_MUL_OV, IR_OVERFLOW, IR_INT2FP, _ir_phi_n.
// Everything else used here is already imported
// (IR_ADD/IR_SUB/IR_MUL/IR_DIV/IR_BOOL/IR_DOUBLE/IR_VOID,
// ir_fold1, ir_const_double, ir_const_i64, _ir_if,
// _ir_if_true/_ir_if_true_cold/_ir_if_false_cold,
// _ir_end, _ir_end_list, _ir_merge_list, _ir_merge_n,
// _ir_guard, _ir_guard_not, _ir_call_3, _ir_load).
//
// Existing helpers depended on: jctx, binop (ir_BINARY_OP
// = ir_fold2 with IR_OPT(op, type); ir_BINARY_OP_L is the
// IR_I64 variant, ir_BINARY_OP_D the IR_DOUBLE variant),
// merge_with (ir_MERGE_WITH), jit_const_addr
// (ir_CONST_ADDR), jit_const_func (ir_CONST_FC_FUNC with
// IR_FASTCALL_FUNC), jit_eg_exception, jit_stub_addr,
// jit_z_lval/jit_z_dval, jit_set_z_lval/jit_set_z_dval,
// jit_set_z_type_info, jit_if_z_type, jit_zval_addr,
// jit_set_ex_opline, jit_free_op, zend_jit_same_addr,
// zend_jit_use_reg, zend_jit_def_reg,
// zend_jit_spill_store_inv, zend_jit_load_reg,
// zend_jit_check_exception,
// zend_jit_check_exception_undef_result,
// zend_jit_store_var_if_necessary, has_concrete_type,
// stack_info/set_stack_info/set_stack_type/set_stack_ref,
// ex_var_to_num, zend_addr_mem_zval, z_mode/z_reg/z_zv/
// z_ssa_var, ir_refs/ir_refs_add, jit_globals.current_frame.
//
// Builder macro mapping beyond the chunk-2 note:
// ir_OVERFLOW(x) is ir_fold1(IR_OPT(IR_OVERFLOW, IR_BOOL)),
// ir_INT2D(x) is ir_fold1(IR_OPT(IR_INT2FP, IR_DOUBLE)),
// ir_CONST_DOUBLE/ir_CONST_LONG are
// ir_const_double/ir_const_i64, ir_LOAD_A is
// _ir_load(IR_ADDR), ir_PHI_N/ir_MERGE_N/ir_CALL_3 are
// _ir_phi_n/_ir_merge_n/_ir_call_3, ir_END_list assigns
// back, ir_MERGE_list is _ir_merge_list. Argument
// evaluation order: C evaluates the arguments of
// ir_GUARD/ir_GUARD_NOT right-to-left (chunk-4
// zend_jit_check_exception pattern), so the const/stub
// address is materialised before the overflow/load.
// ir_op locals are u8 (the binop helper's op type); all
// IR_* op values here are < 256. ZEND_ASSERT maps to
// debug_assert!, ZEND_UNREACHABLE() to unreachable!().


extern "C" {
    fn add_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn sub_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn mul_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn div_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
}


pub unsafe fn zend_jit_math_long_long(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    opcode: u8,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    res_info: u32,
    res_use_info: u32,
    mut may_overflow: c_int,
) -> c_int {
    let same_ops = zend_jit_same_addr(op1_addr, op2_addr);
    let mut op: u8;
    let mut op1: ir_ref;
    let mut op2: ir_ref;
    let mut ref_: ir_ref;
    let mut if_overflow: ir_ref = IR_UNUSED;

    if opcode == ZEND_ADD {
        op = if may_overflow != 0 { IR_ADD_OV } else { IR_ADD };
    } else if opcode == ZEND_SUB {
        op = if may_overflow != 0 { IR_SUB_OV } else { IR_SUB };
    } else if opcode == ZEND_MUL {
        op = if may_overflow != 0 { IR_MUL_OV } else { IR_MUL };
    } else if opcode == ZEND_DIV {
        // Upstream has ZEND_UNREACHABLE here, yet DIV
        // reaches this function from zend_jit_math_helper
        // (assign_op/assign_dim_op DIV); that is latent
        // upstream UB (gcc happened to emit IR_MUL in the
        // round-585 probe). Use the sane IR_DIV instead of
        // encoding the UB accident.
        op = IR_DIV;
    } else {
        unreachable!()
    }
    op1 = jit_z_lval(jit, op1_addr);
    op2 = if same_ops { op1 } else { jit_z_lval(jit, op2_addr) };
    ref_ = binop(jit, op, IR_LONG, op1, op2);

    if may_overflow != 0 {
        if res_info & MAY_BE_GUARD != 0 {
            if res_info & MAY_BE_ANY == MAY_BE_LONG {
                let stack = (*jit_globals.current_frame).stack.as_mut_ptr();
                let old_res_info: u32;
                let exit_point: i32;
                let exit_addr: *const c_void;

                if (*opline).opcode == ZEND_ADD
                    && z_mode(op2_addr) == IS_CONST_ZVAL
                    && z_lval_p(z_zv(op2_addr)) == 1
                {
                    old_res_info =
                        stack_info(stack, ex_var_to_num((*opline).result.var));
                    set_stack_type(
                        stack,
                        ex_var_to_num((*opline).result.var),
                        IS_DOUBLE,
                        false,
                    );
                    let c = ir_const_double(
                        jctx(jit),
                        ZEND_LONG_MAX as f64 + 1.0,
                    );
                    set_stack_ref(stack, ex_var_to_num((*opline).result.var), c);
                    exit_point =
                        zend_jit_trace_get_exit_point(opline.add(1), 0) as i32;
                    set_stack_info(
                        stack,
                        ex_var_to_num((*opline).result.var),
                        old_res_info,
                    );
                } else if (*opline).opcode == ZEND_SUB
                    && z_mode(op2_addr) == IS_CONST_ZVAL
                    && z_lval_p(z_zv(op2_addr)) == 1
                {
                    old_res_info =
                        stack_info(stack, ex_var_to_num((*opline).result.var));
                    set_stack_type(
                        stack,
                        ex_var_to_num((*opline).result.var),
                        IS_DOUBLE,
                        false,
                    );
                    let c = ir_const_double(
                        jctx(jit),
                        ZEND_LONG_MIN as f64 - 1.0,
                    );
                    set_stack_ref(stack, ex_var_to_num((*opline).result.var), c);
                    exit_point =
                        zend_jit_trace_get_exit_point(opline.add(1), 0) as i32;
                    set_stack_info(
                        stack,
                        ex_var_to_num((*opline).result.var),
                        old_res_info,
                    );
                } else {
                    exit_point = zend_jit_trace_get_exit_point(opline, 0) as i32;
                }

                exit_addr = zend_jit_trace_get_exit_addr(exit_point as u32);
                if exit_addr.is_null() {
                    return 0;
                }
                // ir_GUARD_NOT arguments evaluate right-to-left:
                // ir_CONST_ADDR before ir_OVERFLOW.
                let addr = jit_const_addr(jit, exit_addr as usize);
                let overflow = ir_fold1(
                    jctx(jit),
                    ir_opt(IR_OVERFLOW as u32, IR_BOOL as u32),
                    ref_,
                );
                _ir_guard_not(jctx(jit), overflow, addr);
                may_overflow = 0;
            } else if res_info & MAY_BE_ANY == MAY_BE_DOUBLE {
                let exit_point = zend_jit_trace_get_exit_point(opline, 0) as i32;
                let exit_addr = zend_jit_trace_get_exit_addr(exit_point as u32);

                if exit_addr.is_null() {
                    return 0;
                }
                // ir_GUARD arguments evaluate right-to-left:
                // ir_CONST_ADDR before ir_OVERFLOW.
                let addr = jit_const_addr(jit, exit_addr as usize);
                let overflow = ir_fold1(
                    jctx(jit),
                    ir_opt(IR_OVERFLOW as u32, IR_BOOL as u32),
                    ref_,
                );
                _ir_guard(jctx(jit), overflow, addr);
            } else {
                unreachable!()
            }
        } else {
            let overflow = ir_fold1(
                jctx(jit),
                ir_opt(IR_OVERFLOW as u32, IR_BOOL as u32),
                ref_,
            );
            if_overflow = _ir_if(jctx(jit), overflow);
            _ir_if_false(jctx(jit), if_overflow);
        }
    }

    if res_info & MAY_BE_ANY != MAY_BE_DOUBLE {
        jit_set_z_lval(jit, res_addr, ref_);

        if z_mode(res_addr) != IS_REG {
            if !zend_jit_same_addr(op1_addr, res_addr) {
                if res_use_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF | MAY_BE_GUARD)
                    != MAY_BE_LONG
                {
                    jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
                }
            }
        }
    }

    if may_overflow != 0 {
        let mut fast_path: ir_ref = IR_UNUSED;

        if res_info & MAY_BE_ANY != MAY_BE_DOUBLE {
            fast_path = _ir_end(jctx(jit));
            _ir_if_true_cold(jctx(jit), if_overflow);
        }
        if opcode == ZEND_ADD {
            if z_mode(op2_addr) == IS_CONST_ZVAL && z_lval_p(z_zv(op2_addr)) == 1 {
                if z_mode(res_addr) == IS_REG {
                    let c = ir_const_double(
                        jctx(jit),
                        ZEND_LONG_MAX as f64 + 1.0,
                    );
                    jit_set_z_dval(jit, res_addr, c);
                } else {
                    // SIZEOF_ZEND_LONG == 8 branch; the == 4
                    // alternative (ir_CONST_LONG(0) +
                    // jit_set_Z_W2(ir_CONST_U32(0x41e00000)))
                    // is not compiled on this target.
                    let c = ir_const_i64(jctx(jit), 0x43e0000000000000);
                    jit_set_z_lval(jit, res_addr, c);
                    jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
                }
                if res_info & MAY_BE_ANY != MAY_BE_DOUBLE {
                    merge_with(jit, fast_path);
                }
                return 1;
            }
            op = IR_ADD;
        } else if opcode == ZEND_SUB {
            if z_mode(op2_addr) == IS_CONST_ZVAL && z_lval_p(z_zv(op2_addr)) == 1 {
                if z_mode(res_addr) == IS_REG {
                    let c = ir_const_double(
                        jctx(jit),
                        ZEND_LONG_MIN as f64 - 1.0,
                    );
                    jit_set_z_dval(jit, res_addr, c);
                } else {
                    // SIZEOF_ZEND_LONG == 8 branch; the == 4
                    // alternative (ir_CONST_LONG(0x00200000) +
                    // jit_set_Z_W2(ir_CONST_U32(0xc1e00000)))
                    // is not compiled on this target. The C
                    // hex literal is unsigned long and wraps
                    // into the int64_t parameter.
                    let c = ir_const_i64(jctx(jit), 0xc3e0000000000000u64 as i64);
                    jit_set_z_lval(jit, res_addr, c);
                    jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
                }
                if res_info & MAY_BE_ANY != MAY_BE_DOUBLE {
                    merge_with(jit, fast_path);
                }
                return 1;
            }
            op = IR_SUB;
        } else if opcode == ZEND_MUL {
            op = IR_MUL;
        } else {
            unreachable!()
        }
        /* reload */
        op1 = jit_z_lval(jit, op1_addr);
        op2 = if same_ops { op1 } else { jit_z_lval(jit, op2_addr) };
        /* disable CSE */
        let old_cse_limit = (*jit).ctx.fold_cse_limit;
        (*jit).ctx.fold_cse_limit = 0x7fffffff;
        op1 = ir_fold1(
            jctx(jit),
            ir_opt(IR_INT2FP as u32, IR_DOUBLE as u32),
            op1,
        );
        op2 = ir_fold1(
            jctx(jit),
            ir_opt(IR_INT2FP as u32, IR_DOUBLE as u32),
            op2,
        );
        (*jit).ctx.fold_cse_limit = old_cse_limit;
        ref_ = binop(jit, op, IR_DOUBLE, op1, op2);
        jit_set_z_dval(jit, res_addr, ref_);
        if z_mode(res_addr) != IS_REG {
            jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
        }
        if res_info & MAY_BE_ANY != MAY_BE_DOUBLE {
            merge_with(jit, fast_path);
        }
    }

    1
}

pub unsafe fn zend_jit_math_long_double(
    jit: *mut zend_jit_ctx,
    opcode: u8,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    res_use_info: u32,
) -> c_int {
    let op: u8;
    let op1: ir_ref;
    let op2: ir_ref;
    let ref_: ir_ref;

    if opcode == ZEND_ADD {
        op = IR_ADD;
    } else if opcode == ZEND_SUB {
        op = IR_SUB;
    } else if opcode == ZEND_MUL {
        op = IR_MUL;
    } else if opcode == ZEND_DIV {
        op = IR_DIV;
    } else {
        unreachable!()
    }
    op1 = jit_z_lval(jit, op1_addr);
    op2 = jit_z_dval(jit, op2_addr);
    let op1d = ir_fold1(
        jctx(jit),
        ir_opt(IR_INT2FP as u32, IR_DOUBLE as u32),
        op1,
    );
    ref_ = binop(jit, op, IR_DOUBLE, op1d, op2);
    jit_set_z_dval(jit, res_addr, ref_);

    if z_mode(res_addr) != IS_REG {
        if res_use_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF | MAY_BE_GUARD)
            != MAY_BE_DOUBLE
        {
            jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
        }
    }
    1
}

pub unsafe fn zend_jit_math_double_long(
    jit: *mut zend_jit_ctx,
    opcode: u8,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    res_use_info: u32,
) -> c_int {
    let op: u8;
    let op1: ir_ref;
    let op2: ir_ref;
    let ref_: ir_ref;

    if opcode == ZEND_ADD {
        op = IR_ADD;
    } else if opcode == ZEND_SUB {
        op = IR_SUB;
    } else if opcode == ZEND_MUL {
        op = IR_MUL;
    } else if opcode == ZEND_DIV {
        op = IR_DIV;
    } else {
        unreachable!()
    }
    op1 = jit_z_dval(jit, op1_addr);
    op2 = jit_z_lval(jit, op2_addr);
    let op2d = ir_fold1(
        jctx(jit),
        ir_opt(IR_INT2FP as u32, IR_DOUBLE as u32),
        op2,
    );
    ref_ = binop(jit, op, IR_DOUBLE, op1, op2d);
    jit_set_z_dval(jit, res_addr, ref_);

    if z_mode(res_addr) != IS_REG {
        if !zend_jit_same_addr(op1_addr, res_addr) {
            if res_use_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF | MAY_BE_GUARD)
                != MAY_BE_DOUBLE
            {
                jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
            }
        }
    }
    1
}

pub unsafe fn zend_jit_math_double_double(
    jit: *mut zend_jit_ctx,
    opcode: u8,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    res_use_info: u32,
) -> c_int {
    let same_ops = zend_jit_same_addr(op1_addr, op2_addr);
    let op: u8;
    let op1: ir_ref;
    let op2: ir_ref;
    let ref_: ir_ref;

    if opcode == ZEND_ADD {
        op = IR_ADD;
    } else if opcode == ZEND_SUB {
        op = IR_SUB;
    } else if opcode == ZEND_MUL {
        op = IR_MUL;
    } else if opcode == ZEND_DIV {
        op = IR_DIV;
    } else {
        unreachable!()
    }
    op1 = jit_z_dval(jit, op1_addr);
    op2 = if same_ops { op1 } else { jit_z_dval(jit, op2_addr) };
    ref_ = binop(jit, op, IR_DOUBLE, op1, op2);
    jit_set_z_dval(jit, res_addr, ref_);

    if z_mode(res_addr) != IS_REG {
        if !zend_jit_same_addr(op1_addr, res_addr) {
            if res_use_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF | MAY_BE_GUARD)
                != MAY_BE_DOUBLE
            {
                jit_set_z_type_info(jit, res_addr, IS_DOUBLE as u32);
            }
        }
    }
    1
}

pub unsafe fn zend_jit_math_helper(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    opcode: u8,
    op1_type: u8,
    op1: znode_op,
    mut op1_addr: zend_jit_addr,
    op1_info: u32,
    op2_type: u8,
    op2: znode_op,
    mut op2_addr: zend_jit_addr,
    op2_info: u32,
    res_var: u32,
    res_addr: zend_jit_addr,
    res_info: u32,
    res_use_info: u32,
    may_overflow: c_int,
    may_throw: c_int,
) -> c_int {
    let mut if_op1_long: ir_ref = IR_UNUSED;
    let mut if_op1_double: ir_ref = IR_UNUSED;
    let mut if_op2_double: ir_ref = IR_UNUSED;
    let mut if_op1_long_op2_long: ir_ref = IR_UNUSED;
    let mut if_op1_long_op2_double: ir_ref = IR_UNUSED;
    let mut if_op1_double_op2_double: ir_ref = IR_UNUSED;
    let mut if_op1_double_op2_long: ir_ref = IR_UNUSED;
    let mut slow_inputs: ir_ref = IR_UNUSED;
    let same_ops = zend_jit_same_addr(op1_addr, op2_addr);
    // ir_refs_init(end_inputs, 6) / ir_refs_init(res_inputs, 6):
    // alloca(ir_refs_size(6)) == 32 bytes, count = 0, limit = 6.
    // A stack buffer of the same size; the refs themselves are
    // written by ir_refs_add before any read, as in C.
    let mut end_inputs_buf = [0 as ir_ref; 8];
    let mut res_inputs_buf = [0 as ir_ref; 8];
    let end_inputs = end_inputs_buf.as_mut_ptr() as *mut ir_refs;
    let res_inputs = res_inputs_buf.as_mut_ptr() as *mut ir_refs;
    (*end_inputs).count = 0;
    (*end_inputs).limit = 6;
    (*res_inputs).count = 0;
    (*res_inputs).limit = 6;

    if z_mode(op1_addr) == IS_REG {
        if !has_concrete_type(op2_info & MAY_BE_ANY)
            && (*(*jit).ra.add(z_ssa_var(op1_addr) as usize)).ref_ == IR_NULL
        {
            /* Force load */
            zend_jit_use_reg(jit, op1_addr);
        }
    } else if z_mode(op2_addr) == IS_REG {
        if !has_concrete_type(op1_info & MAY_BE_ANY)
            && (*(*jit).ra.add(z_ssa_var(op2_addr) as usize)).ref_ == IR_NULL
        {
            /* Force load */
            zend_jit_use_reg(jit, op2_addr);
        }
    }

    if z_mode(res_addr) == IS_REG {
        (*jit).delay_var = z_ssa_var(res_addr) as c_int;
        (*jit).delay_refs = res_inputs;
    }

    if res_info & MAY_BE_GUARD != 0
        && res_info & MAY_BE_LONG != 0
        && op1_info & MAY_BE_LONG != 0
        && op2_info & MAY_BE_LONG != 0
    {
        if op1_info & (MAY_BE_ANY - MAY_BE_LONG) != 0 {
            if_op1_long = jit_if_z_type(jit, op1_addr, IS_LONG);
            _ir_if_true(jctx(jit), if_op1_long);
        }
        if !same_ops && op2_info & (MAY_BE_ANY - MAY_BE_LONG) != 0 {
            if_op1_long_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
            _ir_if_true(jctx(jit), if_op1_long_op2_long);
        }
        if zend_jit_math_long_long(
            jit,
            opline,
            opcode,
            op1_addr,
            op2_addr,
            res_addr,
            res_info,
            res_use_info,
            may_overflow,
        ) == 0
        {
            return 0;
        }
        ir_refs_add(end_inputs, _ir_end(jctx(jit)));
        if if_op1_long != 0 {
            _ir_if_false_cold(jctx(jit), if_op1_long);
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
        if if_op1_long_op2_long != 0 {
            _ir_if_false_cold(jctx(jit), if_op1_long_op2_long);
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    } else if op1_info & MAY_BE_LONG != 0
        && op2_info & MAY_BE_LONG != 0
        && res_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
    {
        if op1_info & (MAY_BE_ANY - MAY_BE_LONG) != 0 {
            if_op1_long = jit_if_z_type(jit, op1_addr, IS_LONG);
            _ir_if_true(jctx(jit), if_op1_long);
        }
        if !same_ops && op2_info & (MAY_BE_ANY - MAY_BE_LONG) != 0 {
            if_op1_long_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
            _ir_if_false_cold(jctx(jit), if_op1_long_op2_long);
            if op2_info & MAY_BE_DOUBLE != 0 {
                if op2_info & (MAY_BE_ANY - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0 {
                    if_op1_long_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
                    _ir_if_false_cold(jctx(jit), if_op1_long_op2_double);
                    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                    _ir_if_true(jctx(jit), if_op1_long_op2_double);
                }
                if zend_jit_math_long_double(
                    jit,
                    opcode,
                    op1_addr,
                    op2_addr,
                    res_addr,
                    res_use_info,
                ) == 0
                {
                    return 0;
                }
                ir_refs_add(end_inputs, _ir_end(jctx(jit)));
            } else {
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            }
            _ir_if_true(jctx(jit), if_op1_long_op2_long);
        }
        if zend_jit_math_long_long(
            jit,
            opline,
            opcode,
            op1_addr,
            op2_addr,
            res_addr,
            res_info,
            res_use_info,
            may_overflow,
        ) == 0
        {
            return 0;
        }
        ir_refs_add(end_inputs, _ir_end(jctx(jit)));

        if if_op1_long != 0 {
            _ir_if_false_cold(jctx(jit), if_op1_long);
        }

        if op1_info & MAY_BE_DOUBLE != 0 {
            if op1_info & (MAY_BE_ANY - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0 {
                if_op1_double = jit_if_z_type(jit, op1_addr, IS_DOUBLE);
                _ir_if_false_cold(jctx(jit), if_op1_double);
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                _ir_if_true(jctx(jit), if_op1_double);
            }
            if op2_info & MAY_BE_DOUBLE != 0 {
                if !same_ops && op2_info & (MAY_BE_ANY - MAY_BE_DOUBLE) != 0 {
                    if_op1_double_op2_double =
                        jit_if_z_type(jit, op2_addr, IS_DOUBLE);
                    _ir_if_true(jctx(jit), if_op1_double_op2_double);
                }
                if zend_jit_math_double_double(
                    jit,
                    opcode,
                    op1_addr,
                    op2_addr,
                    res_addr,
                    res_use_info,
                ) == 0
                {
                    return 0;
                }
                ir_refs_add(end_inputs, _ir_end(jctx(jit)));
                if if_op1_double_op2_double != 0 {
                    _ir_if_false_cold(jctx(jit), if_op1_double_op2_double);
                }
            }
            if !same_ops {
                if op2_info & (MAY_BE_ANY - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0 {
                    if_op1_double_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
                    _ir_if_false_cold(jctx(jit), if_op1_double_op2_long);
                    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                    _ir_if_true(jctx(jit), if_op1_double_op2_long);
                }
                if zend_jit_math_double_long(
                    jit,
                    opcode,
                    op1_addr,
                    op2_addr,
                    res_addr,
                    res_use_info,
                ) == 0
                {
                    return 0;
                }
                ir_refs_add(end_inputs, _ir_end(jctx(jit)));
            } else if if_op1_double_op2_double != 0 {
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            }
        } else if if_op1_long != 0 {
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    } else if op1_info & MAY_BE_DOUBLE != 0
        && op1_info & MAY_BE_LONG == 0
        && op2_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
        && res_info & MAY_BE_DOUBLE != 0
    {
        if op1_info & (MAY_BE_ANY - MAY_BE_DOUBLE) != 0 {
            if_op1_double = jit_if_z_type(jit, op1_addr, IS_DOUBLE);
            _ir_if_false_cold(jctx(jit), if_op1_double);
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            _ir_if_true(jctx(jit), if_op1_double);
        }
        if op2_info & MAY_BE_DOUBLE != 0 {
            if !same_ops && op2_info & (MAY_BE_ANY - MAY_BE_DOUBLE) != 0 {
                if_op1_double_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
                _ir_if_true(jctx(jit), if_op1_double_op2_double);
            }
            if zend_jit_math_double_double(
                jit,
                opcode,
                op1_addr,
                op2_addr,
                res_addr,
                res_use_info,
            ) == 0
            {
                return 0;
            }
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
            if if_op1_double_op2_double != 0 {
                _ir_if_false_cold(jctx(jit), if_op1_double_op2_double);
            }
        }
        if !same_ops && op2_info & MAY_BE_LONG != 0 {
            if op2_info & (MAY_BE_ANY - (MAY_BE_DOUBLE | MAY_BE_LONG)) != 0 {
                if_op1_double_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
                _ir_if_false_cold(jctx(jit), if_op1_double_op2_long);
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                _ir_if_true(jctx(jit), if_op1_double_op2_long);
            }
            if zend_jit_math_double_long(
                jit,
                opcode,
                op1_addr,
                op2_addr,
                res_addr,
                res_use_info,
            ) == 0
            {
                return 0;
            }
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
        } else if if_op1_double_op2_double != 0 {
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    } else if op2_info & MAY_BE_DOUBLE != 0
        && op2_info & MAY_BE_LONG == 0
        && op1_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
        && res_info & MAY_BE_DOUBLE != 0
    {
        if op2_info & (MAY_BE_ANY - MAY_BE_DOUBLE) != 0 {
            if_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
            _ir_if_false_cold(jctx(jit), if_op2_double);
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            _ir_if_true(jctx(jit), if_op2_double);
        }
        if op1_info & MAY_BE_DOUBLE != 0 {
            if !same_ops && op1_info & (MAY_BE_ANY - MAY_BE_DOUBLE) != 0 {
                if_op1_double_op2_double = jit_if_z_type(jit, op1_addr, IS_DOUBLE);
                _ir_if_true(jctx(jit), if_op1_double_op2_double);
            }
            if zend_jit_math_double_double(
                jit,
                opcode,
                op1_addr,
                op2_addr,
                res_addr,
                res_use_info,
            ) == 0
            {
                return 0;
            }
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
            if if_op1_double_op2_double != 0 {
                _ir_if_false_cold(jctx(jit), if_op1_double_op2_double);
            }
        }
        if !same_ops && op1_info & MAY_BE_LONG != 0 {
            if op1_info & (MAY_BE_ANY - (MAY_BE_DOUBLE | MAY_BE_LONG)) != 0 {
                if_op1_long_op2_double = jit_if_z_type(jit, op1_addr, IS_LONG);
                _ir_if_false_cold(jctx(jit), if_op1_long_op2_double);
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                _ir_if_true(jctx(jit), if_op1_long_op2_double);
            }
            if zend_jit_math_long_double(
                jit,
                opcode,
                op1_addr,
                op2_addr,
                res_addr,
                res_use_info,
            ) == 0
            {
                return 0;
            }
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
        } else if if_op1_double_op2_double != 0 {
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    }

    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0
        || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0
    {
        let func: ir_ref;
        let arg1: ir_ref;
        let arg2: ir_ref;
        let arg3: ir_ref;

        if slow_inputs != 0 {
            _ir_merge_list(jctx(jit), slow_inputs);
        }

        if z_mode(op1_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, op1.var as usize);
            if zend_jit_spill_store_inv(jit, op1_addr, real_addr, op1_info) == 0 {
                return 0;
            }
            op1_addr = real_addr;
        }
        if z_mode(op2_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, op2.var as usize);
            if zend_jit_spill_store_inv(jit, op2_addr, real_addr, op2_info) == 0 {
                return 0;
            }
            op2_addr = real_addr;
        }
        if z_mode(res_addr) == IS_REG {
            arg1 = jit_zval_addr(
                jit,
                zend_addr_mem_zval(ZREG_FP as i32, res_var as usize),
            );
        } else {
            arg1 = jit_zval_addr(jit, res_addr);
        }
        arg2 = jit_zval_addr(jit, op1_addr);
        arg3 = jit_zval_addr(jit, op2_addr);
        jit_set_ex_opline(jit, opline);
        if opcode == ZEND_ADD {
            func = jit_const_func(jit, add_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_SUB {
            func = jit_const_func(jit, sub_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_MUL {
            func = jit_const_func(jit, mul_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_DIV {
            func = jit_const_func(jit, div_function as usize, IR_FASTCALL_FUNC);
        } else {
            unreachable!()
        }
        _ir_call_3(jctx(jit), IR_VOID as ir_type, func, arg1, arg2, arg3);

        jit_free_op(jit, op1_type, op1, op1_info, ::core::ptr::null());
        jit_free_op(jit, op2_type, op2, op2_info, ::core::ptr::null());

        if may_throw != 0 {
            if (*opline).opcode == ZEND_ASSIGN_DIM_OP
                && (*opline).op2_type & (IS_VAR | IS_TMP_VAR) != 0
            {
                // ir_GUARD_NOT arguments evaluate right-to-left:
                // jit_STUB_ADDR before jit_EG_exception/load.
                let addr = jit_stub_addr(
                    jit,
                    jit_stub_id::jit_stub_exception_handler_free_op2,
                );
                let eg = jit_eg_exception(jit);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
                _ir_guard_not(jctx(jit), val, addr);
            } else if z_mode(res_addr) == IS_MEM_ZVAL && z_reg(res_addr) == ZREG_RX {
                zend_jit_check_exception_undef_result(jit, opline);
            } else {
                zend_jit_check_exception(jit);
            }
        }
        if z_mode(res_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, res_var as usize);
            if zend_jit_load_reg(jit, real_addr, res_addr, res_info) == 0 {
                return 0;
            }
        }
        ir_refs_add(end_inputs, _ir_end(jctx(jit)));
    }

    if (*end_inputs).count != 0 {
        _ir_merge_n(
            jctx(jit),
            (*end_inputs).count as ir_ref,
            (*end_inputs).refs.as_mut_ptr(),
        );
    }

    if z_mode(res_addr) == IS_REG {
        debug_assert!((*jit).delay_refs == res_inputs);
        debug_assert!((*end_inputs).count == (*res_inputs).count);
        (*jit).delay_var = -1;
        (*jit).delay_refs = ::core::ptr::null_mut();
        if (*res_inputs).count == 1 {
            zend_jit_def_reg(jit, res_addr, *(*res_inputs).refs.as_mut_ptr());
        } else {
            let phi = _ir_phi_n(
                jctx(jit),
                (if res_info & MAY_BE_LONG != 0 {
                    IR_LONG
                } else {
                    IR_DOUBLE
                }) as ir_type,
                (*res_inputs).count as ir_ref,
                (*res_inputs).refs.as_mut_ptr(),
            );
            zend_jit_def_reg(jit, res_addr, phi);
        }
    }

    1
}

pub unsafe fn zend_jit_math(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_addr: zend_jit_addr,
    op2_info: u32,
    op2_addr: zend_jit_addr,
    res_use_info: u32,
    res_info: u32,
    res_addr: zend_jit_addr,
    may_overflow: c_int,
    may_throw: c_int,
) -> c_int {
    debug_assert!(op1_info & MAY_BE_UNDEF == 0 && op2_info & MAY_BE_UNDEF == 0);

    if zend_jit_math_helper(
        jit,
        opline,
        (*opline).opcode,
        (*opline).op1_type,
        (*opline).op1,
        op1_addr,
        op1_info,
        (*opline).op2_type,
        (*opline).op2,
        op2_addr,
        op2_info,
        (*opline).result.var,
        res_addr,
        res_info,
        res_use_info,
        may_overflow,
        may_throw,
    ) == 0
    {
        return 0;
    }
    if zend_jit_store_var_if_necessary(
        jit,
        (*opline).result.var as c_int,
        res_addr,
        res_info,
    ) == 0
    {
        return 0;
    }
    1
}

// ---- zend_jit_ir.c:5686-6288 (R585 part C: add_arrays,
// ---- long_math_helper/long_math, concat_helper/concat,
// ---- assign_op). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs after chunk 4
// ---- (zend_jit_update_regs); nothing here enables JIT.
//
// New constants (dedupe against parallel R585 parts):
//   ZEND_ADD=1, ZEND_SUB=2, ZEND_MUL=3, ZEND_DIV=4,
//   ZEND_MOD=5, ZEND_SL=6, ZEND_SR=7, ZEND_CONCAT=8,
//   ZEND_BW_OR=9, ZEND_BW_AND=10, ZEND_BW_XOR=11
//   (all u8, zend_vm_opcodes.h measured; module opcode
//   constants are u8, so the C switch on the u32
//   opline->extended_value in zend_jit_assign_op is a
//   match with `v == ZEND_* as u32` guards to avoid
//   truncation), IS_UNUSED=0 (u8, zend_compile.h),
//   SIZEOF_ZEND_LONG=8 (usize).
// New struct: zend_ssa_range (zend_ssa.h:25-30:
//   min/max zend_long, underflow/overflow bool;
//   repr(C), sizeof 24). Range params are
//   *mut zend_ssa_range as in C (non-const).
// New type alias: binary_op_type =
//   Option<unsafe extern "C" fn(*mut zval, *mut zval,
//   *mut zval) -> c_int> (zend_compile.h:894;
//   zend_result is c_int, ZEND_FASTCALL is empty on
//   x86_64). New helper: zend_long_is_power_of_two
//   (zend_jit_internal.h:747-750; distinct from the
//   existing is_power_of_two(u32)).
// New extern "C" (real Zend symbols, address taken as
//   IR constant only): bitwise_or_function,
//   bitwise_and_function, bitwise_xor_function,
//   shift_left_function, shift_right_function,
//   mod_function, concat_function (zend_operators.h,
//   all (zval*,zval*,zval*) -> zend_result=c_int),
//   get_binary_op(c_int) -> binary_op_type
//   (zend_compile.h:897).
// New loud abort stubs via the existing
//   jit_deferred_abort! macro (zend_jit_helpers.c
//   bodies land with the helpers chunk; builders only
//   take their addresses): zend_jit_add_arrays_helper,
//   zend_jit_fast_assign_concat_helper,
//   zend_jit_fast_concat_helper,
//   zend_jit_fast_concat_tmp_helper,
//   zend_jit_assign_op_to_typed_ref,
//   zend_jit_assign_op_to_typed_ref_tmp.
// Import additions needed in the module's
//   crate::ext_opcache_jit_ir use list: _ir_mod,
//   _ir_phi_n, IR_FALSE, IR_SAR, IR_SHL, IR_UGT, IR_XOR.
//   (IR_OR/IR_AND/IR_EQ/IR_GE/IR_LONG/IR_ADDR/IR_VOID/
//   IR_UNUSED and _ir_call_1/2/3, _ir_if,
//   _ir_if_true/_cold, _ir_if_false/_cold, _ir_end,
//   _ir_merge_2, _ir_phi_2, _ir_guard, _ir_guard_not,
//   _ir_ijmp, _ir_load, ir_const_i64/u8/u32 are already
//   imported; ir_MOD_L is _ir_mod(ctx, IR_LONG, ..),
//   ir_SHL_L/ir_SAR_L/ir_AND_L/ir_BINARY_OP_L are
//   binop(jit, IR_SHL/IR_SAR/IR_AND/op, IR_LONG, ..),
//   ir_UGT/ir_GE/ir_EQ are cmpop(jit, IR_UGT/IR_GE/
//   IR_EQ, ..), ir_CONST_LONG is ir_const_i64,
//   ir_LOAD_A is _ir_load(ctx, IR_ADDR, ..),
//   ir_PHI_N is _ir_phi_n, ir_MERGE_WITH is the
//   existing merge_with, ir_MERGE_WITH_EMPTY_TRUE/
//   FALSE are merge_with_empty_true/false.)
// Existing helpers relied on: jctx, binop, cmpop,
//   merge_with, merge_with_empty_true/false,
//   jit_const_func (+IR_FASTCALL_FUNC), jit_stub_addr
//   (jit_stub_negative_shift / jit_stub_mod_by_zero /
//   jit_stub_exception_handler_free_op2),
//   jit_eg_exception, jit_eg (+EG_UNINITIALIZED_ZVAL_
//   OFFSET), jit_add_offset, jit_set_ex_opline,
//   jit_z_ptr, jit_set_z_ptr, jit_set_z_type_info
//   (+IS_ARRAY_EX), jit_free_op, jit_if_z_type,
//   jit_if_not_z_type, jit_if_z_type_ref,
//   jit_if_typed_ref, jit_z_lval, jit_set_z_lval,
//   jit_zval_addr, jit_z_ptr_ref, z_mode/z_reg/z_zv/
//   z_ssa_var, z_load, zend_addr_mem_zval,
//   zend_addr_ref_zval, zend_addr_const_zval,
//   zend_jit_same_addr, zend_jit_use_reg,
//   zend_jit_def_reg, zend_jit_spill_store_inv,
//   zend_jit_load_reg,
//   zend_jit_invalidate_var_if_necessary,
//   zend_jit_store_var_if_necessary(_ex),
//   zend_jit_check_exception(_undef_result),
//   zend_jit_undefined_op_helper (existing abort
//   stub), ir_refs/ir_refs_size, zend_jit_ctx fields
//   ra/delay_var/delay_refs, zend_op fields
//   op1/op2/result/extended_value/opcode/op1_type/
//   op2_type/result_type. zend_jit_math_helper is
//   provided by the parallel math part and called
//   with its C signature (opcode is uint8_t in C, so
//   opline->extended_value is cast `as u8` at the
//   call, exactly the C implicit conversion; same
//   for the zend_jit_long_math_helper call in
//   zend_jit_assign_op). zend_jit_assign_to_variable
//   is not used in this range.
// Evaluation order: nested builder macros follow the
//   module's gcc right-to-left convention (const/func/
//   stub-address arguments are materialised before
//   the left-hand load/lval argument), as in chunks
//   3-4.
// Open points / preserved upstream quirks:
//   - zend_jit_long_math_helper MOD non-const path
//     tests `op2_type & (MAY_BE_UNDEF|MAY_BE_NULL|
//     MAY_BE_FALSE)` (operand-type byte against
//     MAY_BE_* bits) at zend_jit_ir.c:5867; preserved
//     verbatim, not "fixed" to op2_info.
//   - The delay_refs assert `res_inputs->count == 2`
//     precedes a `count == 1` branch (C ZEND_ASSERT,
//     debug only); both kept, mapped to debug_assert!.
//   - ir_refs_init(res_inputs, 2) alloca is a 16-byte
//     stack buffer (ir_refs_size(2)); jit->delay_refs
//     points at it only within this call, as in C.
//   - OP1_ADDR()/OP2_ADDR() in zend_jit_concat are
//     inlined (non-abs RT_CONSTANT is opline-relative,
//     same shape as zend_jit_case_start): no new
//     op_addr helper is introduced, to avoid colliding
//     with parallel parts.
//   - offsetof(zend_reference, val) == 8 (gc header),
//     matching jit_zval_ptr_dtor's existing offset.

pub const ZEND_ADD: u8 = 1;
pub const ZEND_SUB: u8 = 2;
pub const ZEND_MUL: u8 = 3;
pub const ZEND_DIV: u8 = 4;
pub const ZEND_MOD: u8 = 5;
pub const ZEND_SL: u8 = 6;
pub const ZEND_SR: u8 = 7;
pub const ZEND_CONCAT: u8 = 8;
pub const ZEND_BW_OR: u8 = 9;
pub const ZEND_BW_AND: u8 = 10;
pub const ZEND_BW_XOR: u8 = 11;
pub const SIZEOF_ZEND_LONG: usize = 8;

/// `zend_ssa_range` (zend_ssa.h:25-30): min@0, max@8,
/// underflow@16, overflow@17, sizeof 24.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_ssa_range {
    pub min: zend_long,
    pub max: zend_long,
    pub underflow: bool,
    pub overflow: bool,
}

/// binary_op_type (zend_compile.h:894):
/// zend_result (ZEND_FASTCALL *)(zval *, zval *, zval *).
pub type binary_op_type =
    Option<unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> c_int>;

/// zend_long_is_power_of_two (zend_jit_internal.h:747).
pub fn zend_long_is_power_of_two(x: zend_long) -> bool {
    x > 0 && x & (x - 1) == 0
}

extern "C" {
    fn bitwise_or_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn bitwise_and_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn bitwise_xor_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn shift_left_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn shift_right_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn mod_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn concat_function(result: *mut zval, op1: *mut zval, op2: *mut zval) -> c_int;
    fn get_binary_op(opcode: c_int) -> binary_op_type;
}

// zend_jit_helpers.c bodies land with the helpers
// chunk; loud abort stubs until then (round-582
// pattern), never silent no-ops. The builders below
// only take their addresses as IR constants.
jit_deferred_abort!(zend_jit_add_arrays_helper);
jit_deferred_abort!(zend_jit_fast_assign_concat_helper);
jit_deferred_abort!(zend_jit_fast_concat_helper);
jit_deferred_abort!(zend_jit_fast_concat_tmp_helper);
jit_deferred_abort!(zend_jit_assign_op_to_typed_ref);
jit_deferred_abort!(zend_jit_assign_op_to_typed_ref_tmp);

pub unsafe fn zend_jit_add_arrays(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_addr: zend_jit_addr,
    op2_info: u32,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
) -> c_int {
    let arg1 = jit_z_ptr(jit, op1_addr);
    let arg2 = jit_z_ptr(jit, op2_addr);

    let func = jit_const_func(jit, zend_jit_add_arrays_helper as usize, IR_FASTCALL_FUNC);
    let ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, arg1, arg2);
    jit_set_z_ptr(jit, res_addr, ref_);
    jit_set_z_type_info(jit, res_addr, IS_ARRAY_EX);
    jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
    jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);
    1
}

pub unsafe fn zend_jit_long_math_helper(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    opcode: u8,
    op1_type: u8,
    op1: znode_op,
    mut op1_addr: zend_jit_addr,
    op1_info: u32,
    op1_range: *mut zend_ssa_range,
    op2_type: u8,
    op2: znode_op,
    mut op2_addr: zend_jit_addr,
    mut op2_info: u32,
    op2_range: *mut zend_ssa_range,
    res_var: u32,
    res_addr: zend_jit_addr,
    res_info: u32,
    res_use_info: u32,
    may_throw: c_int,
) -> c_int {
    let mut ref_: ir_ref = IR_UNUSED;
    let mut if_long1: ir_ref = IR_UNUSED;
    let mut if_long2: ir_ref = IR_UNUSED;
    let same_ops = zend_jit_same_addr(op1_addr, op2_addr);
    // ir_refs_init(res_inputs, 2): alloca(ir_refs_size(2))
    let mut res_inputs_buf = [0u64; 2];
    let res_inputs = res_inputs_buf.as_mut_ptr() as *mut ir_refs;
    (*res_inputs).count = 0;
    (*res_inputs).limit = 2;

    if z_mode(op1_addr) == IS_REG
        && z_load(jit, op1_addr) != 0
        && (*(*jit).ra.add(z_ssa_var(op1_addr) as usize)).ref_ == IR_NULL
    {
        /* Force load */
        zend_jit_use_reg(jit, op1_addr);
    }
    if z_mode(op2_addr) == IS_REG
        && z_load(jit, op2_addr) != 0
        && (*(*jit).ra.add(z_ssa_var(op2_addr) as usize)).ref_ == IR_NULL
    {
        /* Force load */
        zend_jit_use_reg(jit, op2_addr);
    }

    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0 {
        if_long1 = jit_if_z_type(jit, op1_addr, IS_LONG);
        _ir_if_true(jctx(jit), if_long1);
    }
    if !same_ops && op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0 {
        if_long2 = jit_if_z_type(jit, op2_addr, IS_LONG);
        _ir_if_true(jctx(jit), if_long2);
    }

    if opcode == ZEND_SL {
        if z_mode(op2_addr) == IS_CONST_ZVAL {
            let op2_lval = z_lval_p(z_zv(op2_addr));

            if op2_lval as zend_ulong >= (SIZEOF_ZEND_LONG * 8) as zend_ulong {
                if op2_lval > 0 {
                    ref_ = ir_const_i64(jctx(jit), 0);
                } else {
                    zend_jit_invalidate_var_if_necessary(jit, op1_type, op1_addr, op1);
                    zend_jit_invalidate_var_if_necessary(jit, op2_type, op2_addr, op2);
                    jit_set_ex_opline(jit, opline);
                    // ir_GUARD arguments evaluate right-to-left.
                    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_negative_shift);
                    _ir_guard(jctx(jit), IR_FALSE, addr);
                    if z_mode(res_addr) == IS_REG {
                        ref_ = ir_const_i64(jctx(jit), 0); // dead code
                    }
                }
            } else {
                // ir_SHL_L arguments evaluate right-to-left:
                // ir_CONST_LONG before jit_Z_LVAL.
                let c = ir_const_i64(jctx(jit), op2_lval);
                let op1_ref = jit_z_lval(jit, op1_addr);
                ref_ = binop(jit, IR_SHL, IR_LONG, op1_ref, c);
            }
        } else {
            ref_ = jit_z_lval(jit, op2_addr);
            if op2_range.is_null()
                || (*op2_range).min < 0
                || (*op2_range).max >= (SIZEOF_ZEND_LONG * 8) as zend_long
            {
                let op1_ref = jit_z_lval(jit, op1_addr);

                let c = ir_const_i64(jctx(jit), (SIZEOF_ZEND_LONG * 8 - 1) as zend_long);
                let cmp = cmpop(jit, IR_UGT, ref_, c);
                let if_wrong = _ir_if(jctx(jit), cmp);
                _ir_if_true_cold(jctx(jit), if_wrong);
                let c = ir_const_i64(jctx(jit), 0);
                let cmp = cmpop(jit, IR_GE, ref_, c);
                let if_ok = _ir_if(jctx(jit), cmp);
                _ir_if_false(jctx(jit), if_ok);
                jit_set_ex_opline(jit, opline);
                zend_jit_invalidate_var_if_necessary(jit, op1_type, op1_addr, op1);
                zend_jit_invalidate_var_if_necessary(jit, op2_type, op2_addr, op2);
                let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_negative_shift);
                _ir_ijmp(jctx(jit), addr);
                _ir_if_true(jctx(jit), if_ok);
                let ref2 = ir_const_i64(jctx(jit), 0);
                let cold_path = _ir_end(jctx(jit));
                _ir_if_false(jctx(jit), if_wrong);
                ref_ = binop(jit, IR_SHL, IR_LONG, op1_ref, ref_);
                merge_with(jit, cold_path);
                ref_ = _ir_phi_2(jctx(jit), IR_LONG as ir_type, ref_, ref2);
            } else {
                let op1_ref = jit_z_lval(jit, op1_addr);
                ref_ = binop(jit, IR_SHL, IR_LONG, op1_ref, ref_);
            }
        }
    } else if opcode == ZEND_SR {
        if z_mode(op2_addr) == IS_CONST_ZVAL {
            let op2_lval = z_lval_p(z_zv(op2_addr));

            if op2_lval as zend_ulong >= (SIZEOF_ZEND_LONG * 8) as zend_ulong {
                if op2_lval > 0 {
                    let c = ir_const_i64(jctx(jit), (SIZEOF_ZEND_LONG * 8 - 1) as zend_long);
                    let op1_ref = jit_z_lval(jit, op1_addr);
                    ref_ = binop(jit, IR_SAR, IR_LONG, op1_ref, c);
                } else {
                    zend_jit_invalidate_var_if_necessary(jit, op1_type, op1_addr, op1);
                    zend_jit_invalidate_var_if_necessary(jit, op2_type, op2_addr, op2);
                    jit_set_ex_opline(jit, opline);
                    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_negative_shift);
                    _ir_guard(jctx(jit), IR_FALSE, addr);
                    if z_mode(res_addr) == IS_REG {
                        ref_ = ir_const_i64(jctx(jit), 0); // dead code
                    }
                }
            } else {
                let c = ir_const_i64(jctx(jit), op2_lval);
                let op1_ref = jit_z_lval(jit, op1_addr);
                ref_ = binop(jit, IR_SAR, IR_LONG, op1_ref, c);
            }
        } else {
            ref_ = jit_z_lval(jit, op2_addr);
            if op2_range.is_null()
                || (*op2_range).min < 0
                || (*op2_range).max >= (SIZEOF_ZEND_LONG * 8) as zend_long
            {
                let c = ir_const_i64(jctx(jit), (SIZEOF_ZEND_LONG * 8 - 1) as zend_long);
                let cmp = cmpop(jit, IR_UGT, ref_, c);
                let if_wrong = _ir_if(jctx(jit), cmp);
                _ir_if_true_cold(jctx(jit), if_wrong);
                let c = ir_const_i64(jctx(jit), 0);
                let cmp = cmpop(jit, IR_GE, ref_, c);
                let if_ok = _ir_if(jctx(jit), cmp);
                _ir_if_false(jctx(jit), if_ok);
                jit_set_ex_opline(jit, opline);
                zend_jit_invalidate_var_if_necessary(jit, op1_type, op1_addr, op1);
                zend_jit_invalidate_var_if_necessary(jit, op2_type, op2_addr, op2);
                let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_negative_shift);
                _ir_ijmp(jctx(jit), addr);
                _ir_if_true(jctx(jit), if_ok);
                let ref2 = ir_const_i64(jctx(jit), (SIZEOF_ZEND_LONG * 8 - 1) as zend_long);
                let cold_path = _ir_end(jctx(jit));
                _ir_if_false(jctx(jit), if_wrong);
                merge_with(jit, cold_path);
                ref_ = _ir_phi_2(jctx(jit), IR_LONG as ir_type, ref_, ref2);
            }
            let op1_ref = jit_z_lval(jit, op1_addr);
            ref_ = binop(jit, IR_SAR, IR_LONG, op1_ref, ref_);
        }
    } else if opcode == ZEND_MOD {
        if z_mode(op2_addr) == IS_CONST_ZVAL {
            let op2_lval = z_lval_p(z_zv(op2_addr));

            if op2_lval == 0 {
                zend_jit_invalidate_var_if_necessary(jit, op1_type, op1_addr, op1);
                zend_jit_invalidate_var_if_necessary(jit, op2_type, op2_addr, op2);
                jit_set_ex_opline(jit, opline);
                let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_mod_by_zero);
                _ir_guard(jctx(jit), IR_FALSE, addr);
                if z_mode(res_addr) == IS_REG {
                    ref_ = ir_const_i64(jctx(jit), 0); // dead code
                }
            } else if op2_lval == -1 {
                /* Prevent overflow error/crash if op1 == LONG_MIN */
                ref_ = ir_const_i64(jctx(jit), 0);
            } else if zend_long_is_power_of_two(op2_lval)
                && !op1_range.is_null()
                && (*op1_range).min >= 0
            {
                let c = ir_const_i64(jctx(jit), op2_lval - 1);
                let op1_ref = jit_z_lval(jit, op1_addr);
                ref_ = binop(jit, IR_AND, IR_LONG, op1_ref, c);
            } else {
                let c = ir_const_i64(jctx(jit), op2_lval);
                let op1_ref = jit_z_lval(jit, op1_addr);
                ref_ = _ir_mod(jctx(jit), IR_LONG as ir_type, op1_ref, c);
            }
        } else {
            let mut zero_path: ir_ref = 0;
            let op1_ref = jit_z_lval(jit, op1_addr);

            ref_ = jit_z_lval(jit, op2_addr);
            if (op2_type as u32) & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE) != 0
                || op2_range.is_null()
                || ((*op2_range).min <= 0 && (*op2_range).max >= 0)
            {
                let if_ok = _ir_if(jctx(jit), ref_);
                _ir_if_false(jctx(jit), if_ok);
                jit_set_ex_opline(jit, opline);
                zend_jit_invalidate_var_if_necessary(jit, op1_type, op1_addr, op1);
                zend_jit_invalidate_var_if_necessary(jit, op2_type, op2_addr, op2);
                let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_mod_by_zero);
                _ir_ijmp(jctx(jit), addr);
                _ir_if_true(jctx(jit), if_ok);
            }

            /* Prevent overflow error/crash if op1 == LONG_MIN and op2 == -1 */
            if op2_range.is_null() || ((*op2_range).min <= -1 && (*op2_range).max >= -1) {
                let c = ir_const_i64(jctx(jit), -1);
                let cmp = cmpop(jit, IR_EQ, ref_, c);
                let if_minus_one = _ir_if(jctx(jit), cmp);
                _ir_if_true_cold(jctx(jit), if_minus_one);
                zero_path = _ir_end(jctx(jit));
                _ir_if_false(jctx(jit), if_minus_one);
            }
            ref_ = _ir_mod(jctx(jit), IR_LONG as ir_type, op1_ref, ref_);

            if zero_path != 0 {
                merge_with(jit, zero_path);
                let c = ir_const_i64(jctx(jit), 0);
                ref_ = _ir_phi_2(jctx(jit), IR_LONG as ir_type, ref_, c);
            }
        }
    } else {
        let op: u8 = if opcode == ZEND_BW_OR {
            IR_OR
        } else if opcode == ZEND_BW_AND {
            IR_AND
        } else if opcode == ZEND_BW_XOR {
            IR_XOR
        } else {
            unreachable!()
        };
        let op1 = jit_z_lval(jit, op1_addr);
        let op2 = if same_ops { op1 } else { jit_z_lval(jit, op2_addr) };
        ref_ = binop(jit, op, IR_LONG, op1, op2);
    }

    if ref_ != 0 {
        if z_mode(res_addr) == IS_REG
            && (op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0
                || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0)
        {
            (*jit).delay_var = z_ssa_var(res_addr) as c_int;
            (*jit).delay_refs = res_inputs;
        }
        jit_set_z_lval(jit, res_addr, ref_);
        if z_mode(res_addr) != IS_REG {
            if !zend_jit_same_addr(op1_addr, res_addr) {
                if res_use_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF | MAY_BE_GUARD)
                    != MAY_BE_LONG
                {
                    jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
                }
            }
        }
    }

    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0
        || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0
    {
        let fast_path = _ir_end(jctx(jit));
        let func: ir_ref;
        let arg1: ir_ref;
        let arg2: ir_ref;
        let arg3: ir_ref;

        if if_long2 != 0 && if_long1 != 0 {
            _ir_if_false_cold(jctx(jit), if_long2);
            let ref_ = _ir_end(jctx(jit));
            _ir_if_false_cold(jctx(jit), if_long1);
            let end = _ir_end(jctx(jit));
            _ir_merge_2(jctx(jit), ref_, end);
        } else if if_long1 != 0 {
            _ir_if_false_cold(jctx(jit), if_long1);
        } else if if_long2 != 0 {
            _ir_if_false_cold(jctx(jit), if_long2);
        }

        if op1_info & MAY_BE_UNDEF != 0 {
            let mut ref_ = jit_zval_addr(jit, op1_addr);
            let if_def = jit_if_not_z_type(jit, op1_addr, IS_UNDEF);
            _ir_if_false_cold(jctx(jit), if_def);

            // zend_error_unchecked(E_WARNING, "Undefined variable $%S", CV_DEF_OF(EX_VAR_TO_NUM(opline->op1.var)));
            jit_set_ex_opline(jit, opline);
            // ir_CALL_1 arguments evaluate right-to-left.
            let c = ir_const_u32(jctx(jit), (*opline).op1.var);
            let func = jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, c);

            let ref2 = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
            merge_with_empty_true(jit, if_def);
            ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
            op1_addr = zend_addr_ref_zval(ref_);
        }

        if op2_info & MAY_BE_UNDEF != 0 {
            let mut ref_ = jit_zval_addr(jit, op2_addr);
            let if_def = jit_if_not_z_type(jit, op2_addr, IS_UNDEF);
            _ir_if_false_cold(jctx(jit), if_def);

            // zend_error_unchecked(E_WARNING, "Undefined variable $%S", CV_DEF_OF(EX_VAR_TO_NUM(opline->op2.var)));
            jit_set_ex_opline(jit, opline);
            let c = ir_const_u32(jctx(jit), (*opline).op2.var);
            let func = jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, c);

            let ref2 = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
            merge_with_empty_true(jit, if_def);
            ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
            op2_addr = zend_addr_ref_zval(ref_);
        }

        if z_mode(op1_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, op1.var as usize);
            if zend_jit_spill_store_inv(jit, op1_addr, real_addr, op1_info) == 0 {
                return 0;
            }
            op1_addr = real_addr;
        }
        if z_mode(op2_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, op2.var as usize);
            if zend_jit_spill_store_inv(jit, op2_addr, real_addr, op2_info) == 0 {
                return 0;
            }
            op2_addr = real_addr;
        }
        if z_mode(res_addr) == IS_REG {
            arg1 = jit_zval_addr(jit, zend_addr_mem_zval(ZREG_FP as i32, res_var as usize));
        } else {
            arg1 = jit_zval_addr(jit, res_addr);
        }
        arg2 = jit_zval_addr(jit, op1_addr);
        arg3 = jit_zval_addr(jit, op2_addr);
        jit_set_ex_opline(jit, opline);
        if opcode == ZEND_BW_OR {
            func = jit_const_func(jit, bitwise_or_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_BW_AND {
            func = jit_const_func(jit, bitwise_and_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_BW_XOR {
            func = jit_const_func(jit, bitwise_xor_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_SL {
            func = jit_const_func(jit, shift_left_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_SR {
            func = jit_const_func(jit, shift_right_function as usize, IR_FASTCALL_FUNC);
        } else if opcode == ZEND_MOD {
            func = jit_const_func(jit, mod_function as usize, IR_FASTCALL_FUNC);
        } else {
            unreachable!()
        }
        _ir_call_3(jctx(jit), IR_VOID as ir_type, func, arg1, arg2, arg3);

        if op1_addr == res_addr && op2_info & MAY_BE_RCN != 0 {
            /* compound assignment may decrement "op2" refcount */
            op2_info |= MAY_BE_RC1;
        }

        jit_free_op(jit, op1_type, op1, op1_info, ::core::ptr::null());
        jit_free_op(jit, op2_type, op2, op2_info, ::core::ptr::null());

        if may_throw != 0 {
            if (*opline).opcode == ZEND_ASSIGN_DIM_OP
                && (*opline).op2_type & (IS_VAR | IS_TMP_VAR) != 0
            {
                // ir_GUARD_NOT arguments evaluate right-to-left:
                // jit_STUB_ADDR before jit_EG_exception/load.
                let addr =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler_free_op2);
                let eg = jit_eg_exception(jit);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
                _ir_guard_not(jctx(jit), val, addr);
            } else if z_mode(res_addr) == IS_MEM_ZVAL && z_reg(res_addr) == ZREG_RX {
                zend_jit_check_exception_undef_result(jit, opline);
            } else {
                zend_jit_check_exception(jit);
            }
        }

        if z_mode(res_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, res_var as usize);
            if zend_jit_load_reg(jit, real_addr, res_addr, res_info) == 0 {
                return 0;
            }
        }

        let end = _ir_end(jctx(jit));
        _ir_merge_2(jctx(jit), fast_path, end);

        if z_mode(res_addr) == IS_REG {
            debug_assert!((*jit).delay_refs == res_inputs);
            debug_assert!((*res_inputs).count == 2);
            (*jit).delay_var = -1;
            (*jit).delay_refs = ::core::ptr::null_mut();
            if (*res_inputs).count == 1 {
                let first = *(*res_inputs).refs.as_mut_ptr();
                zend_jit_def_reg(jit, res_addr, first);
            } else {
                let phi = _ir_phi_n(
                    jctx(jit),
                    IR_LONG as ir_type,
                    (*res_inputs).count as ir_ref,
                    (*res_inputs).refs.as_mut_ptr(),
                );
                zend_jit_def_reg(jit, res_addr, phi);
            }
        }
    }

    // Keep the alloca-equivalent buffer live for the
    // whole call, as in C.
    ::core::hint::black_box(&res_inputs_buf);
    1
}

pub unsafe fn zend_jit_long_math(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_range: *mut zend_ssa_range,
    op1_addr: zend_jit_addr,
    op2_info: u32,
    op2_range: *mut zend_ssa_range,
    op2_addr: zend_jit_addr,
    res_use_info: u32,
    res_info: u32,
    res_addr: zend_jit_addr,
    may_throw: c_int,
) -> c_int {
    debug_assert!(op1_info & MAY_BE_LONG != 0 && op2_info & MAY_BE_LONG != 0);

    if zend_jit_long_math_helper(
        jit,
        opline,
        (*opline).opcode,
        (*opline).op1_type,
        (*opline).op1,
        op1_addr,
        op1_info,
        op1_range,
        (*opline).op2_type,
        (*opline).op2,
        op2_addr,
        op2_info,
        op2_range,
        (*opline).result.var,
        res_addr,
        res_info,
        res_use_info,
        may_throw,
    ) == 0
    {
        return 0;
    }
    if zend_jit_store_var_if_necessary(jit, (*opline).result.var as c_int, res_addr, res_info)
        == 0
    {
        return 0;
    }
    1
}

pub unsafe fn zend_jit_concat_helper(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_type: u8,
    op1: znode_op,
    op1_addr: zend_jit_addr,
    mut op1_info: u32,
    op2_type: u8,
    op2: znode_op,
    op2_addr: zend_jit_addr,
    mut op2_info: u32,
    res_addr: zend_jit_addr,
    may_throw: c_int,
) -> c_int {
    let mut if_op1_string: ir_ref = IR_UNUSED;
    let mut if_op2_string: ir_ref = IR_UNUSED;
    let mut fast_path: ir_ref = IR_UNUSED;

    if op1_info & MAY_BE_STRING != 0 && op2_info & MAY_BE_STRING != 0 {
        if op1_info & ((MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) - MAY_BE_STRING) != 0 {
            if_op1_string = jit_if_z_type(jit, op1_addr, IS_STRING);
            _ir_if_true(jctx(jit), if_op1_string);
        }
        if op2_info & ((MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) - MAY_BE_STRING) != 0 {
            if_op2_string = jit_if_z_type(jit, op2_addr, IS_STRING);
            _ir_if_true(jctx(jit), if_op2_string);
        }
        if zend_jit_same_addr(op1_addr, res_addr) {
            let arg1 = jit_zval_addr(jit, res_addr);
            let arg2 = jit_zval_addr(jit, op2_addr);

            let func = jit_const_func(
                jit,
                zend_jit_fast_assign_concat_helper as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_2(jctx(jit), IR_VOID as ir_type, func, arg1, arg2);
            /* concatenation with itself may reduce refcount */
            op2_info |= MAY_BE_RC1;
        } else {
            let arg1 = jit_zval_addr(jit, res_addr);
            let arg2 = jit_zval_addr(jit, op1_addr);
            let arg3 = jit_zval_addr(jit, op2_addr);

            if op1_type == IS_CV || op1_type == IS_CONST {
                let func =
                    jit_const_func(jit, zend_jit_fast_concat_helper as usize, IR_FASTCALL_FUNC);
                _ir_call_3(jctx(jit), IR_VOID as ir_type, func, arg1, arg2, arg3);
            } else {
                let func = jit_const_func(
                    jit,
                    zend_jit_fast_concat_tmp_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(jctx(jit), IR_VOID as ir_type, func, arg1, arg2, arg3);
            }
        }
        /* concatenation with empty string may increase refcount */
        op2_info |= MAY_BE_RCN;
        jit_free_op(jit, op2_type, op2, op2_info, opline);
        if if_op1_string != 0 || if_op2_string != 0 {
            fast_path = _ir_end(jctx(jit));
        }
    }
    if op1_info & ((MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) - MAY_BE_STRING) != 0
        || op2_info & ((MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) - MAY_BE_STRING) != 0
    {
        if op1_info & MAY_BE_STRING != 0 && op2_info & MAY_BE_STRING != 0 {
            if if_op1_string != 0 && if_op2_string != 0 {
                _ir_if_false(jctx(jit), if_op1_string);
                merge_with_empty_false(jit, if_op2_string);
            } else if if_op1_string != 0 {
                _ir_if_false_cold(jctx(jit), if_op1_string);
            } else if if_op2_string != 0 {
                _ir_if_false_cold(jctx(jit), if_op2_string);
            }
        }
        let arg1 = jit_zval_addr(jit, res_addr);
        let arg2 = jit_zval_addr(jit, op1_addr);
        let arg3 = jit_zval_addr(jit, op2_addr);

        jit_set_ex_opline(jit, opline);
        let func = jit_const_func(jit, concat_function as usize, IR_FASTCALL_FUNC);
        _ir_call_3(jctx(jit), IR_VOID as ir_type, func, arg1, arg2, arg3);
        /* concatenation with empty string may increase refcount */
        op1_info |= MAY_BE_RCN;
        op2_info |= MAY_BE_RCN;
        jit_free_op(jit, op1_type, op1, op1_info, ::core::ptr::null());
        jit_free_op(jit, op2_type, op2, op2_info, ::core::ptr::null());
        if may_throw != 0 {
            if (*opline).opcode == ZEND_ASSIGN_DIM_OP
                && (*opline).op2_type & (IS_VAR | IS_TMP_VAR) != 0
            {
                let addr =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler_free_op2);
                let eg = jit_eg_exception(jit);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
                _ir_guard_not(jctx(jit), val, addr);
            } else if z_mode(res_addr) == IS_MEM_ZVAL && z_reg(res_addr) == ZREG_RX {
                zend_jit_check_exception_undef_result(jit, opline);
            } else {
                zend_jit_check_exception(jit);
            }
        }
        if op1_info & MAY_BE_STRING != 0 && op2_info & MAY_BE_STRING != 0 {
            merge_with(jit, fast_path);
        }
    }
    1
}

pub unsafe fn zend_jit_concat(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op2_info: u32,
    res_addr: zend_jit_addr,
    may_throw: c_int,
) -> c_int {
    debug_assert!(op1_info & MAY_BE_UNDEF == 0 && op2_info & MAY_BE_UNDEF == 0);
    debug_assert!(op1_info & MAY_BE_STRING != 0 && op2_info & MAY_BE_STRING != 0);

    // OP1_ADDR(): OP_ADDR(opline, op1_type, op1),
    // ZEND_USE_ABS_CONST_ADDR == 0 (RT_CONSTANT is
    // opline-relative).
    let op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8).add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };
    // OP2_ADDR(): OP_ADDR(opline, op2_type, op2).
    let op2_addr = if (*opline).op2_type == IS_CONST {
        let zv = (opline as *const u8).add((*opline).op2.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize)
    };

    zend_jit_concat_helper(
        jit,
        opline,
        (*opline).op1_type,
        (*opline).op1,
        op1_addr,
        op1_info,
        (*opline).op2_type,
        (*opline).op2,
        op2_addr,
        op2_info,
        res_addr,
        may_throw,
    )
}

pub unsafe fn zend_jit_assign_op(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_range: *mut zend_ssa_range,
    op1_def_info: u32,
    mut op1_def_addr: zend_jit_addr,
    op1_mem_info: u32,
    op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    may_overflow: c_int,
    may_throw: c_int,
) -> c_int {
    let mut result: c_int = 1;
    let mut slow_path: ir_ref = IR_UNUSED;

    debug_assert!((*opline).op1_type == IS_CV && (*opline).result_type == IS_UNUSED);
    debug_assert!(op1_info & MAY_BE_UNDEF == 0 && op2_info & MAY_BE_UNDEF == 0);

    if op1_info & MAY_BE_REF != 0 {
        let binary_op = get_binary_op((*opline).extended_value as c_int);

        if z_mode(op2_addr) == IS_REG
            && z_load(jit, op2_addr) != 0
            && (*(*jit).ra.add(z_ssa_var(op2_addr) as usize)).ref_ == IR_NULL
        {
            /* Force load, so that the register is defined on all paths */
            zend_jit_use_reg(jit, op2_addr);
        }

        let mut ref_ = jit_zval_addr(jit, op1_addr);
        // jit_if_Z_TYPE_ref arguments evaluate
        // right-to-left: ir_CONST_U8 before the load.
        let c = ir_const_u8(jctx(jit), IS_REFERENCE);
        let if_op1_ref = jit_if_z_type_ref(jit, ref_, c);
        _ir_if_false(jctx(jit), if_op1_ref);
        let op1_noref_path = _ir_end(jctx(jit));
        _ir_if_true(jctx(jit), if_op1_ref);
        let mut ref2 = jit_z_ptr_ref(jit, ref_);

        let if_op1_typed = jit_if_typed_ref(jit, ref2);
        _ir_if_true_cold(jctx(jit), if_op1_typed);

        let arg2: ir_ref;
        if z_mode(op2_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize);
            if zend_jit_spill_store_inv(jit, op2_addr, real_addr, op2_info) == 0 {
                return 0;
            }
            arg2 = jit_zval_addr(jit, real_addr);
        } else {
            arg2 = jit_zval_addr(jit, op2_addr);
        }
        jit_set_ex_opline(jit, opline);
        // ir_CALL_3 arguments evaluate right-to-left:
        // ir_CONST_FC_FUNC(binary_op) first, then the
        // typed-ref helper const.
        let binary_op_ref = jit_const_func(
            jit,
            binary_op.map(|f| f as usize).unwrap_or(0),
            IR_FASTCALL_FUNC,
        );
        if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0
            && op2_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE) != 0
        {
            let func = jit_const_func(
                jit,
                zend_jit_assign_op_to_typed_ref_tmp as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_3(jctx(jit), IR_VOID as ir_type, func, ref2, arg2, binary_op_ref);
        } else {
            let func = jit_const_func(
                jit,
                zend_jit_assign_op_to_typed_ref as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_3(jctx(jit), IR_VOID as ir_type, func, ref2, arg2, binary_op_ref);
        }
        zend_jit_check_exception(jit);
        slow_path = _ir_end(jctx(jit));

        _ir_if_false(jctx(jit), if_op1_typed);
        // offsetof(zend_reference, val) == 8
        ref2 = jit_add_offset(jit, ref2, 8);

        merge_with(jit, op1_noref_path);
        ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
        debug_assert!(op1_addr == op1_def_addr);
        op1_def_addr = zend_addr_ref_zval(ref_);
        op1_addr = op1_def_addr;
    }

    // switch (opline->extended_value)
    match (*opline).extended_value {
        v if v == ZEND_ADD as u32
            || v == ZEND_SUB as u32
            || v == ZEND_MUL as u32
            || v == ZEND_DIV as u32 =>
        {
            result = zend_jit_math_helper(
                jit,
                opline,
                (*opline).extended_value as u8,
                (*opline).op1_type,
                (*opline).op1,
                op1_addr,
                op1_info,
                (*opline).op2_type,
                (*opline).op2,
                op2_addr,
                op2_info,
                (*opline).op1.var,
                op1_def_addr,
                op1_def_info,
                op1_mem_info,
                may_overflow,
                may_throw,
            );
        }
        v if v == ZEND_BW_OR as u32
            || v == ZEND_BW_AND as u32
            || v == ZEND_BW_XOR as u32
            || v == ZEND_SL as u32
            || v == ZEND_SR as u32
            || v == ZEND_MOD as u32 =>
        {
            result = zend_jit_long_math_helper(
                jit,
                opline,
                (*opline).extended_value as u8,
                (*opline).op1_type,
                (*opline).op1,
                op1_addr,
                op1_info,
                op1_range,
                (*opline).op2_type,
                (*opline).op2,
                op2_addr,
                op2_info,
                op2_range,
                (*opline).op1.var,
                op1_def_addr,
                op1_def_info,
                op1_mem_info,
                may_throw,
            );
        }
        v if v == ZEND_CONCAT as u32 => {
            result = zend_jit_concat_helper(
                jit,
                opline,
                (*opline).op1_type,
                (*opline).op1,
                op1_addr,
                op1_info,
                (*opline).op2_type,
                (*opline).op2,
                op2_addr,
                op2_info,
                op1_def_addr,
                may_throw,
            );
        }
        _ => unreachable!(),
    }

    if zend_jit_store_var_if_necessary_ex(
        jit,
        (*opline).op1.var as c_int,
        op1_def_addr,
        op1_def_info,
        op1_addr,
        op1_info,
    ) == 0
    {
        return 0;
    }

    if op1_info & MAY_BE_REF != 0 {
        merge_with(jit, slow_path);
    }

    result
}

// ---- zend_jit_ir.c:6289-7602 (R586 chunk 6: zval deref
// ---- helpers, simple_assign, assign_to_variable_call,
// ---- assign_to_variable (replacing the round-582 loud
// ---- abort stub), qm_assign, assign, cmp_op,
// ---- cmp_long_long/long_double/double_long/
// ---- double_double/slow, cmp, identical). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module; delete the old zend_jit_assign_to_variable
// ---- stub body; nothing here enables JIT.
//
// New constants (zend_vm_opcodes.h / zend_types.h
// measured): IS_INDIRECT=12 (u8), ZEND_IS_IDENTICAL=16,
// ZEND_IS_NOT_IDENTICAL=17, ZEND_IS_EQUAL=18,
// ZEND_IS_NOT_EQUAL=19, ZEND_IS_SMALLER=20,
// ZEND_IS_SMALLER_OR_EQUAL=21, ZEND_ASSIGN=22,
// ZEND_JMPZ=43, ZEND_JMPNZ=44, ZEND_JMPZ_EX=46,
// ZEND_JMPNZ_EX=47, ZEND_CASE=48, ZEND_CASE_STRICT=196
// (all u8; module opcode constants are u8).
// Import additions in the module's
// crate::ext_opcache_jit_ir use list: ir_const_addr,
// ir_const_i32, IR_TRUE
// (ir_CONST_ADDR; IR_NE/IR_LT/IR_LE/IR_SUB/IR_ZEXT/
// IR_INT2FP/IR_DOUBLE/IR_BOOL/IR_I32/IR_ADDR/IR_VOID/
// IR_UNUSED/IR_NULL/IR_COPY and _ir_call_1/2/3,
// _ir_if/_true/_false/_cold, _ir_end, _ir_end_list,
// _ir_merge_list, _ir_merge_n, _ir_phi_2, _ir_guard,
// _ir_guard_not, ir_const_u8/u32, ir_fold1, ir_emit2,
// ir_opt are already imported; ir_ADD_U32/ir_SUB_U32
// are binop(jit, IR_ADD/IR_SUB, IR_U32, ..),
// ir_ZEXT_U32 is ir_fold1(IR_OPT(IR_ZEXT, IR_U32)),
// ir_INT2D is ir_fold1(IR_OPT(IR_INT2FP, IR_DOUBLE)),
// ir_CMP_OP(op,..) is cmpop(jit, op, ..),
// ir_ADD_OFFSET is jit_add_offset, ir_PHI_2 is
// _ir_phi_2, ir_MERGE_WITH is merge_with,
// ir_MERGE_WITH_EMPTY_FALSE is merge_with_empty_false,
// ir_END_list/ir_MERGE_list/ir_MERGE_N are
// _ir_end_list/_ir_merge_list/_ir_merge_n).
// New extern "C" (real Zend symbols, address taken as
// IR constant; zend_is_identical also called at
// JIT-compile time on const zvals, exactly as in C):
// zend_compare(*mut zval, *mut zval) -> c_int,
// zend_is_identical(*const zval, *const zval) -> bool
// (zend_operators.h).
// New loud abort stubs via jit_deferred_abort!
// (zend_jit_helpers.c bodies land with the helpers
// chunk; builders only take their addresses):
// zend_jit_assign_const_to_typed_ref,
// zend_jit_assign_tmp_to_typed_ref,
// zend_jit_assign_var_to_typed_ref,
// zend_jit_assign_cv_to_typed_ref and the four
// _to_typed_ref2 variants.
// zend_jit_is_constant_cmp_long_long lives in
// zend_jit.c:175-247 (later chunk); translated here
// verbatim since cmp_long_long needs it at compile
// time (pure range logic, no new dependencies).
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with, merge_with_empty_false, jit_const_func
// (+IR_FASTCALL_FUNC), jit_stub_addr/jit_stub_func_addr
// (jit_stub_exception_handler_undef,
// jit_stub_assign_const/tmp/var/cv_noref/cv),
// jit_eg (+EG_UNINITIALIZED_ZVAL_OFFSET),
// jit_add_offset, jit_set_ex_opline, jit_zval_addr,
// jit_z_type_ref, jit_z_ptr_ref, jit_z_ptr,
// jit_z_type, jit_z_lval, jit_z_dval, jit_set_z_lval,
// jit_set_z_dval, jit_set_z_type_info,
// jit_set_z_type_info_ref, jit_if_z_type,
// jit_if_not_z_type, jit_if_z_type_ref,
// jit_if_typed_ref, jit_if_refcounted,
// jit_if_gc_may_not_leak, jit_guard_not_z_type,
// jit_zval_copy, jit_zval_copy_2, jit_zval_copy_const,
// jit_gc_delref, jit_zval_dtor, jit_free_op,
// jit_if_ex, jit_if_true_false_ex, jit_side_exit,
// set_stack_type, z_mode/z_reg/z_offset/z_zv/z_ssa_var,
// z_load, z_store, z_type_p, z_lval_p,
// zend_addr_mem_zval, zend_addr_ref_zval,
// ex_var_to_num, rc_may_be_1, rc_may_be_n,
// has_concrete_type, concrete_type,
// zend_jit_same_addr, zend_jit_use_reg,
// zend_jit_def_reg, zend_jit_spill_store_inv,
// zend_jit_update_regs,
// zend_jit_store_var_if_necessary(_ex),
// zend_jit_check_exception(_undef_result),
// zend_jit_zval_check_undef,
// _zend_jit_add_predecessor_ref,
// zend_jit_trace_get_exit_point (existing loud abort
// stub; assign_to_variable_call hot-trace undef path
// cannot run until the trace chunk),
// zend_jit_trace_get_exit_addr,
// zend_jit_undefined_op_helper (existing abort stub),
// gc_possible_root (existing extern), ir_refs/
// ir_refs_add, jit_globals trigger/current_frame,
// zend_jit_ctx fields ctx/ra/b/ssa/current_op_array/
// delay_var/delay_refs, zend_op fields
// opcode/op1/op2/result/op1_type/op2_type/result_type,
// zend_basic_block successors/successors_count,
// zend_ssa_range min/max.
// Evaluation order: nested builder macros follow the
// module's gcc right-to-left convention (const/func/
// stub/exit-address arguments materialised before the
// left-hand load/lval argument), as in chunks 3-5.
// Open points / preserved upstream quirks:
//   - zend_jit_simple_assign passes var_info = -1 (as
//     u32) for the res copy of a const, verbatim.
//   - zend_jit_assign_to_variable_call's unused
//     parameters keep their C __-prefixed names.
//   - zend_jit_identical's op2 IS_REG spill in the
//     non-const branch does not assign op2_addr =
//     real_addr (only the later identical-call branch
//     does); preserved verbatim.
//   - zend_jit_cmp_long_long's skip_comparison
//     parameter is unused upstream; kept.
//   - ir_refs_init alloca buffers: end/res_inputs(6)
//     are 32-byte stack buffers, end_inputs(8) 40-byte;
//     jit->delay_refs points at res_inputs only within
//     the call, as in C.
//   - offsetof(zend_reference, val) == 8 (gc header).

pub const IS_INDIRECT: u8 = 12;
pub const ZEND_IS_IDENTICAL: u8 = 16;
pub const ZEND_IS_NOT_IDENTICAL: u8 = 17;
pub const ZEND_IS_EQUAL: u8 = 18;
pub const ZEND_IS_NOT_EQUAL: u8 = 19;
pub const ZEND_IS_SMALLER: u8 = 20;
pub const ZEND_IS_SMALLER_OR_EQUAL: u8 = 21;
pub const ZEND_ASSIGN: u8 = 22;
pub const ZEND_JMPZ: u8 = 43;
pub const ZEND_JMPNZ: u8 = 44;
pub const ZEND_JMPZ_EX: u8 = 46;
pub const ZEND_JMPNZ_EX: u8 = 47;
pub const ZEND_CASE: u8 = 48;
pub const ZEND_CASE_STRICT: u8 = 196;

extern "C" {
    fn zend_compare(op1: *mut zval, op2: *mut zval) -> c_int;
    fn zend_is_identical(op1: *const zval, op2: *const zval) -> bool;
}

// zend_jit_helpers.c bodies land with the helpers
// chunk; loud abort stubs until then (round-582
// pattern), never silent no-ops. The builders below
// only take their addresses as IR constants.
jit_deferred_abort!(zend_jit_assign_const_to_typed_ref);
jit_deferred_abort!(zend_jit_assign_tmp_to_typed_ref);
jit_deferred_abort!(zend_jit_assign_var_to_typed_ref);
jit_deferred_abort!(zend_jit_assign_cv_to_typed_ref);
jit_deferred_abort!(zend_jit_assign_const_to_typed_ref2);
jit_deferred_abort!(zend_jit_assign_tmp_to_typed_ref2);
jit_deferred_abort!(zend_jit_assign_var_to_typed_ref2);
jit_deferred_abort!(zend_jit_assign_cv_to_typed_ref2);

pub unsafe fn jit_zval_deref_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    // ir_IF(ir_EQ(jit_Z_TYPE_ref(..), ir_CONST_U8(..)))
    // arguments evaluate right-to-left.
    let c = ir_const_u8(jctx(jit), IS_REFERENCE);
    let t = jit_z_type_ref(jit, ref_);
    let if_ref = _ir_if(jctx(jit), cmpop(jit, IR_EQ, t, c));
    _ir_if_true(jctx(jit), if_ref);
    let ptr = jit_z_ptr_ref(jit, ref_);
    let ref2 = jit_add_offset(jit, ptr, 8); // offsetof(zend_reference, val)
    merge_with_empty_false(jit, if_ref);
    _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_)
}

pub unsafe fn jit_zval_deref(jit: *mut zend_jit_ctx, addr: zend_jit_addr) -> zend_jit_addr {
    let ref_ = jit_zval_addr(jit, addr);
    let ref_ = jit_zval_deref_ref(jit, ref_);
    zend_addr_ref_zval(ref_)
}

pub unsafe fn jit_zval_indirect_deref_ref(jit: *mut zend_jit_ctx, ref_: ir_ref) -> ir_ref {
    let c = ir_const_u8(jctx(jit), IS_INDIRECT);
    let t = jit_z_type_ref(jit, ref_);
    let if_ref = _ir_if(jctx(jit), cmpop(jit, IR_EQ, t, c));
    _ir_if_true(jctx(jit), if_ref);
    let ref2 = jit_z_ptr_ref(jit, ref_);
    merge_with_empty_false(jit, if_ref);
    _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_)
}

pub unsafe fn jit_zval_indirect_deref(
    jit: *mut zend_jit_ctx,
    addr: zend_jit_addr,
) -> zend_jit_addr {
    let ref_ = jit_zval_addr(jit, addr);
    let ref_ = jit_zval_indirect_deref_ref(jit, ref_);
    zend_addr_ref_zval(ref_)
}

pub unsafe fn zend_jit_simple_assign(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    var_addr: zend_jit_addr,
    var_info: u32,
    var_def_info: u32,
    val_type: u8,
    mut val_addr: zend_jit_addr,
    val_info: u32,
    res_addr: zend_jit_addr,
    check_exception: bool,
) -> c_int {
    let mut end_inputs: ir_ref = IR_UNUSED;

    if z_mode(val_addr) == IS_CONST_ZVAL {
        let zv = z_zv(val_addr);

        if res_addr == 0 {
            jit_zval_copy_const(jit, var_addr, var_info, var_def_info, zv, true);
        } else {
            jit_zval_copy_const(jit, var_addr, var_info, var_def_info, zv, true);
            jit_zval_copy_const(jit, res_addr, -1i32 as u32, var_def_info, zv, true);
        }
    } else {
        if val_info & MAY_BE_UNDEF != 0 {
            let if_def = jit_if_not_z_type(jit, val_addr, IS_UNDEF);
            _ir_if_false_cold(jctx(jit), if_def);

            jit_set_z_type_info(jit, var_addr, IS_NULL as u32);
            if res_addr != 0 {
                jit_set_z_type_info(jit, res_addr, IS_NULL as u32);
            }
            jit_set_ex_opline(jit, opline);

            debug_assert!(z_mode(val_addr) == IS_MEM_ZVAL);
            // ir_CALL_1 arguments evaluate right-to-left.
            let c = ir_const_u32(jctx(jit), z_offset(val_addr));
            let func =
                jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
            let ret = _ir_call_1(jctx(jit), IR_I32 as ir_type, func, c);

            if check_exception {
                let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler_undef);
                _ir_guard(jctx(jit), ret, addr);
            }

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_true(jctx(jit), if_def);
        }
        if val_info & MAY_BE_REF != 0 {
            if val_type == IS_CV {
                let ref_ = jit_zval_addr(jit, val_addr);
                let ref_ = jit_zval_deref_ref(jit, ref_);
                val_addr = zend_addr_ref_zval(ref_);
            } else {
                let mut ref_ = jit_zval_addr(jit, val_addr);
                let type_ = jit_z_type_ref(jit, ref_);
                let c = ir_const_u8(jctx(jit), IS_REFERENCE);
                let if_ref = _ir_if(jctx(jit), cmpop(jit, IR_EQ, type_, c));

                _ir_if_true_cold(jctx(jit), if_ref);
                ref_ = jit_z_ptr_ref(jit, ref_);
                let ref2 = jit_add_offset(jit, ref_, 8); // offsetof(zend_reference, val)
                if res_addr == 0 {
                    jit_zval_copy(jit, var_addr, var_info, zend_addr_ref_zval(ref2), val_info, true);
                } else {
                    jit_zval_copy_2(
                        jit,
                        res_addr,
                        var_addr,
                        var_info,
                        zend_addr_ref_zval(ref2),
                        val_info,
                        2,
                    );
                }

                let refcount = jit_gc_delref(jit, ref_);
                let if_not_zero = _ir_if(jctx(jit), refcount);
                _ir_if_false(jctx(jit), if_not_zero);
                jit_zval_dtor(jit, ref_, val_info, opline);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_if_true(jctx(jit), if_not_zero);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);

                _ir_if_false(jctx(jit), if_ref);
            }
        }

        if res_addr == 0 {
            jit_zval_copy(jit, var_addr, var_info, val_addr, val_info, val_type == IS_CV);
        } else {
            jit_zval_copy_2(
                jit,
                res_addr,
                var_addr,
                var_info,
                val_addr,
                val_info,
                if val_type == IS_CV { 2 } else { 1 },
            );
        }
    }

    if end_inputs != 0 {
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
        _ir_merge_list(jctx(jit), end_inputs);
    }

    1
}

pub unsafe fn zend_jit_assign_to_variable_call(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    _var_use_addr: zend_jit_addr,
    var_addr: zend_jit_addr,
    _var_info: u32,
    _var_def_info: u32,
    val_type: u8,
    val_addr: zend_jit_addr,
    val_info: u32,
    _res_addr: zend_jit_addr,
    _check_exception: bool,
) -> c_int {
    let func: jit_stub_id;
    let mut undef_path: ir_ref = IR_UNUSED;

    if val_info & MAY_BE_UNDEF != 0 {
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
            let exit_point = zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
            let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

            if exit_addr.is_null() {
                return 0;
            }

            jit_guard_not_z_type(jit, val_addr, IS_UNDEF, exit_addr);
        } else {
            debug_assert!(z_mode(val_addr) == IS_MEM_ZVAL && z_reg(val_addr) == ZREG_FP);
            let t = jit_z_type(jit, val_addr);
            let if_def = _ir_if(jctx(jit), t);
            _ir_if_false_cold(jctx(jit), if_def);
            jit_set_ex_opline(jit, opline);
            // ir_CALL_1 arguments evaluate right-to-left.
            let c = ir_const_u32(jctx(jit), z_offset(val_addr));
            let f =
                jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, c);

            // ir_CALL_2 arguments evaluate right-to-left:
            // jit_EG before jit_ZVAL_ADDR before stub addr.
            let arg2 = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
            let arg1 = jit_zval_addr(jit, var_addr);
            let f = jit_stub_func_addr(jit, jit_stub_id::jit_stub_assign_const, IR_FASTCALL_FUNC);
            _ir_call_2(jctx(jit), IR_VOID as ir_type, f, arg1, arg2);

            undef_path = _ir_end(jctx(jit));
            _ir_if_true(jctx(jit), if_def);
        }
    }

    if val_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
        == 0
    {
        func = jit_stub_id::jit_stub_assign_tmp;
    } else if val_type == IS_CONST {
        func = jit_stub_id::jit_stub_assign_const;
    } else if val_type == IS_TMP_VAR {
        func = jit_stub_id::jit_stub_assign_tmp;
    } else if val_type == IS_VAR {
        if val_info & MAY_BE_REF == 0 {
            func = jit_stub_id::jit_stub_assign_tmp;
        } else {
            func = jit_stub_id::jit_stub_assign_var;
        }
    } else if val_type == IS_CV {
        if val_info & MAY_BE_REF == 0 {
            func = jit_stub_id::jit_stub_assign_cv_noref;
        } else {
            func = jit_stub_id::jit_stub_assign_cv;
        }
    } else {
        unreachable!()
    }

    if !opline.is_null() {
        jit_set_ex_opline(jit, opline);
    }

    // ir_CALL_2 arguments evaluate right-to-left.
    let arg2 = jit_zval_addr(jit, val_addr);
    let arg1 = jit_zval_addr(jit, var_addr);
    let f = jit_stub_func_addr(jit, func, IR_FASTCALL_FUNC);
    _ir_call_2(jctx(jit), IR_VOID as ir_type, f, arg1, arg2);

    if undef_path != 0 {
        merge_with(jit, undef_path);
    }

    1
}

pub unsafe fn zend_jit_assign_to_variable(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut var_use_addr: zend_jit_addr,
    mut var_addr: zend_jit_addr,
    var_info: u32,
    var_def_info: u32,
    val_type: u8,
    val_addr: zend_jit_addr,
    val_info: u32,
    mut res_addr: zend_jit_addr,
    ref_addr: zend_jit_addr,
    check_exception: bool,
) -> c_int {
    let mut if_refcounted: ir_ref = IR_UNUSED;
    let mut simple_inputs: ir_ref = IR_UNUSED;
    let mut done = false;
    let mut real_res_addr: zend_jit_addr = 0;
    // ir_refs_init(end_inputs, 6) / (res_inputs, 6):
    // alloca(ir_refs_size(6)) = 32-byte stack buffers
    let mut end_inputs_buf = [0u64; 4];
    let end_inputs = end_inputs_buf.as_mut_ptr() as *mut ir_refs;
    (*end_inputs).count = 0;
    (*end_inputs).limit = 6;
    let mut res_inputs_buf = [0u64; 4];
    let res_inputs = res_inputs_buf.as_mut_ptr() as *mut ir_refs;
    (*res_inputs).count = 0;
    (*res_inputs).limit = 6;

    if z_mode(val_addr) == IS_REG
        && (*(*jit).ra.add(z_ssa_var(val_addr) as usize)).ref_ == IR_NULL
    {
        /* Force load */
        zend_jit_use_reg(jit, val_addr);
    }

    if z_mode(var_addr) == IS_REG {
        (*jit).delay_var = z_ssa_var(var_addr) as c_int;
        (*jit).delay_refs = res_inputs;
        if z_mode(res_addr) == IS_REG {
            real_res_addr = res_addr;
            res_addr = 0;
        }
    } else if z_mode(res_addr) == IS_REG {
        (*jit).delay_var = z_ssa_var(res_addr) as c_int;
        (*jit).delay_refs = res_inputs;
    }

    if var_info & MAY_BE_REF != 0 || ref_addr != 0 {
        let mut ref_: ir_ref = 0;
        let mut if_ref: ir_ref = 0;
        let mut ref2: ir_ref;
        let arg2: ir_ref;
        let func: usize;

        if ref_addr == 0 {
            ref_ = jit_zval_addr(jit, var_use_addr);
            // jit_if_Z_TYPE_ref arguments evaluate
            // right-to-left: ir_CONST_U8 first.
            let c = ir_const_u8(jctx(jit), IS_REFERENCE);
            if_ref = jit_if_z_type_ref(jit, ref_, c);
            _ir_if_true(jctx(jit), if_ref);
            ref2 = jit_z_ptr_ref(jit, ref_);
        } else {
            ref2 = jit_zval_addr(jit, ref_addr);
        }
        let if_typed = jit_if_typed_ref(jit, ref2);
        _ir_if_true_cold(jctx(jit), if_typed);
        jit_set_ex_opline(jit, opline);
        if z_mode(val_addr) == IS_REG {
            let real_addr: zend_jit_addr;

            if (*opline).opcode == ZEND_ASSIGN_DIM || (*opline).opcode == ZEND_ASSIGN_OBJ {
                real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline.add(1)).op1.var as usize);
            } else {
                debug_assert!((*opline).opcode == ZEND_ASSIGN);
                real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize);
            }
            if zend_jit_spill_store_inv(jit, val_addr, real_addr, val_info) == 0 {
                return 0;
            }
            arg2 = jit_zval_addr(jit, real_addr);
        } else {
            arg2 = jit_zval_addr(jit, val_addr);
        }
        if res_addr == 0 {
            if val_type == IS_CONST {
                func = zend_jit_assign_const_to_typed_ref as usize;
            } else if val_type == IS_TMP_VAR {
                func = zend_jit_assign_tmp_to_typed_ref as usize;
            } else if val_type == IS_VAR {
                func = zend_jit_assign_var_to_typed_ref as usize;
            } else if val_type == IS_CV {
                func = zend_jit_assign_cv_to_typed_ref as usize;
            } else {
                unreachable!()
            }
            let f = jit_const_func(jit, func, IR_FASTCALL_FUNC);
            _ir_call_2(jctx(jit), IR_ADDR as ir_type, f, ref2, arg2);
        } else {
            if val_type == IS_CONST {
                func = zend_jit_assign_const_to_typed_ref2 as usize;
            } else if val_type == IS_TMP_VAR {
                func = zend_jit_assign_tmp_to_typed_ref2 as usize;
            } else if val_type == IS_VAR {
                func = zend_jit_assign_var_to_typed_ref2 as usize;
            } else if val_type == IS_CV {
                func = zend_jit_assign_cv_to_typed_ref2 as usize;
            } else {
                unreachable!()
            }
            // ir_CALL_3 arguments evaluate right-to-left:
            // jit_ZVAL_ADDR(res) before the const func.
            let arg3 = jit_zval_addr(jit, res_addr);
            let f = jit_const_func(jit, func, IR_FASTCALL_FUNC);
            _ir_call_3(jctx(jit), IR_ADDR as ir_type, f, ref2, arg2, arg3);
        }
        if check_exception {
            zend_jit_check_exception(jit);
        }
        ir_refs_add(end_inputs, _ir_end(jctx(jit)));

        if ref_addr == 0 {
            _ir_if_false(jctx(jit), if_ref);
            let non_ref_path = _ir_end(jctx(jit));
            _ir_if_false(jctx(jit), if_typed);
            ref2 = jit_add_offset(jit, ref2, 8); // offsetof(zend_reference, val)
            merge_with(jit, non_ref_path);
            ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
            var_addr = zend_addr_ref_zval(ref_);
            var_use_addr = var_addr;
        } else {
            _ir_if_false(jctx(jit), if_typed);
        }
    }

    if var_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE) != 0 {
        let ref_: ir_ref;
        let counter: ir_ref;

        if var_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
            if_refcounted = jit_if_refcounted(jit, var_use_addr);
            _ir_if_false(jctx(jit), if_refcounted);
            simple_inputs = _ir_end_list(jctx(jit), simple_inputs);
            _ir_if_true_cold(jctx(jit), if_refcounted);
        } else if rc_may_be_1(var_info) {
            done = true;
        }
        ref_ = jit_z_ptr(jit, var_use_addr);
        if rc_may_be_1(var_info) {
            if zend_jit_simple_assign(
                jit,
                opline,
                var_addr,
                var_info,
                var_def_info,
                val_type,
                val_addr,
                val_info,
                res_addr,
                false,
            ) == 0
            {
                return 0;
            }
            counter = jit_gc_delref(jit, ref_);

            let if_not_zero = _ir_if(jctx(jit), counter);
            _ir_if_false(jctx(jit), if_not_zero);
            jit_zval_dtor(jit, ref_, var_info, opline);
            if check_exception {
                zend_jit_check_exception(jit);
            }
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
            _ir_if_true(jctx(jit), if_not_zero);
            if rc_may_be_n(var_info) && var_info & (MAY_BE_ARRAY | MAY_BE_OBJECT) != 0 {
                let if_may_leak = jit_if_gc_may_not_leak(jit, ref_);
                _ir_if_false(jctx(jit), if_may_leak);
                if !opline.is_null() {
                    jit_set_ex_opline(jit, opline);
                }
                let f = jit_const_func(jit, gc_possible_root as usize, IR_FASTCALL_FUNC);
                _ir_call_1(jctx(jit), IR_VOID as ir_type, f, ref_);

                if z_mode(var_addr) == IS_REG || z_mode(res_addr) == IS_REG {
                    debug_assert!((*jit).delay_refs == res_inputs);
                    debug_assert!((*res_inputs).count > 0);
                    ir_refs_add(
                        res_inputs,
                        *(*res_inputs).refs.as_ptr().add(((*res_inputs).count - 1) as usize),
                    );
                }
                if check_exception && val_info & MAY_BE_UNDEF != 0 {
                    zend_jit_check_exception(jit);
                }
                ir_refs_add(end_inputs, _ir_end(jctx(jit)));
                _ir_if_true(jctx(jit), if_may_leak);
            }
            if z_mode(var_addr) == IS_REG || z_mode(res_addr) == IS_REG {
                debug_assert!((*jit).delay_refs == res_inputs);
                debug_assert!((*res_inputs).count > 0);
                ir_refs_add(
                    res_inputs,
                    *(*res_inputs).refs.as_ptr().add(((*res_inputs).count - 1) as usize),
                );
            }
            if check_exception && val_info & MAY_BE_UNDEF != 0 {
                zend_jit_check_exception(jit);
            }
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
        } else {
            /* if (RC_MAY_BE_N(var_info)) */
            jit_gc_delref(jit, ref_);
            if var_info & (MAY_BE_ARRAY | MAY_BE_OBJECT) != 0 {
                let if_may_leak = jit_if_gc_may_not_leak(jit, ref_);
                _ir_if_false(jctx(jit), if_may_leak);
                if !opline.is_null() {
                    jit_set_ex_opline(jit, opline);
                }
                let f = jit_const_func(jit, gc_possible_root as usize, IR_FASTCALL_FUNC);
                _ir_call_1(jctx(jit), IR_VOID as ir_type, f, ref_);
                simple_inputs = _ir_end_list(jctx(jit), simple_inputs);
                _ir_if_true(jctx(jit), if_may_leak);
            }
            simple_inputs = _ir_end_list(jctx(jit), simple_inputs);
        }
    }

    if simple_inputs != 0 {
        _ir_merge_list(jctx(jit), simple_inputs);
    }

    if !done {
        if zend_jit_simple_assign(
            jit,
            opline,
            var_addr,
            var_info,
            var_def_info,
            val_type,
            val_addr,
            val_info,
            res_addr,
            check_exception,
        ) == 0
        {
            return 0;
        }
        if (*end_inputs).count != 0 {
            ir_refs_add(end_inputs, _ir_end(jctx(jit)));
        }
    }

    if (*end_inputs).count != 0 {
        _ir_merge_n(
            jctx(jit),
            (*end_inputs).count as ir_ref,
            (*end_inputs).refs.as_ptr() as *mut ir_ref,
        );
    }

    if z_mode(var_addr) == IS_REG || z_mode(res_addr) == IS_REG {
        let mut phi: ir_ref;

        debug_assert!((*jit).delay_refs == res_inputs);
        debug_assert!(
            (*end_inputs).count == (*res_inputs).count
                || ((*end_inputs).count == 0 && (*res_inputs).count == 1)
        );
        (*jit).delay_var = -1;
        (*jit).delay_refs = core::ptr::null_mut();
        if (*res_inputs).count == 1 {
            phi = *(*res_inputs).refs.as_ptr();
        } else {
            /* var_def_info may be ANY (e.g. ASSIGN_DIM) so use the fact that phi inputs must be the same type,
             * and therefore use the type of the incoming values. */
            let first = *(*res_inputs).refs.as_ptr();
            let type_ = (*(*jit).ctx.ir_base.add(first as usize)).type_;
            phi = _ir_phi_n(
                jctx(jit),
                type_ as ir_type,
                (*res_inputs).count as ir_ref,
                (*res_inputs).refs.as_ptr() as *mut ir_ref,
            );
        }
        if z_mode(var_addr) == IS_REG {
            if var_info
                & (MAY_BE_REF | MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
                != 0
                || ref_addr != 0
            {
                let type_ = (*(*jit).ctx.ir_base.add(phi as usize)).type_;
                phi = ir_emit2(jctx(jit), ir_opt(IR_COPY as u32, type_ as u32), phi, 1);
            }
            zend_jit_def_reg(jit, var_addr, phi);
            if real_res_addr != 0 {
                if var_def_info & MAY_BE_LONG != 0 {
                    let v = jit_z_lval(jit, var_addr);
                    jit_set_z_lval(jit, real_res_addr, v);
                } else {
                    let v = jit_z_dval(jit, var_addr);
                    jit_set_z_dval(jit, real_res_addr, v);
                }
            }
        } else {
            zend_jit_def_reg(jit, res_addr, phi);
        }
    }

    1
}

pub unsafe fn zend_jit_qm_assign(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_def_addr: zend_jit_addr,
    res_use_info: u32,
    res_info: u32,
    res_addr: zend_jit_addr,
) -> c_int {
    if op1_addr != op1_def_addr {
        if zend_jit_update_regs(jit, (*opline).op1.var, op1_addr, op1_def_addr, op1_info) == 0 {
            return 0;
        }
        if z_mode(op1_def_addr) == IS_REG && z_mode(op1_addr) != IS_REG {
            op1_addr = op1_def_addr;
        }
    }

    if zend_jit_simple_assign(
        jit,
        opline,
        res_addr,
        res_use_info,
        res_info,
        (*opline).op1_type,
        op1_addr,
        op1_info,
        0,
        true,
    ) == 0
    {
        return 0;
    }
    if zend_jit_store_var_if_necessary(jit, (*opline).result.var as c_int, res_addr, res_info) == 0
    {
        return 0;
    }
    1
}

pub unsafe fn zend_jit_assign(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    op1_use_addr: zend_jit_addr,
    op1_def_info: u32,
    op1_addr: zend_jit_addr,
    op2_info: u32,
    mut op2_addr: zend_jit_addr,
    op2_def_addr: zend_jit_addr,
    res_info: u32,
    res_addr: zend_jit_addr,
    ref_addr: zend_jit_addr,
    may_throw: c_int,
) -> c_int {
    debug_assert!((*opline).op1_type == IS_CV);

    if op2_addr != op2_def_addr {
        if zend_jit_update_regs(jit, (*opline).op2.var, op2_addr, op2_def_addr, op2_info) == 0 {
            return 0;
        }
        if z_mode(op2_def_addr) == IS_REG && z_mode(op2_addr) != IS_REG {
            op2_addr = op2_def_addr;
        }
    }

    if z_mode(op1_addr) != IS_REG
        && z_mode(op1_use_addr) == IS_REG
        && z_load(jit, op1_use_addr) == 0
        && z_store(jit, op1_use_addr) == 0
    {
        /* Force type update */
        op1_info |= MAY_BE_UNDEF;
    }
    if zend_jit_assign_to_variable(
        jit,
        opline,
        op1_use_addr,
        op1_addr,
        op1_info,
        op1_def_info,
        (*opline).op2_type,
        op2_addr,
        op2_info,
        res_addr,
        ref_addr,
        may_throw != 0,
    ) == 0
    {
        return 0;
    }
    if z_mode(op1_addr) == IS_REG {
        if z_store(jit, op1_addr) != 0 {
            if zend_jit_store_var_if_necessary_ex(
                jit,
                (*opline).op1.var as c_int,
                op1_addr,
                op1_def_info,
                op1_use_addr,
                op1_info,
            ) == 0
            {
                return 0;
            }
        } else if op1_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE) != 0
            && z_mode(op1_use_addr) == IS_MEM_ZVAL
            && z_reg(op1_use_addr) == ZREG_FP
            && ex_var_to_num(z_offset(op1_use_addr)) < (*(*jit).current_op_array).last_var as u32
        {
            /* We have to update type of CV because it may be captured by exception backtrace or released on RETURN */
            if op1_def_info & MAY_BE_ANY == MAY_BE_LONG {
                jit_set_z_type_info(jit, op1_use_addr, IS_LONG as u32);
                if !jit_globals.current_frame.is_null() {
                    set_stack_type(
                        &raw mut (*jit_globals.current_frame).stack as *mut zend_jit_trace_stack,
                        ex_var_to_num(z_offset(op1_use_addr)),
                        IS_LONG,
                        true,
                    );
                }
            } else if op1_def_info & MAY_BE_ANY == MAY_BE_DOUBLE {
                jit_set_z_type_info(jit, op1_use_addr, IS_DOUBLE as u32);
                if !jit_globals.current_frame.is_null() {
                    set_stack_type(
                        &raw mut (*jit_globals.current_frame).stack as *mut zend_jit_trace_stack,
                        ex_var_to_num(z_offset(op1_use_addr)),
                        IS_DOUBLE,
                        true,
                    );
                }
            } else {
                unreachable!()
            }
        }
    }
    if (*opline).result_type != IS_UNUSED {
        if zend_jit_store_var_if_necessary(jit, (*opline).result.var as c_int, res_addr, res_info)
            == 0
        {
            return 0;
        }
    }

    1
}

pub unsafe fn zend_jit_cmp_op(opline: *const zend_op) -> u8 {
    match (*opline).opcode {
        ZEND_IS_EQUAL | ZEND_IS_IDENTICAL | ZEND_CASE | ZEND_CASE_STRICT => IR_EQ,
        ZEND_IS_NOT_EQUAL | ZEND_IS_NOT_IDENTICAL => IR_NE,
        ZEND_IS_SMALLER => IR_LT,
        ZEND_IS_SMALLER_OR_EQUAL => IR_LE,
        _ => unreachable!(),
    }
}

/// zend_jit_is_constant_cmp_long_long (zend_jit.c:175-247,
/// translated with this chunk; see header note).
pub unsafe fn zend_jit_is_constant_cmp_long_long(
    opline: *const zend_op,
    op1_range: *mut zend_ssa_range,
    op1_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    op2_addr: zend_jit_addr,
    result: *mut bool,
) -> c_int {
    let op1_min: zend_long;
    let op1_max: zend_long;
    let op2_min: zend_long;
    let op2_max: zend_long;

    if !op1_range.is_null() {
        op1_min = (*op1_range).min;
        op1_max = (*op1_range).max;
    } else if z_mode(op1_addr) == IS_CONST_ZVAL {
        debug_assert!(z_type_p(z_zv(op1_addr)) == IS_LONG);
        op1_min = z_lval_p(z_zv(op1_addr));
        op1_max = op1_min;
    } else {
        return 0;
    }

    if !op2_range.is_null() {
        op2_min = (*op2_range).min;
        op2_max = (*op2_range).max;
    } else if z_mode(op2_addr) == IS_CONST_ZVAL {
        debug_assert!(z_type_p(z_zv(op2_addr)) == IS_LONG);
        op2_min = z_lval_p(z_zv(op2_addr));
        op2_max = op2_min;
    } else {
        return 0;
    }

    match (*opline).opcode {
        ZEND_IS_EQUAL | ZEND_IS_IDENTICAL | ZEND_CASE | ZEND_CASE_STRICT => {
            if op1_min == op1_max && op2_min == op2_max && op1_min == op2_min {
                *result = true;
                return 1;
            } else if op1_max < op2_min || op1_min > op2_max {
                *result = false;
                return 1;
            }
            0
        }
        ZEND_IS_NOT_EQUAL | ZEND_IS_NOT_IDENTICAL => {
            if op1_min == op1_max && op2_min == op2_max && op1_min == op2_min {
                *result = false;
                return 1;
            } else if op1_max < op2_min || op1_min > op2_max {
                *result = true;
                return 1;
            }
            0
        }
        ZEND_IS_SMALLER => {
            if op1_max < op2_min {
                *result = true;
                return 1;
            } else if op1_min >= op2_max {
                *result = false;
                return 1;
            }
            0
        }
        ZEND_IS_SMALLER_OR_EQUAL => {
            if op1_max <= op2_min {
                *result = true;
                return 1;
            } else if op1_min > op2_max {
                *result = false;
                return 1;
            }
            0
        }
        _ => unreachable!(),
    }
}

// jit_set_Z_TYPE_INFO_ref(jit, jit_ZVAL_ADDR(jit, res),
//   ir_ADD_U32(ir_ZEXT_U32(ref), ir_CONST_U32(IS_FALSE)))
// with gcc right-to-left argument evaluation.
unsafe fn jit_set_bool_result(jit: *mut zend_jit_ctx, res_addr: zend_jit_addr, ref_: ir_ref) {
    let c = ir_const_u32(jctx(jit), IS_FALSE as u32);
    let zext = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
    let v = binop(jit, IR_ADD, IR_U32, zext, c);
    let dst = jit_zval_addr(jit, res_addr);
    jit_set_z_type_info_ref(jit, dst, v);
}

pub unsafe fn zend_jit_cmp_long_long(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_range: *mut zend_ssa_range,
    op1_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
    _skip_comparison: bool,
) -> ir_ref {
    let ref_: ir_ref;
    let mut result = false;

    if zend_jit_is_constant_cmp_long_long(
        opline,
        op1_range,
        op1_addr,
        op2_range,
        op2_addr,
        &mut result,
    ) != 0
    {
        if smart_branch_opcode == 0
            || smart_branch_opcode == ZEND_JMPZ_EX
            || smart_branch_opcode == ZEND_JMPNZ_EX
        {
            jit_set_z_type_info(
                jit,
                res_addr,
                if result { IS_TRUE } else { IS_FALSE } as u32,
            );
        }
        if smart_branch_opcode != 0 && exit_addr.is_null() {
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                return jit_if_ex(
                    jit,
                    IR_FALSE as ir_ref,
                    if result { target_label } else { target_label2 } as ir_ref,
                );
            } else if smart_branch_opcode == ZEND_JMPNZ || smart_branch_opcode == ZEND_JMPNZ_EX {
                return jit_if_ex(
                    jit,
                    IR_TRUE as ir_ref,
                    if result { target_label } else { target_label2 } as ir_ref,
                );
            } else {
                unreachable!()
            }
        }
        if (*opline).opcode != ZEND_IS_IDENTICAL
            && (*opline).opcode != ZEND_IS_NOT_IDENTICAL
            && (*opline).opcode != ZEND_CASE_STRICT
        {
            return _ir_end(jctx(jit));
        } else {
            return IR_NULL; /* success */
        }
    }

    // ir_CMP_OP arguments evaluate right-to-left.
    let v2 = jit_z_lval(jit, op2_addr);
    let v1 = jit_z_lval(jit, op1_addr);
    ref_ = cmpop(jit, zend_jit_cmp_op(opline), v1, v2);

    if smart_branch_opcode == 0
        || smart_branch_opcode == ZEND_JMPNZ_EX
        || smart_branch_opcode == ZEND_JMPZ_EX
    {
        jit_set_bool_result(jit, res_addr, ref_);
    }
    if !exit_addr.is_null() {
        // ir_GUARD(_NOT) arguments evaluate right-to-left:
        // ir_CONST_ADDR before the condition is used.
        let addr = jit_const_addr(jit, exit_addr as usize);
        if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
            if (*opline).opcode != ZEND_IS_NOT_IDENTICAL {
                _ir_guard(jctx(jit), ref_, addr);
            } else {
                _ir_guard_not(jctx(jit), ref_, addr);
            }
        } else {
            if (*opline).opcode != ZEND_IS_NOT_IDENTICAL {
                _ir_guard_not(jctx(jit), ref_, addr);
            } else {
                _ir_guard(jctx(jit), ref_, addr);
            }
        }
    } else if smart_branch_opcode != 0 {
        return jit_if_ex(
            jit,
            ref_,
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                target_label2
            } else {
                target_label
            } as ir_ref,
        );
    }

    if (*opline).opcode != ZEND_IS_IDENTICAL
        && (*opline).opcode != ZEND_IS_NOT_IDENTICAL
        && (*opline).opcode != ZEND_CASE_STRICT
    {
        _ir_end(jctx(jit))
    } else {
        IR_NULL /* success */
    }
}

pub unsafe fn zend_jit_cmp_long_double(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> ir_ref {
    // ir_CMP_OP arguments evaluate right-to-left.
    let v2 = jit_z_dval(jit, op2_addr);
    let v1 = jit_z_lval(jit, op1_addr);
    let v1 = ir_fold1(jctx(jit), ir_opt(IR_INT2FP as u32, IR_DOUBLE as u32), v1);
    let ref_ = cmpop(jit, zend_jit_cmp_op(opline), v1, v2);

    if smart_branch_opcode == 0
        || smart_branch_opcode == ZEND_JMPNZ_EX
        || smart_branch_opcode == ZEND_JMPZ_EX
    {
        jit_set_bool_result(jit, res_addr, ref_);
    }
    if !exit_addr.is_null() {
        let addr = jit_const_addr(jit, exit_addr as usize);
        if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
            _ir_guard(jctx(jit), ref_, addr);
        } else {
            _ir_guard_not(jctx(jit), ref_, addr);
        }
    } else if smart_branch_opcode != 0 {
        return jit_if_ex(
            jit,
            ref_,
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                target_label2
            } else {
                target_label
            } as ir_ref,
        );
    }
    _ir_end(jctx(jit))
}

pub unsafe fn zend_jit_cmp_double_long(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> ir_ref {
    let v2 = jit_z_lval(jit, op2_addr);
    let v2 = ir_fold1(jctx(jit), ir_opt(IR_INT2FP as u32, IR_DOUBLE as u32), v2);
    let v1 = jit_z_dval(jit, op1_addr);
    let ref_ = cmpop(jit, zend_jit_cmp_op(opline), v1, v2);

    if smart_branch_opcode == 0
        || smart_branch_opcode == ZEND_JMPNZ_EX
        || smart_branch_opcode == ZEND_JMPZ_EX
    {
        jit_set_bool_result(jit, res_addr, ref_);
    }
    if !exit_addr.is_null() {
        let addr = jit_const_addr(jit, exit_addr as usize);
        if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
            _ir_guard(jctx(jit), ref_, addr);
        } else {
            _ir_guard_not(jctx(jit), ref_, addr);
        }
    } else if smart_branch_opcode != 0 {
        return jit_if_ex(
            jit,
            ref_,
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                target_label2
            } else {
                target_label
            } as ir_ref,
        );
    }
    _ir_end(jctx(jit))
}

pub unsafe fn zend_jit_cmp_double_double(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_addr: zend_jit_addr,
    op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> ir_ref {
    let v2 = jit_z_dval(jit, op2_addr);
    let v1 = jit_z_dval(jit, op1_addr);
    let ref_ = cmpop(jit, zend_jit_cmp_op(opline), v1, v2);

    if smart_branch_opcode == 0
        || smart_branch_opcode == ZEND_JMPNZ_EX
        || smart_branch_opcode == ZEND_JMPZ_EX
    {
        jit_set_bool_result(jit, res_addr, ref_);
    }
    if !exit_addr.is_null() {
        let addr = jit_const_addr(jit, exit_addr as usize);
        if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
            if (*opline).opcode != ZEND_IS_NOT_IDENTICAL {
                _ir_guard(jctx(jit), ref_, addr);
            } else {
                _ir_guard_not(jctx(jit), ref_, addr);
            }
        } else {
            if (*opline).opcode != ZEND_IS_NOT_IDENTICAL {
                _ir_guard_not(jctx(jit), ref_, addr);
            } else {
                _ir_guard(jctx(jit), ref_, addr);
            }
        }
    } else if smart_branch_opcode != 0 {
        return jit_if_ex(
            jit,
            ref_,
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                target_label2
            } else {
                target_label
            } as ir_ref,
        );
    }
    if (*opline).opcode != ZEND_IS_IDENTICAL
        && (*opline).opcode != ZEND_IS_NOT_IDENTICAL
        && (*opline).opcode != ZEND_CASE_STRICT
    {
        _ir_end(jctx(jit))
    } else {
        IR_NULL /* success */
    }
}

pub unsafe fn zend_jit_cmp_slow(
    jit: *mut zend_jit_ctx,
    ref_: ir_ref,
    opline: *const zend_op,
    res_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> ir_ref {
    // ir_CMP_OP arguments evaluate right-to-left:
    // ir_CONST_I32(0) before ref is used.
    let c = ir_const_i32(jctx(jit), 0);
    let ref_ = cmpop(jit, zend_jit_cmp_op(opline), ref_, c);

    if smart_branch_opcode == 0
        || smart_branch_opcode == ZEND_JMPNZ_EX
        || smart_branch_opcode == ZEND_JMPZ_EX
    {
        jit_set_bool_result(jit, res_addr, ref_);
    }
    if !exit_addr.is_null() {
        let addr = jit_const_addr(jit, exit_addr as usize);
        if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
            _ir_guard(jctx(jit), ref_, addr);
        } else {
            _ir_guard_not(jctx(jit), ref_, addr);
        }
    } else if smart_branch_opcode != 0 {
        return jit_if_ex(
            jit,
            ref_,
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                target_label2
            } else {
                target_label
            } as ir_ref,
        );
    }

    _ir_end(jctx(jit))
}

pub unsafe fn zend_jit_cmp(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_range: *mut zend_ssa_range,
    mut op1_addr: zend_jit_addr,
    op2_info: u32,
    op2_range: *mut zend_ssa_range,
    mut op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    may_throw: c_int,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
    skip_comparison: bool,
) -> c_int {
    let mut ref_: ir_ref;
    let mut if_op1_long: ir_ref = IR_UNUSED;
    let mut if_op1_double: ir_ref = IR_UNUSED;
    let mut if_op2_double: ir_ref = IR_UNUSED;
    let mut if_op1_long_op2_long: ir_ref = IR_UNUSED;
    let mut if_op1_long_op2_double: ir_ref = IR_UNUSED;
    let mut if_op1_double_op2_double: ir_ref = IR_UNUSED;
    let mut if_op1_double_op2_long: ir_ref = IR_UNUSED;
    let mut slow_inputs: ir_ref = IR_UNUSED;
    let same_ops = zend_jit_same_addr(op1_addr, op2_addr);
    let has_slow = op1_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
        && op2_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
        && (op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0
            || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0);
    // ir_refs_init(end_inputs, 8): alloca 40-byte buffer
    let mut end_inputs_buf = [0u64; 5];
    let end_inputs = end_inputs_buf.as_mut_ptr() as *mut ir_refs;
    (*end_inputs).count = 0;
    (*end_inputs).limit = 8;

    if z_mode(op1_addr) == IS_REG {
        if !has_concrete_type(op2_info & MAY_BE_ANY)
            && (*(*jit).ra.add(z_ssa_var(op1_addr) as usize)).ref_ == IR_NULL
        {
            /* Force load */
            zend_jit_use_reg(jit, op1_addr);
        }
    } else if z_mode(op2_addr) == IS_REG {
        if !has_concrete_type(op1_info & MAY_BE_ANY)
            && (*(*jit).ra.add(z_ssa_var(op2_addr) as usize)).ref_ == IR_NULL
        {
            /* Force load */
            zend_jit_use_reg(jit, op2_addr);
        }
    }

    if op1_info & MAY_BE_LONG != 0 && op2_info & MAY_BE_LONG != 0 {
        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0 {
            if_op1_long = jit_if_z_type(jit, op1_addr, IS_LONG);
            _ir_if_true(jctx(jit), if_op1_long);
        }
        if !same_ops && op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0 {
            if_op1_long_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
            _ir_if_false_cold(jctx(jit), if_op1_long_op2_long);
            if op2_info & MAY_BE_DOUBLE != 0 {
                if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0 {
                    if_op1_long_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
                    _ir_if_false_cold(jctx(jit), if_op1_long_op2_double);
                    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                    _ir_if_true(jctx(jit), if_op1_long_op2_double);
                }
                ref_ = zend_jit_cmp_long_double(
                    jit,
                    opline,
                    op1_addr,
                    op2_addr,
                    res_addr,
                    smart_branch_opcode,
                    target_label,
                    target_label2,
                    exit_addr,
                );
                if ref_ == 0 {
                    return 0;
                }
                ir_refs_add(end_inputs, ref_);
            } else {
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            }
            _ir_if_true(jctx(jit), if_op1_long_op2_long);
        }
        ref_ = zend_jit_cmp_long_long(
            jit,
            opline,
            op1_range,
            op1_addr,
            op2_range,
            op2_addr,
            res_addr,
            smart_branch_opcode,
            target_label,
            target_label2,
            exit_addr,
            skip_comparison,
        );
        if ref_ == 0 {
            return 0;
        }
        ir_refs_add(end_inputs, ref_);

        if if_op1_long != 0 {
            _ir_if_false_cold(jctx(jit), if_op1_long);
        }
        if op1_info & MAY_BE_DOUBLE != 0 {
            if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0 {
                if_op1_double = jit_if_z_type(jit, op1_addr, IS_DOUBLE);
                _ir_if_false_cold(jctx(jit), if_op1_double);
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                _ir_if_true(jctx(jit), if_op1_double);
            }
            if op2_info & MAY_BE_DOUBLE != 0 {
                if !same_ops && op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) != 0 {
                    if_op1_double_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
                    _ir_if_true(jctx(jit), if_op1_double_op2_double);
                }
                ref_ = zend_jit_cmp_double_double(
                    jit,
                    opline,
                    op1_addr,
                    op2_addr,
                    res_addr,
                    smart_branch_opcode,
                    target_label,
                    target_label2,
                    exit_addr,
                );
                if ref_ == 0 {
                    return 0;
                }
                ir_refs_add(end_inputs, ref_);
                if if_op1_double_op2_double != 0 {
                    _ir_if_false_cold(jctx(jit), if_op1_double_op2_double);
                }
            }
            if !same_ops {
                if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0 {
                    if_op1_double_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
                    _ir_if_false_cold(jctx(jit), if_op1_double_op2_long);
                    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                    _ir_if_true(jctx(jit), if_op1_double_op2_long);
                }
                ref_ = zend_jit_cmp_double_long(
                    jit,
                    opline,
                    op1_addr,
                    op2_addr,
                    res_addr,
                    smart_branch_opcode,
                    target_label,
                    target_label2,
                    exit_addr,
                );
                if ref_ == 0 {
                    return 0;
                }
                ir_refs_add(end_inputs, ref_);
            } else if if_op1_double_op2_double != 0 {
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            }
        } else if if_op1_long != 0 {
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    } else if op1_info & MAY_BE_DOUBLE != 0
        && op1_info & MAY_BE_LONG == 0
        && op2_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
    {
        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) != 0 {
            if_op1_double = jit_if_z_type(jit, op1_addr, IS_DOUBLE);
            _ir_if_false_cold(jctx(jit), if_op1_double);
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            _ir_if_true(jctx(jit), if_op1_double);
        }
        if op2_info & MAY_BE_DOUBLE != 0 {
            if !same_ops && op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) != 0 {
                if_op1_double_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
                _ir_if_true(jctx(jit), if_op1_double_op2_double);
            }
            ref_ = zend_jit_cmp_double_double(
                jit,
                opline,
                op1_addr,
                op2_addr,
                res_addr,
                smart_branch_opcode,
                target_label,
                target_label2,
                exit_addr,
            );
            if ref_ == 0 {
                return 0;
            }
            ir_refs_add(end_inputs, ref_);
            if if_op1_double_op2_double != 0 {
                _ir_if_false_cold(jctx(jit), if_op1_double_op2_double);
            }
        }
        if !same_ops && op2_info & MAY_BE_LONG != 0 {
            if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_DOUBLE | MAY_BE_LONG)) != 0 {
                if_op1_double_op2_long = jit_if_z_type(jit, op2_addr, IS_LONG);
                _ir_if_false_cold(jctx(jit), if_op1_double_op2_long);
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                _ir_if_true(jctx(jit), if_op1_double_op2_long);
            }
            ref_ = zend_jit_cmp_double_long(
                jit,
                opline,
                op1_addr,
                op2_addr,
                res_addr,
                smart_branch_opcode,
                target_label,
                target_label2,
                exit_addr,
            );
            if ref_ == 0 {
                return 0;
            }
            ir_refs_add(end_inputs, ref_);
        } else if if_op1_double_op2_double != 0 {
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    } else if op2_info & MAY_BE_DOUBLE != 0
        && op2_info & MAY_BE_LONG == 0
        && op1_info & (MAY_BE_LONG | MAY_BE_DOUBLE) != 0
    {
        if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) != 0 {
            if_op2_double = jit_if_z_type(jit, op2_addr, IS_DOUBLE);
            _ir_if_false_cold(jctx(jit), if_op2_double);
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
            _ir_if_true(jctx(jit), if_op2_double);
        }
        if op1_info & MAY_BE_DOUBLE != 0 {
            if !same_ops && op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_DOUBLE) != 0 {
                if_op1_double_op2_double = jit_if_z_type(jit, op1_addr, IS_DOUBLE);
                _ir_if_true(jctx(jit), if_op1_double_op2_double);
            }
            ref_ = zend_jit_cmp_double_double(
                jit,
                opline,
                op1_addr,
                op2_addr,
                res_addr,
                smart_branch_opcode,
                target_label,
                target_label2,
                exit_addr,
            );
            if ref_ == 0 {
                return 0;
            }
            ir_refs_add(end_inputs, ref_);
            if if_op1_double_op2_double != 0 {
                _ir_if_false_cold(jctx(jit), if_op1_double_op2_double);
            }
        }
        if !same_ops && op1_info & MAY_BE_LONG != 0 {
            if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_DOUBLE | MAY_BE_LONG)) != 0 {
                if_op1_long_op2_double = jit_if_z_type(jit, op1_addr, IS_LONG);
                _ir_if_false_cold(jctx(jit), if_op1_long_op2_double);
                slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
                _ir_if_true(jctx(jit), if_op1_long_op2_double);
            }
            ref_ = zend_jit_cmp_long_double(
                jit,
                opline,
                op1_addr,
                op2_addr,
                res_addr,
                smart_branch_opcode,
                target_label,
                target_label2,
                exit_addr,
            );
            if ref_ == 0 {
                return 0;
            }
            ir_refs_add(end_inputs, ref_);
        } else if if_op1_double_op2_double != 0 {
            slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
        }
    }

    if has_slow
        || op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0
        || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_DOUBLE)) != 0
    {
        let mut op1: ir_ref;
        let mut op2: ir_ref;

        if slow_inputs != 0 {
            _ir_merge_list(jctx(jit), slow_inputs);
        }
        jit_set_ex_opline(jit, opline);

        if z_mode(op1_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize);
            if zend_jit_spill_store_inv(jit, op1_addr, real_addr, op1_info) == 0 {
                return 0;
            }
            op1_addr = real_addr;
        }
        if z_mode(op2_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize);
            if zend_jit_spill_store_inv(jit, op2_addr, real_addr, op2_info) == 0 {
                return 0;
            }
            op2_addr = real_addr;
        }

        op1 = jit_zval_addr(jit, op1_addr);
        if (*opline).op1_type == IS_CV && op1_info & MAY_BE_UNDEF != 0 {
            op1 = zend_jit_zval_check_undef(jit, op1, (*opline).op1.var, core::ptr::null(), false);
        }
        op2 = jit_zval_addr(jit, op2_addr);
        if (*opline).op2_type == IS_CV && op2_info & MAY_BE_UNDEF != 0 {
            op2 = zend_jit_zval_check_undef(jit, op2, (*opline).op2.var, core::ptr::null(), false);
        }
        // ir_CALL_2 arguments evaluate right-to-left.
        let f = jit_const_func(jit, zend_compare as usize, IR_FASTCALL_FUNC);
        ref_ = _ir_call_2(jctx(jit), IR_I32 as ir_type, f, op1, op2);
        if (*opline).opcode != ZEND_CASE {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, core::ptr::null());
        }
        jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, core::ptr::null());
        if may_throw != 0 {
            zend_jit_check_exception_undef_result(jit, opline);
        }

        ref_ = zend_jit_cmp_slow(
            jit,
            ref_,
            opline,
            res_addr,
            smart_branch_opcode,
            target_label,
            target_label2,
            exit_addr,
        );
        if ref_ == 0 {
            return 0;
        }
        ir_refs_add(end_inputs, ref_);
    }

    if (*end_inputs).count != 0 {
        let mut n = (*end_inputs).count;

        if smart_branch_opcode != 0 && exit_addr.is_null() {
            let label = if smart_branch_opcode == ZEND_JMPZ
                || smart_branch_opcode == ZEND_JMPZ_EX
            {
                target_label2
            } else {
                target_label
            };
            let label2 = if smart_branch_opcode == ZEND_JMPZ
                || smart_branch_opcode == ZEND_JMPZ_EX
            {
                target_label
            } else {
                target_label2
            };

            debug_assert!((*jit).b >= 0);
            let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);
            debug_assert!((*bb).successors_count == 2);

            if *(*bb).successors == *(*bb).successors.add(1) {
                let mut merge_inputs: ir_ref = IR_UNUSED;

                while n != 0 {
                    n -= 1;
                    _ir_if_true(
                        jctx(jit),
                        *(*end_inputs).refs.as_ptr().add(n as usize),
                    );
                    merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
                    _ir_if_false(
                        jctx(jit),
                        *(*end_inputs).refs.as_ptr().add(n as usize),
                    );
                    merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
                }
                _ir_merge_list(jctx(jit), merge_inputs);
                _zend_jit_add_predecessor_ref(jit, label as c_int, (*jit).b, _ir_end(jctx(jit)));
            } else if n == 1 {
                ref_ = *(*end_inputs).refs.as_ptr();
                _zend_jit_add_predecessor_ref(jit, *(*bb).successors, (*jit).b, ref_);
                _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(1), (*jit).b, ref_);
            } else {
                let mut true_inputs: ir_ref = IR_UNUSED;
                let mut false_inputs: ir_ref = IR_UNUSED;

                while n != 0 {
                    n -= 1;
                    jit_if_true_false_ex(
                        jit,
                        *(*end_inputs).refs.as_ptr().add(n as usize),
                        label as ir_ref,
                    );
                    true_inputs = _ir_end_list(jctx(jit), true_inputs);
                    jit_if_true_false_ex(
                        jit,
                        *(*end_inputs).refs.as_ptr().add(n as usize),
                        label2 as ir_ref,
                    );
                    false_inputs = _ir_end_list(jctx(jit), false_inputs);
                }
                _ir_merge_list(jctx(jit), true_inputs);
                _zend_jit_add_predecessor_ref(jit, label as c_int, (*jit).b, _ir_end(jctx(jit)));
                _ir_merge_list(jctx(jit), false_inputs);
                _zend_jit_add_predecessor_ref(jit, label2 as c_int, (*jit).b, _ir_end(jctx(jit)));
            }
            (*jit).b = -1;
        } else {
            _ir_merge_n(
                jctx(jit),
                n as ir_ref,
                (*end_inputs).refs.as_ptr() as *mut ir_ref,
            );
        }
    } else if smart_branch_opcode != 0 && exit_addr.is_null() {
        /* dead code */
        _zend_jit_add_predecessor_ref(jit, target_label as c_int, (*jit).b, _ir_end(jctx(jit)));
        (*jit).b = -1;
    }

    1
}

pub unsafe fn zend_jit_identical(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    op1_range: *mut zend_ssa_range,
    mut op1_addr: zend_jit_addr,
    mut op2_info: u32,
    op2_range: *mut zend_ssa_range,
    mut op2_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    may_throw: c_int,
    smart_branch_opcode: u8,
    mut target_label: u32,
    mut target_label2: u32,
    exit_addr: *const c_void,
    skip_comparison: bool,
) -> c_int {
    let mut always_false = false;
    let mut always_true = false;
    let mut ref_: ir_ref = IR_UNUSED;

    if (*opline).op1_type == IS_CV && op1_info & MAY_BE_UNDEF != 0 {
        let op1 = jit_zval_addr(jit, op1_addr);
        let op1 = zend_jit_zval_check_undef(jit, op1, (*opline).op1.var, opline, false);
        op1_info |= MAY_BE_NULL;
        op1_addr = zend_addr_ref_zval(op1);
    }
    if (*opline).op2_type == IS_CV && op2_info & MAY_BE_UNDEF != 0 {
        let op2 = jit_zval_addr(jit, op2_addr);
        let op2 = zend_jit_zval_check_undef(jit, op2, (*opline).op2.var, opline, false);
        op2_info |= MAY_BE_NULL;
        op2_addr = zend_addr_ref_zval(op2);
    }

    if op1_info & op2_info & MAY_BE_ANY == 0 {
        always_false = true;
    } else if has_concrete_type(op1_info)
        && has_concrete_type(op2_info)
        && concrete_type(op1_info) == concrete_type(op2_info)
        && concrete_type(op1_info) <= IS_TRUE as u32
    {
        always_true = true;
    } else if z_mode(op1_addr) == IS_CONST_ZVAL && z_mode(op2_addr) == IS_CONST_ZVAL {
        if zend_is_identical(z_zv(op1_addr), z_zv(op2_addr)) {
            always_true = true;
        } else {
            always_false = true;
        }
    }

    if always_true {
        if (*opline).opcode != ZEND_CASE_STRICT {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
        }
        jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);
        if smart_branch_opcode == 0
            || smart_branch_opcode == ZEND_JMPZ_EX
            || smart_branch_opcode == ZEND_JMPNZ_EX
        {
            jit_set_z_type_info(
                jit,
                res_addr,
                if (*opline).opcode != ZEND_IS_NOT_IDENTICAL {
                    IS_TRUE
                } else {
                    IS_FALSE
                } as u32,
            );
        }
        if may_throw != 0 {
            zend_jit_check_exception(jit);
        }
        if !exit_addr.is_null() {
            if smart_branch_opcode == ZEND_JMPNZ || smart_branch_opcode == ZEND_JMPNZ_EX {
                // jit_SIDE_EXIT arguments evaluate
                // right-to-left: ir_CONST_ADDR first.
                let addr = jit_const_addr(jit, exit_addr as usize);
                jit_side_exit(jit, addr);
            }
        } else if smart_branch_opcode != 0 {
            let label: u32;

            if (*opline).opcode == ZEND_IS_NOT_IDENTICAL {
                label = if smart_branch_opcode == ZEND_JMPZ
                    || smart_branch_opcode == ZEND_JMPZ_EX
                {
                    target_label
                } else {
                    target_label2
                };
            } else {
                label = if smart_branch_opcode == ZEND_JMPZ
                    || smart_branch_opcode == ZEND_JMPZ_EX
                {
                    target_label2
                } else {
                    target_label
                };
            }
            _zend_jit_add_predecessor_ref(jit, label as c_int, (*jit).b, _ir_end(jctx(jit)));
            (*jit).b = -1;
        }
        return 1;
    } else if always_false {
        if (*opline).opcode != ZEND_CASE_STRICT {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
        }
        jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);
        if smart_branch_opcode == 0
            || smart_branch_opcode == ZEND_JMPZ_EX
            || smart_branch_opcode == ZEND_JMPNZ_EX
        {
            jit_set_z_type_info(
                jit,
                res_addr,
                if (*opline).opcode != ZEND_IS_NOT_IDENTICAL {
                    IS_FALSE
                } else {
                    IS_TRUE
                } as u32,
            );
        }
        if may_throw != 0 {
            zend_jit_check_exception(jit);
        }
        if !exit_addr.is_null() {
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                let addr = jit_const_addr(jit, exit_addr as usize);
                jit_side_exit(jit, addr);
            }
        } else if smart_branch_opcode != 0 {
            let label: u32;

            if (*opline).opcode == ZEND_IS_NOT_IDENTICAL {
                label = if smart_branch_opcode == ZEND_JMPZ
                    || smart_branch_opcode == ZEND_JMPZ_EX
                {
                    target_label2
                } else {
                    target_label
                };
            } else {
                label = if smart_branch_opcode == ZEND_JMPZ
                    || smart_branch_opcode == ZEND_JMPZ_EX
                {
                    target_label
                } else {
                    target_label2
                };
            }
            _zend_jit_add_predecessor_ref(jit, label as c_int, (*jit).b, _ir_end(jctx(jit)));
            (*jit).b = -1;
        }
        return 1;
    }

    if (*opline).op1_type & (IS_CV | IS_VAR) != 0 && op1_info & MAY_BE_REF != 0 {
        ref_ = jit_zval_addr(jit, op1_addr);
        ref_ = jit_zval_deref_ref(jit, ref_);
        op1_addr = zend_addr_ref_zval(ref_);
    }
    if (*opline).op2_type & (IS_CV | IS_VAR) != 0 && op2_info & MAY_BE_REF != 0 {
        ref_ = jit_zval_addr(jit, op2_addr);
        ref_ = jit_zval_deref_ref(jit, ref_);
        op2_addr = zend_addr_ref_zval(ref_);
    }

    if op1_info & (MAY_BE_REF | MAY_BE_ANY | MAY_BE_UNDEF) == MAY_BE_LONG
        && op2_info & (MAY_BE_REF | MAY_BE_ANY | MAY_BE_UNDEF) == MAY_BE_LONG
    {
        ref_ = zend_jit_cmp_long_long(
            jit,
            opline,
            op1_range,
            op1_addr,
            op2_range,
            op2_addr,
            res_addr,
            smart_branch_opcode,
            target_label,
            target_label2,
            exit_addr,
            skip_comparison,
        );
        if ref_ == 0 {
            return 0;
        }
    } else if op1_info & (MAY_BE_REF | MAY_BE_ANY | MAY_BE_UNDEF) == MAY_BE_DOUBLE
        && op2_info & (MAY_BE_REF | MAY_BE_ANY | MAY_BE_UNDEF) == MAY_BE_DOUBLE
    {
        ref_ = zend_jit_cmp_double_double(
            jit,
            opline,
            op1_addr,
            op2_addr,
            res_addr,
            smart_branch_opcode,
            target_label,
            target_label2,
            exit_addr,
        );
        if ref_ == 0 {
            return 0;
        }
    } else {
        if (*opline).op1_type != IS_CONST && z_mode(op1_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize);
            if zend_jit_spill_store_inv(jit, op1_addr, real_addr, op1_info) == 0 {
                return 0;
            }
            op1_addr = real_addr;
        }
        if (*opline).op2_type != IS_CONST && z_mode(op2_addr) == IS_REG {
            let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize);
            if zend_jit_spill_store_inv(jit, op2_addr, real_addr, op2_info) == 0 {
                return 0;
            }
            // Upstream does not assign op2_addr here
            // (only in the identical-call branch below);
            // preserved verbatim.
        }

        if z_mode(op1_addr) == IS_CONST_ZVAL && z_type_p(z_zv(op1_addr)) <= IS_TRUE {
            let val = z_zv(op1_addr);

            // ir_EQ arguments evaluate right-to-left.
            let c = ir_const_u8(jctx(jit), z_type_p(val));
            let t = jit_z_type(jit, op2_addr);
            ref_ = cmpop(jit, IR_EQ, t, c);
        } else if z_mode(op2_addr) == IS_CONST_ZVAL && z_type_p(z_zv(op2_addr)) <= IS_TRUE {
            let val = z_zv(op2_addr);

            let c = ir_const_u8(jctx(jit), z_type_p(val));
            let t = jit_z_type(jit, op1_addr);
            ref_ = cmpop(jit, IR_EQ, t, c);
        } else {
            if z_mode(op1_addr) == IS_REG {
                let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize);
                if zend_jit_spill_store_inv(jit, op1_addr, real_addr, op1_info) == 0 {
                    return 0;
                }
                op1_addr = real_addr;
            }
            if z_mode(op2_addr) == IS_REG {
                let real_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize);
                if zend_jit_spill_store_inv(jit, op2_addr, real_addr, op2_info) == 0 {
                    return 0;
                }
                op2_addr = real_addr;
            }
            if may_throw != 0 {
                jit_set_ex_opline(jit, opline);
            }

            // ir_CALL_2 arguments evaluate right-to-left.
            let arg2 = jit_zval_addr(jit, op2_addr);
            let arg1 = jit_zval_addr(jit, op1_addr);
            let f = jit_const_func(jit, zend_is_identical as usize, IR_FASTCALL_FUNC);
            ref_ = _ir_call_2(jctx(jit), IR_BOOL as ir_type, f, arg1, arg2);
        }

        if smart_branch_opcode == 0
            || smart_branch_opcode == ZEND_JMPNZ_EX
            || smart_branch_opcode == ZEND_JMPZ_EX
        {
            if (*opline).opcode == ZEND_IS_NOT_IDENTICAL {
                // ir_SUB_U32(ir_CONST_U32(IS_TRUE),
                //   ir_ZEXT_U32(ref)) right-to-left.
                let zext = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
                let c = ir_const_u32(jctx(jit), IS_TRUE as u32);
                let v = binop(jit, IR_SUB, IR_U32, c, zext);
                let dst = jit_zval_addr(jit, res_addr);
                jit_set_z_type_info_ref(jit, dst, v);
            } else {
                jit_set_bool_result(jit, res_addr, ref_);
            }
        }
        if (*opline).opcode != ZEND_CASE_STRICT {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, core::ptr::null());
        }
        jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, core::ptr::null());
        if may_throw != 0 {
            zend_jit_check_exception_undef_result(jit, opline);
        }
        if !exit_addr.is_null() {
            let addr = jit_const_addr(jit, exit_addr as usize);
            if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                _ir_guard(jctx(jit), ref_, addr);
            } else {
                _ir_guard_not(jctx(jit), ref_, addr);
            }
        } else if smart_branch_opcode != 0 {
            if (*opline).opcode == ZEND_IS_NOT_IDENTICAL {
                /* swap labels */
                core::mem::swap(&mut target_label, &mut target_label2);
            }
            ref_ = jit_if_ex(
                jit,
                ref_,
                if smart_branch_opcode == ZEND_JMPZ || smart_branch_opcode == ZEND_JMPZ_EX {
                    target_label2
                } else {
                    target_label
                } as ir_ref,
            );
        }
    }

    if smart_branch_opcode != 0 && exit_addr.is_null() {
        debug_assert!((*jit).b >= 0);
        let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);
        debug_assert!((*bb).successors_count == 2);

        if (*bb).successors_count == 2 && *(*bb).successors == *(*bb).successors.add(1) {
            _ir_if_true(jctx(jit), ref_);
            merge_with_empty_false(jit, ref_);
            _zend_jit_add_predecessor_ref(
                jit,
                *(*bb).successors,
                (*jit).b,
                _ir_end(jctx(jit)),
            );
        } else {
            debug_assert!((*bb).successors_count == 2);
            _zend_jit_add_predecessor_ref(jit, *(*bb).successors, (*jit).b, ref_);
            _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(1), (*jit).b, ref_);
        }
        (*jit).b = -1;
    }

    1
}

// ---- R587 chunk 7 (zend_jit_ir.c:7603-8860) ----
// ---- zend_jit_ir.c:7603-8076 (R587 chunk 7 part A:
// ---- zend_jit_bool_jmpznz, zend_jit_defined,
// ---- zend_jit_escape_if_undef, and
// ---- zend_jit_restore_zval at 8067-8076, inside the
// ---- stated range). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module (after chunk 6 zend_jit_identical);
// ---- nothing here enables JIT.
//
// New constants (zend_vm_opcodes.h / zend_execute.h,
// grep-verified): ZEND_BOOL_NOT=14, ZEND_BOOL=52,
// ZEND_FETCH_LIST_R=98, ZEND_FETCH_CONSTANT=99 (all
// u8; module opcode constants are u8; ZEND_JMPZ=43,
// ZEND_JMPNZ=44, ZEND_JMPZ_EX=46, ZEND_JMPNZ_EX=47
// already landed with chunk 6), CACHE_SPECIAL=1
// (usize, zend_execute.h:560, (1<<0)).
// Field offsets (derived from header layouts, NOT
// offsetof-probed; integrator probe-check):
// EG_ZEND_CONSTANTS_OFFSET=472 (zend_globals.h field
// order backwards from the module's measured
// EG_CURRENT_EXECUTE_DATA_OFFSET=512:
// vm_stack_page_size@504, vm_stack@496,
// vm_stack_end@488, vm_stack_top@480,
// zend_constants@472), HASH_TABLE_N_NUM_OF_ELEMENTS_
// OFFSET=28 (zend_types.h struct _zend_array: gc@0,
// u@8, nTableMask@12, arData@16, nNumUsed@24,
// nNumOfElements@28), OP_ARRAY_RESERVED_OFFSET=208
// (same 208 + zend_func_info_rid*8 shape the module
// already uses for func reserved[] reads; here read
// at JIT-compile time on the op_array argument for
// ZEND_FUNC_INFO(op_array), zend_func_info.h:47-48).
// zend_jit_op_array_trace_extension.offset@160 and
// zend_op_trace_info.orig_handler@0 are the module's
// existing measured views; ZEND_OP_TRACE_INFO(opline,
// offset) is (char*)opline + offset
// (zend_jit_internal.h:360-361).
// Import additions needed in the module's
// crate::ext_opcache_jit_ir use list: IR_SHR, IR_TRUNC
// (ir_SHR_A is binop(jit, IR_SHR, IR_ADDR, ..),
// ir_TRUNC_U32 is ir_fold1(IR_OPT(IR_TRUNC, IR_U32));
// IR_AND/IR_LT/IR_NE/IR_EQ/IR_SUB/IR_ADD/IR_ZEXT/
// IR_BOOL/IR_VOID/IR_ADDR/IR_U32/IR_DOUBLE/IR_NULL/
// IR_UNUSED and _ir_call/_1/_2, _ir_if/_true/_false/
// _true_cold/_false_cold, _ir_end, _ir_end_list,
// _ir_merge_2, _ir_merge_list, _ir_guard/_not,
// _ir_load, _ir_tailcall, ir_const_u8/u32/i64/double/
// addr, ir_fold1, ir_opt are already imported;
// ir_ADD_U32/ir_SUB_U32 are binop(jit, IR_ADD/IR_SUB,
// IR_U32, ..), ir_ZEXT_U32 is
// ir_fold1(IR_OPT(IR_ZEXT, IR_U32)), ir_NE/EQ/LT are
// cmpop, ir_AND_A is binop(jit, IR_AND, IR_ADDR, ..),
// ir_LOAD_A/U32 is _ir_load with IR_ADDR/IR_U32,
// ir_ADD_OFFSET is jit_add_offset, ir_CONST_LONG is
// ir_const_i64, ir_CONST_DOUBLE is ir_const_double,
// ir_CONST_ADDR is ir_const_addr (chunk 6 mapping;
// note the C macro at zend_jit_ir.c:94 is
// jit_CONST_ADDR, the deduping variant -- chunk 6
// already maps exit_addr constants to ir_const_addr,
// kept consistent here, probe is arbiter),
// ir_CONST_FC_FUNC is jit_const_func with
// IR_FASTCALL_FUNC, ir_END_list/ir_MERGE_list/
// ir_MERGE_2 are _ir_end_list/_ir_merge_list/
// _ir_merge_2, ir_MERGE_WITH_EMPTY_FALSE is
// merge_with_empty_false, jit_SIDE_EXIT is
// jit_side_exit, jit_EX(run_time_cache) is
// jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET),
// jit_EG(zend_constants) is
// jit_eg(jit, EG_ZEND_CONSTANTS_OFFSET)).
// New extern "C" (real Zend symbol; address taken as
// IR constant and also called at JIT-compile time on
// a const zval, exactly as in C):
// zend_is_true(*const zval) -> bool
// (zend_operators.h:403). zend_isnan is the C isnan
// macro (zend_portability.h:500), mapped to
// f64::is_nan at compile time; no extern.
// New loud abort stubs via jit_deferred_abort!
// (bodies land with later chunks; builders only take
// their addresses as IR constants, never called at
// JIT-compile time here):
// zend_jit_nan_coerced_to_type_warning
// (zend_jit_helpers.c:2692, helpers chunk),
// zend_jit_check_constant
// (zend_jit_vm_helpers.c:458, vm-helpers chunk;
// declared zend_jit_internal.h:255).
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with_empty_false, jit_const_func
// (+IR_FASTCALL_FUNC), jit_eg, jit_ex, jit_add_offset,
// jit_set_ex_opline, jit_zval_addr, jit_z_type,
// jit_z_lval, jit_z_dval, jit_set_z_type_info,
// jit_set_z_type_info_ref, jit_set_bool_result
// (chunk 6; exact ADD_U32/ZEXT_U32/IS_FALSE chain),
// jit_zval_deref_ref, jit_zval_copy, jit_free_op,
// jit_side_exit, jit_load_ip_addr, jit_fp, jit_ip,
// z_mode, z_zv, z_type_p, zend_addr_ref_zval,
// zend_addr_mem_zval, zend_jit_check_exception
// (_undef_result), zend_jit_type_check_undef,
// zend_jit_zval_check_undef,
// _zend_jit_add_predecessor_ref,
// _zend_jit_merge_smart_branch_inputs,
// zend_jit_deopt_rload, zend_jit_save_call_chain,
// zend_jit_zval_try_addref, zend_jit_vm_enter,
// zend_func_info_rid (existing extern),
// zend_jit_ctx field b, zend_op fields
// opcode/op1/result/op1_type/result_type/
// extended_value, MAY_BE_*/IS_* constants.
// RES_ADDR() in zend_jit_defined is inlined
// (non-abs RT_CONSTANT is opline-relative, same
// shape as chunk 5/6 OP1_ADDR inlining; no new
// op_addr helper, to avoid colliding with parallel
// parts).
// Evaluation order: nested builder macros follow the
// module's gcc right-to-left convention (const/func/
// stub/exit-address arguments materialised before the
// left-hand load/lval argument), as in chunks 3-6.
// In particular ir_CALL_1 arguments materialise the
// value argument before ir_CONST_FC_FUNC, and the
// long exit_addr set-bool chain materialises
// ir_CONST_U32(IS_FALSE) before ir_CONST_LONG(0).
// Open points / preserved upstream quirks:
//   - zend_jit_bool_jmpznz's exit_addr set-bool
//     stores (long/double/generic paths) always add
//     IS_FALSE and ignore set_bool_not, verbatim
//     (only JMPZ_EX/JMPNZ_EX reach them with
//     set_bool set, where set_bool_not is 0 anyway).
//   - The generic-path BOOL/BOOL_NOT and exit_addr
//     branches guard ir_END_list(end_inputs) with
//     if (end_inputs), unlike the long/double paths
//     which append unconditionally; preserved.
//   - zend_jit_defined's exit_addr smart-branch
//     senses differ per cached-pointer state
//     (JMPNZ exits on defined, JMPZ exits on
//     undefined/stale); preserved verbatim.
//   - zend_jit_escape_if_undef's var parameter is
//     unused upstream; kept. zend_jit_save_call_chain
//     is passed -1 (as u32), verbatim.
//   - sizeof(void*) == 8 branch in zend_jit_defined
//     kept in C shape (always taken on x86_64).
//   - EG_ZEND_CONSTANTS_OFFSET / HASH_TABLE_N_NUM_
//     OF_ELEMENTS_OFFSET / OP_ARRAY_RESERVED_OFFSET
//     are layout-derived, not offsetof-probed (see
//     above); probe-check at splice time.

pub const ZEND_BOOL_NOT: u8 = 14;
pub const ZEND_BOOL: u8 = 52;
pub const ZEND_FETCH_LIST_R: u8 = 98;
pub const ZEND_FETCH_CONSTANT: u8 = 99;
// CACHE_SPECIAL (zend_execute.h:560): (1<<0).
pub const CACHE_SPECIAL: usize = 1;
// EG(zend_constants) offset (layout-derived, see
// header note; probe-check).
pub const EG_ZEND_CONSTANTS_OFFSET: usize = 472;
// offsetof(HashTable, nNumOfElements)
// (layout-derived, see header note; probe-check).
pub const HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET: usize = 28;
// offsetof(zend_op_array, reserved)
// (layout-derived, see header note; probe-check).
pub const OP_ARRAY_RESERVED_OFFSET: usize = 208;

extern "C" {
    fn zend_is_true(op: *const zval) -> bool;
}

// zend_jit_helpers.c / zend_jit_vm_helpers.c bodies
// land with later chunks; loud abort stubs until
// then (round-582 pattern), never silent no-ops. The
// builders below only take their addresses as IR
// constants.
jit_deferred_abort!(zend_jit_nan_coerced_to_type_warning);
jit_deferred_abort!(zend_jit_check_constant);

pub unsafe fn zend_jit_bool_jmpznz(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    target_label: u32,
    target_label2: u32,
    may_throw: c_int,
    branch_opcode: u8,
    exit_addr: *const c_void,
) -> c_int {
    let mut true_label: u32 = u32::MAX; // -1
    let mut false_label: u32 = u32::MAX; // -1
    let mut set_bool = false;
    let mut set_bool_not = false;
    let mut always_true = false;
    let mut always_false = false;
    let mut ref_: ir_ref = IR_UNUSED;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut true_inputs: ir_ref = IR_UNUSED;
    let mut false_inputs: ir_ref = IR_UNUSED;
    let mut type_: ir_ref = IR_UNUSED;

    if branch_opcode == ZEND_BOOL {
        set_bool = true;
    } else if branch_opcode == ZEND_BOOL_NOT {
        set_bool = true;
        set_bool_not = true;
    } else if branch_opcode == ZEND_JMPZ {
        true_label = target_label2;
        false_label = target_label;
    } else if branch_opcode == ZEND_JMPNZ {
        true_label = target_label;
        false_label = target_label2;
    } else if branch_opcode == ZEND_JMPZ_EX {
        set_bool = true;
        true_label = target_label2;
        false_label = target_label;
    } else if branch_opcode == ZEND_JMPNZ_EX {
        set_bool = true;
        true_label = target_label;
        false_label = target_label2;
    } else {
        unreachable!()
    }

    if (*opline).op1_type == IS_CV && op1_info & MAY_BE_REF != 0 {
        ref_ = jit_zval_addr(jit, op1_addr);
        ref_ = jit_zval_deref_ref(jit, ref_);
        op1_addr = zend_addr_ref_zval(ref_);
    }

    if z_mode(op1_addr) == IS_CONST_ZVAL
        /* NAN Value must cause a warning to be emitted */
        && (z_type_p(z_zv(op1_addr)) != IS_DOUBLE
            || !(*z_zv(op1_addr)).value.dval.is_nan())
    {
        if zend_is_true(z_zv(op1_addr)) {
            always_true = true;
        } else {
            always_false = true;
        }
    } else if op1_info & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE) != 0 {
        if op1_info & ((MAY_BE_UNDEF | MAY_BE_ANY) - MAY_BE_TRUE) == 0 {
            always_true = true;
        } else if op1_info & (MAY_BE_ANY - (MAY_BE_NULL | MAY_BE_FALSE)) == 0 {
            if (*opline).op1_type == IS_CV && op1_info & MAY_BE_UNDEF != 0 {
                ref_ = jit_zval_addr(jit, op1_addr);
                zend_jit_zval_check_undef(jit, ref_, (*opline).op1.var, opline, false);
            }
            always_false = true;
        }
    }

    if always_true {
        if set_bool {
            jit_set_z_type_info(
                jit,
                res_addr,
                if set_bool_not { IS_FALSE } else { IS_TRUE } as u32,
            );
        }
        jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
        if may_throw != 0 {
            zend_jit_check_exception(jit);
        }
        if true_label != u32::MAX {
            debug_assert!(exit_addr.is_null());
            _zend_jit_add_predecessor_ref(
                jit,
                true_label as c_int,
                (*jit).b,
                _ir_end(jctx(jit)),
            );
            (*jit).b = -1;
        }
        return 1;
    } else if always_false {
        if set_bool {
            jit_set_z_type_info(
                jit,
                res_addr,
                if set_bool_not { IS_TRUE } else { IS_FALSE } as u32,
            );
        }
        jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
        if may_throw != 0 {
            zend_jit_check_exception(jit);
        }
        if false_label != u32::MAX {
            debug_assert!(exit_addr.is_null());
            _zend_jit_add_predecessor_ref(
                jit,
                false_label as c_int,
                (*jit).b,
                _ir_end(jctx(jit)),
            );
            (*jit).b = -1;
        }
        return 1;
    }

    if op1_info & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE) != 0 {
        type_ = jit_z_type(jit, op1_addr);
        if op1_info & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE) != 0 {
            // ir_IF(ir_LT(type, ir_CONST_U8(IS_TRUE)))
            // arguments evaluate right-to-left.
            let c = ir_const_u8(jctx(jit), IS_TRUE);
            let if_type = _ir_if(jctx(jit), cmpop(jit, IR_LT, type_, c));

            _ir_if_true_cold(jctx(jit), if_type);

            if op1_info & MAY_BE_UNDEF != 0 {
                zend_jit_type_check_undef(
                    jit,
                    type_,
                    (*opline).op1.var,
                    opline,
                    true,
                    false,
                    true,
                );
            }
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_TRUE } else { IS_FALSE } as u32,
                );
            }
            if !exit_addr.is_null() {
                if branch_opcode == ZEND_JMPNZ || branch_opcode == ZEND_JMPNZ_EX {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                } else {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                }
            } else if false_label != u32::MAX {
                false_inputs = _ir_end_list(jctx(jit), false_inputs);
            } else {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
            _ir_if_false(jctx(jit), if_type);
        }

        if op1_info & MAY_BE_TRUE != 0 {
            let mut if_type: ir_ref = IR_UNUSED;

            if op1_info & (MAY_BE_ANY - (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE)) != 0 {
                let c = ir_const_u8(jctx(jit), IS_TRUE);
                if_type = _ir_if(jctx(jit), cmpop(jit, IR_EQ, type_, c));

                _ir_if_true(jctx(jit), if_type);
            }
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_FALSE } else { IS_TRUE } as u32,
                );
            }
            if !exit_addr.is_null() {
                if branch_opcode == ZEND_JMPZ || branch_opcode == ZEND_JMPZ_EX {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                } else {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                }
            } else if true_label != u32::MAX {
                true_inputs = _ir_end_list(jctx(jit), true_inputs);
            } else {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
            if if_type != 0 {
                _ir_if_false(jctx(jit), if_type);
            }
        }
    }

    if op1_info & MAY_BE_LONG != 0 {
        let mut if_long: ir_ref = IR_UNUSED;
        let mut ref_: ir_ref;

        if op1_info
            & (MAY_BE_ANY - (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_LONG))
            != 0
        {
            if type_ == 0 {
                type_ = jit_z_type(jit, op1_addr);
            }
            let c = ir_const_u8(jctx(jit), IS_LONG);
            if_long = _ir_if(jctx(jit), cmpop(jit, IR_EQ, type_, c));
            _ir_if_true(jctx(jit), if_long);
        }
        ref_ = jit_z_lval(jit, op1_addr);
        if branch_opcode == ZEND_BOOL || branch_opcode == ZEND_BOOL_NOT {
            // ir_NE(ref, ir_CONST_LONG(0)) right-to-left.
            let c = ir_const_i64(jctx(jit), 0);
            ref_ = cmpop(jit, IR_NE, ref_, c);
            if set_bool_not {
                // ir_SUB_U32(ir_CONST_U32(IS_TRUE),
                //   ir_ZEXT_U32(ref)) right-to-left, then
                // jit_ZVAL_ADDR(res_addr).
                let zext =
                    ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
                let c = ir_const_u32(jctx(jit), IS_TRUE as u32);
                let v = binop(jit, IR_SUB, IR_U32, c, zext);
                let dst = jit_zval_addr(jit, res_addr);
                jit_set_z_type_info_ref(jit, dst, v);
            } else {
                jit_set_bool_result(jit, res_addr, ref_);
            }
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else if !exit_addr.is_null() {
            if set_bool {
                // ir_ADD_U32(ir_ZEXT_U32(ir_NE(ref,
                //   ir_CONST_LONG(0))),
                //   ir_CONST_U32(IS_FALSE)) right-to-left:
                // IS_FALSE const before the NE chain,
                // then jit_ZVAL_ADDR(res_addr). Ignores
                // set_bool_not, verbatim upstream.
                let c = ir_const_u32(jctx(jit), IS_FALSE as u32);
                let zero = ir_const_i64(jctx(jit), 0);
                let ne = cmpop(jit, IR_NE, ref_, zero);
                let zext =
                    ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ne);
                let v = binop(jit, IR_ADD, IR_U32, zext, c);
                let dst = jit_zval_addr(jit, res_addr);
                jit_set_z_type_info_ref(jit, dst, v);
            }
            // ir_GUARD(_NOT) arguments evaluate
            // right-to-left: ir_CONST_ADDR first.
            let addr = jit_const_addr(jit, exit_addr as usize);
            if branch_opcode == ZEND_JMPZ || branch_opcode == ZEND_JMPZ_EX {
                _ir_guard(jctx(jit), ref_, addr);
            } else {
                _ir_guard_not(jctx(jit), ref_, addr);
            }
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else {
            let if_val = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_val);
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_FALSE } else { IS_TRUE } as u32,
                );
            }
            true_inputs = _ir_end_list(jctx(jit), true_inputs);
            _ir_if_false(jctx(jit), if_val);
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_TRUE } else { IS_FALSE } as u32,
                );
            }
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        }
        if if_long != 0 {
            _ir_if_false(jctx(jit), if_long);
        }
    }

    if op1_info & MAY_BE_DOUBLE != 0 {
        let mut if_double: ir_ref = IR_UNUSED;
        let mut ref_: ir_ref;

        if op1_info
            & (MAY_BE_ANY
                - (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_LONG | MAY_BE_DOUBLE))
            != 0
        {
            if type_ == 0 {
                type_ = jit_z_type(jit, op1_addr);
            }
            let c = ir_const_u8(jctx(jit), IS_DOUBLE);
            if_double = _ir_if(jctx(jit), cmpop(jit, IR_EQ, type_, c));
            _ir_if_true(jctx(jit), if_double);
        }

        let dval = jit_z_dval(jit, op1_addr);
        let is_nan = cmpop(jit, IR_NE, dval, dval);
        let if_val = _ir_if(jctx(jit), is_nan);
        _ir_if_true_cold(jctx(jit), if_val);
        jit_set_ex_opline(jit, opline);
        let func = jit_const_func(
            jit,
            zend_jit_nan_coerced_to_type_warning as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_call(jctx(jit), IR_VOID as ir_type, func);
        /* The warning may be turned into an exception by an error handler */
        zend_jit_check_exception_undef_result(jit, opline);
        merge_with_empty_false(jit, if_val);

        // ir_NE(dval, ir_CONST_DOUBLE(0.0))
        // right-to-left.
        let c = ir_const_double(jctx(jit), 0.0);
        ref_ = cmpop(jit, IR_NE, dval, c);
        if branch_opcode == ZEND_BOOL || branch_opcode == ZEND_BOOL_NOT {
            if set_bool_not {
                let zext =
                    ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
                let c = ir_const_u32(jctx(jit), IS_TRUE as u32);
                let v = binop(jit, IR_SUB, IR_U32, c, zext);
                let dst = jit_zval_addr(jit, res_addr);
                jit_set_z_type_info_ref(jit, dst, v);
            } else {
                jit_set_bool_result(jit, res_addr, ref_);
            }
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else if !exit_addr.is_null() {
            if set_bool {
                // Ignores set_bool_not, verbatim upstream.
                jit_set_bool_result(jit, res_addr, ref_);
            }
            let addr = jit_const_addr(jit, exit_addr as usize);
            if branch_opcode == ZEND_JMPZ || branch_opcode == ZEND_JMPZ_EX {
                _ir_guard(jctx(jit), ref_, addr);
            } else {
                _ir_guard_not(jctx(jit), ref_, addr);
            }
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else {
            let if_val = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_val);
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_FALSE } else { IS_TRUE } as u32,
                );
            }
            true_inputs = _ir_end_list(jctx(jit), true_inputs);
            _ir_if_false(jctx(jit), if_val);
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_TRUE } else { IS_FALSE } as u32,
                );
            }
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        }
        if if_double != 0 {
            _ir_if_false(jctx(jit), if_double);
        }
    }

    if op1_info
        & (MAY_BE_ANY
            - (MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_TRUE | MAY_BE_LONG | MAY_BE_DOUBLE))
        != 0
    {
        jit_set_ex_opline(jit, opline);
        // ir_CALL_1 arguments evaluate right-to-left:
        // jit_ZVAL_ADDR before ir_CONST_FC_FUNC.
        let arg = jit_zval_addr(jit, op1_addr);
        let func = jit_const_func(jit, zend_is_true as usize, IR_FASTCALL_FUNC);
        ref_ = _ir_call_1(jctx(jit), IR_BOOL as ir_type, func, arg);
        jit_free_op(
            jit,
            (*opline).op1_type,
            (*opline).op1,
            op1_info,
            core::ptr::null(),
        );
        if may_throw != 0 {
            zend_jit_check_exception_undef_result(jit, opline);
        }
        if branch_opcode == ZEND_BOOL || branch_opcode == ZEND_BOOL_NOT {
            if set_bool_not {
                let zext =
                    ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
                let c = ir_const_u32(jctx(jit), IS_TRUE as u32);
                let v = binop(jit, IR_SUB, IR_U32, c, zext);
                let dst = jit_zval_addr(jit, res_addr);
                jit_set_z_type_info_ref(jit, dst, v);
            } else {
                jit_set_bool_result(jit, res_addr, ref_);
            }
            if end_inputs != 0 {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else if !exit_addr.is_null() {
            if set_bool {
                // Ignores set_bool_not, verbatim upstream.
                jit_set_bool_result(jit, res_addr, ref_);
            }
            let addr = jit_const_addr(jit, exit_addr as usize);
            if branch_opcode == ZEND_JMPZ || branch_opcode == ZEND_JMPZ_EX {
                _ir_guard(jctx(jit), ref_, addr);
            } else {
                _ir_guard_not(jctx(jit), ref_, addr);
            }
            if end_inputs != 0 {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else {
            let if_val = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_val);
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_FALSE } else { IS_TRUE } as u32,
                );
            }
            true_inputs = _ir_end_list(jctx(jit), true_inputs);
            _ir_if_false(jctx(jit), if_val);
            if set_bool {
                jit_set_z_type_info(
                    jit,
                    res_addr,
                    if set_bool_not { IS_TRUE } else { IS_FALSE } as u32,
                );
            }
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        }
    }

    if branch_opcode == ZEND_BOOL || branch_opcode == ZEND_BOOL_NOT || !exit_addr.is_null()
    {
        if end_inputs != 0 {
            _ir_merge_list(jctx(jit), end_inputs);
        }
    } else {
        _zend_jit_merge_smart_branch_inputs(
            jit,
            true_label,
            false_label,
            true_inputs,
            false_inputs,
        );
    }

    1
}

pub unsafe fn zend_jit_defined(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> c_int {
    let mut defined_label: u32 = u32::MAX; // -1
    let mut undefined_label: u32 = u32::MAX; // -1
    // zval *zv = RT_CONSTANT(opline, opline->op1)
    // (non-abs: opline-relative).
    let zv = (opline as *const u8)
        .add((*opline).op1.constant as i32 as isize as usize) as *mut zval;
    let mut res_addr: zend_jit_addr = 0;
    let mut ref_: ir_ref;
    let mut ref2: ir_ref;
    let if_set: ir_ref;
    let if_zero: ir_ref;
    let if_set2: ir_ref;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut true_inputs: ir_ref = IR_UNUSED;
    let mut false_inputs: ir_ref = IR_UNUSED;

    if smart_branch_opcode != 0 && exit_addr.is_null() {
        if smart_branch_opcode == ZEND_JMPZ {
            defined_label = target_label2;
            undefined_label = target_label;
        } else if smart_branch_opcode == ZEND_JMPNZ {
            defined_label = target_label;
            undefined_label = target_label2;
        } else {
            unreachable!()
        }
    } else {
        // res_addr = RES_ADDR() inlined:
        // OP_ADDR(opline, result_type, result).
        res_addr = if (*opline).result_type == IS_CONST {
            zend_addr_const_zval(
                (opline as *const u8)
                    .add((*opline).result.constant as i32 as isize as usize)
                    as *const zval,
            )
        } else {
            zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize)
        };
    }

    // if (CACHED_PTR(opline->extended_value)) {
    // ir_LOAD_A(ir_ADD_OFFSET(
    //   ir_LOAD_A(jit_EX(run_time_cache)),
    //   opline->extended_value))
    let ex_rtc = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
    let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_rtc);
    let slot = jit_add_offset(jit, rtc, (*opline).extended_value as usize);
    ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, slot);

    if_set = _ir_if(jctx(jit), ref_);

    _ir_if_false_cold(jctx(jit), if_set);
    if_zero = _ir_end(jctx(jit));

    _ir_if_true(jctx(jit), if_set);
    // ir_IF(ir_AND_A(ref, ir_CONST_ADDR(CACHE_SPECIAL)))
    // arguments evaluate right-to-left.
    let c = jit_const_addr(jit, CACHE_SPECIAL);
    if_set2 = _ir_if(jctx(jit), binop(jit, IR_AND, IR_ADDR, ref_, c));
    _ir_if_false(jctx(jit), if_set2);

    if !exit_addr.is_null() {
        if smart_branch_opcode == ZEND_JMPNZ {
            let addr = jit_const_addr(jit, exit_addr as usize);
            jit_side_exit(jit, addr);
        } else {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    } else if smart_branch_opcode != 0 {
        true_inputs = _ir_end_list(jctx(jit), true_inputs);
    } else {
        jit_set_z_type_info(jit, res_addr, IS_TRUE as u32);
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    }

    _ir_if_true_cold(jctx(jit), if_set2);

    ref2 = jit_eg(jit, EG_ZEND_CONSTANTS_OFFSET);
    // ir_SHR_A(ref, ir_CONST_ADDR(1)) right-to-left.
    let c = jit_const_addr(jit, 1);
    ref_ = binop(jit, IR_SHR, IR_ADDR, ref_, c);
    if size_of::<*const c_void>() == 8 {
        // ir_TRUNC_U32(ref)
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_TRUNC as u32, IR_U32 as u32), ref_);
    }
    // ir_EQ(ref, ir_LOAD_U32(ir_ADD_OFFSET(
    //   ir_LOAD_A(ref2),
    //   offsetof(HashTable, nNumOfElements))))
    // arguments evaluate right-to-left: the load
    // chain before ref is combined.
    let ht = _ir_load(jctx(jit), IR_ADDR as ir_type, ref2);
    let elem_addr = jit_add_offset(jit, ht, HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET);
    let n_elem = _ir_load(jctx(jit), IR_U32 as ir_type, elem_addr);
    ref2 = cmpop(jit, IR_EQ, ref_, n_elem);
    ref2 = _ir_if(jctx(jit), ref2);
    _ir_if_true(jctx(jit), ref2);

    if !exit_addr.is_null() {
        if smart_branch_opcode == ZEND_JMPZ {
            let addr = jit_const_addr(jit, exit_addr as usize);
            jit_side_exit(jit, addr);
        } else {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    } else if smart_branch_opcode != 0 {
        false_inputs = _ir_end_list(jctx(jit), false_inputs);
    } else {
        jit_set_z_type_info(jit, res_addr, IS_FALSE as u32);
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    }

    _ir_if_false(jctx(jit), ref2);
    // ir_MERGE_2(if_zero, ir_END()) right-to-left.
    let end = _ir_end(jctx(jit));
    _ir_merge_2(jctx(jit), if_zero, end);

    jit_set_ex_opline(jit, opline);
    // ir_NE(ir_CALL_1(IR_ADDR,
    //   ir_CONST_FC_FUNC(zend_jit_check_constant),
    //   ir_CONST_ADDR(zv)), IR_NULL) right-to-left:
    // ir_CONST_ADDR before ir_CONST_FC_FUNC.
    let arg = jit_const_addr(jit, zv as usize);
    let func = jit_const_func(jit, zend_jit_check_constant as usize, IR_FASTCALL_FUNC);
    let call = _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, arg);
    ref2 = cmpop(jit, IR_NE, call, IR_NULL);
    if !exit_addr.is_null() {
        let addr = jit_const_addr(jit, exit_addr as usize);
        if smart_branch_opcode == ZEND_JMPZ {
            _ir_guard(jctx(jit), ref2, addr);
        } else {
            _ir_guard_not(jctx(jit), ref2, addr);
        }
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    } else if smart_branch_opcode != 0 {
        ref2 = _ir_if(jctx(jit), ref2);
        _ir_if_true(jctx(jit), ref2);
        true_inputs = _ir_end_list(jctx(jit), true_inputs);
        _ir_if_false(jctx(jit), ref2);
        false_inputs = _ir_end_list(jctx(jit), false_inputs);
    } else {
        jit_set_bool_result(jit, res_addr, ref2);
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    }

    if smart_branch_opcode == 0 || !exit_addr.is_null() {
        if end_inputs != 0 {
            _ir_merge_list(jctx(jit), end_inputs);
        }
    } else {
        _zend_jit_merge_smart_branch_inputs(
            jit,
            defined_label,
            undefined_label,
            true_inputs,
            false_inputs,
        );
    }

    1
}

pub unsafe fn zend_jit_escape_if_undef(
    jit: *mut zend_jit_ctx,
    _var: c_int,
    flags: u32,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    reg: i8,
) -> c_int {
    let reg_addr =
        zend_addr_ref_zval(zend_jit_deopt_rload(jit, IR_ADDR as ir_type, reg as i32));
    let if_def = _ir_if(jctx(jit), jit_z_type(jit, reg_addr));

    _ir_if_false_cold(jctx(jit), if_def);

    if flags & ZEND_JIT_EXIT_RESTORE_CALL != 0 {
        if zend_jit_save_call_chain(jit, u32::MAX) == 0 {
            // -1, verbatim upstream
            return 0;
        }
    }

    let prev_opline = opline.sub(1);
    if (*prev_opline).opcode != ZEND_FETCH_CONSTANT
        && (*prev_opline).opcode != ZEND_FETCH_LIST_R
        && (*prev_opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
        && flags & ZEND_JIT_EXIT_FREE_OP1 == 0
    {
        let val_addr =
            zend_addr_mem_zval(ZREG_FP as i32, (*prev_opline).op1.var as usize);

        zend_jit_zval_try_addref(jit, val_addr);
    }

    jit_load_ip_addr(jit, prev_opline);

    /* We can't use trace_escape() because opcode handler may be overridden by JIT */
    // zend_jit_op_array_trace_extension *jit_extension =
    //   (zend_jit_op_array_trace_extension*)
    //     ZEND_FUNC_INFO(op_array);
    // ZEND_FUNC_INFO(op_array) is
    // op_array->reserved[zend_func_info_rid], read at
    // JIT-compile time exactly as in C.
    let jit_extension = *((op_array as *const u8).add(
        OP_ARRAY_RESERVED_OFFSET
            + (zend_func_info_rid as usize) * size_of::<*const c_void>(),
    ) as *const *mut zend_jit_op_array_trace_extension);
    let offset = (*jit_extension).offset;
    // ir_CONST_FC_FUNC(
    //   ZEND_OP_TRACE_INFO((opline - 1), offset)
    //     ->orig_handler)
    let orig_handler = *((prev_opline as *const u8).add(offset)
        as *const *const c_void);
    let ref_ = jit_const_func(jit, orig_handler as usize, IR_FASTCALL_FUNC);
    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        _ir_tailcall(jctx(jit), IR_OPCODE_HANDLER_RET as ir_type, ref_);
    } else {
        // ir_CALL_2 arguments evaluate right-to-left:
        // jit_IP before jit_FP.
        let ip = jit_ip(jit);
        let fp = jit_fp(jit);
        let opline_ref =
            _ir_call_2(jctx(jit), IR_OPCODE_HANDLER_RET as ir_type, ref_, fp, ip);
        zend_jit_vm_enter(jit, opline_ref);
    }

    _ir_if_true(jctx(jit), if_def);

    1
}

pub unsafe fn zend_jit_restore_zval(
    jit: *mut zend_jit_ctx,
    var: c_int,
    reg: i8,
) -> c_int {
    let var_addr = zend_addr_mem_zval(ZREG_FP as i32, var as usize);
    let reg_addr =
        zend_addr_ref_zval(zend_jit_deopt_rload(jit, IR_ADDR as ir_type, reg as i32));

    // JIT: ZVAL_COPY_OR_DUP(EX_VAR(opline->result.var), &c->value); (no dup)
    jit_zval_copy(jit, var_addr, MAY_BE_ANY, reg_addr, MAY_BE_ANY, true);
    1
}


// ---- zend_jit_ir.c:8067-8493 (R587 chunk 7 part B:
// ---- zend_jit_restore_zval (8067-8075, just before
// ---- the part-B range start; included here since
// ---- part A ends at 8076 and this is the first
// ---- function named for part B -- drop if part A
// ---- already carries it), zend_jit_guard_fetch_
// ---- result_type, zend_jit_fetch_constant,
// ---- zend_jit_type_check, zend_jit_isset_isempty_cv).
// ---- Splice into src/ext_opcache_jit_zend_jit_ir.rs
// ---- at end of module, after part A (7603-8076:
// ---- zend_jit_bool_jmpznz / zend_jit_defined /
// ---- zend_jit_escape_if_undef live there; nothing in
// ---- part B calls them, but the splice order keeps
// ---- C source order). Nothing here enables JIT.
//
// New constants (zend_vm_opcodes.h / zend_execute.h /
// zend_type_info.h measured): ZEND_FETCH_DIM_IS=90,
// ZEND_FETCH_OBJ_IS=91 (u8; module opcode constants
// are u8), CACHE_SPECIAL=1 (usize, taken as
// ir_CONST_ADDR), MAY_BE_ARRAY_KEY_ANY=
// (1<<21)|(1<<22)|(1<<23)|(1<<29),
// MAY_BE_ARRAY_OF_ANY=MAY_BE_ANY<<10 (both u32, only
// for the get_ssa_var_info fallback below).
// Import additions needed in the module's
// crate::ext_opcache_jit_ir use list: IR_GT, IR_ULE
// (ir_GT/ir_ULE are cmpop(jit, IR_GT/IR_ULE, ..);
// IR_AND/IR_SHL/IR_EQ/IR_NE/IR_ZEXT/IR_U32/IR_ADDR/
// IR_VOID/IR_UNUSED and _ir_call_1/2, _ir_if/_true/
// _false/_false_cold, _ir_end, _ir_end_list,
// _ir_merge_2, _ir_merge_list, _ir_begin, _ir_phi_2,
// _ir_guard, _ir_guard_not, _ir_load, ir_const_u8/
// u32, ir_fold1, ir_opt, ctx_control are already
// imported; ir_AND_U32/ir_SHL_U32/ir_ADD_U32 are
// binop(jit, IR_AND/IR_SHL/IR_ADD, IR_U32, ..),
// ir_AND_A is binop(jit, IR_AND, IR_ADDR, ..),
// ir_ZEXT_U32 is ir_fold1(IR_OPT(IR_ZEXT, IR_U32)),
// ir_LOAD_A is _ir_load(IR_ADDR), ir_ADD_OFFSET is
// jit_add_offset, ir_PHI_2 is _ir_phi_2, ir_MERGE_2
// is _ir_merge_2, ir_MERGE_WITH is merge_with,
// ir_END_list/ir_MERGE_list are
// _ir_end_list/_ir_merge_list with the returned list
// assigned back, ir_BEGIN is _ir_begin).
// New extern "C" real symbols: none. Address-only
// helper zend_jit_get_constant (zend_jit_vm_helpers.c:
// 453, ZEND_FASTCALL zend_constant*(const zval*,
// uint32_t); body lands with the vm-helpers chunk,
// builders only take its address as IR constant) is
// a loud abort stub via jit_deferred_abort! below.
// zend_jit_is_persistent_constant (zend_jit.c:549,
// static bool(zval*, uint32_t)) is called at
// JIT-compile time by zend_jit_fetch_constant, so it
// cannot be the argument-less macro stub; it is a
// hand-written loud abort stub with the real
// signature below (zend_jit_trace_get_exit_point
// pattern) until the zend_jit.c chunk lands --
// zend_jit_fetch_constant cannot run until then.
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with, jit_const_addr, jit_const_func
// (+IR_FASTCALL_FUNC), jit_stub_addr
// (jit_stub_exception_handler), jit_ex
// (+EX_RUN_TIME_CACHE_OFFSET), jit_add_offset,
// jit_set_ex_opline, jit_zval_addr, jit_z_type,
// jit_z_ptr, jit_set_z_type_info,
// jit_set_z_type_info_ref, jit_if_z_type,
// jit_if_not_z_type, jit_guard_z_type,
// jit_zval_copy, jit_free_op, jit_side_exit,
// jit_zval_deref_ref, zend_jit_check_exception_
// undef_result, _zend_jit_merge_smart_branch_inputs,
// zend_jit_store_var_if_necessary,
// zend_jit_deopt_rload, zend_jit_trace_get_exit_
// point (existing loud abort stub; guard_fetch
// cannot run until the trace chunk),
// zend_jit_trace_get_exit_addr,
// zend_jit_undefined_op_helper (existing abort
// stub, address only), concrete_type, ex_var_to_num,
// stack_info/stack_flags/stack_ref, set_stack_reg/
// set_stack_type/set_stack_ref/set_stack_ref_ex/
// set_stack_info/clear_stack_ref, zend_addr_mem_
// zval, zend_addr_ref_zval, zend_addr_const_zval,
// jit_globals.current_frame, zend_op fields
// opcode/op1/op2/result/extended_value/op1_type/
// result_type, zend_ssa var_info, zend_ssa_op
// result_def, zend_ssa_var_info type_.
// RES_INFO() (zend_inference.h:207) is
// _ssa_result_def_info = get_ssa_var_info(ssa,
// ssa->var_info ? ssa_op->result_def : -1); the
// module has no get_ssa_var_info yet, so it is
// translated verbatim below (zend_inference.h:
// 161-168) for this and later chunks. OP1_ADDR()/
// RES_ADDR() are OP_ADDR inlined as in chunk 6
// (IS_CONST ? const-zval RT_CONSTANT, opline-
// relative since ZEND_USE_ABS_CONST_ADDR==0 :
// mem-zval ZREG_FP).
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention
// (const/func/stub/exit-address arguments
// materialised before the left-hand load/lval
// argument), as in chunks 3-6.
// Open points / preserved upstream quirks:
//   - zend_jit_fetch_constant's else branch declares
//     `ir_ref const_addr = ZEND_ADDR_REF_ZVAL(ref)`
//     (address value in an ir_ref); typed
//     zend_jit_addr here, value identical.
//   - zend_jit_fetch_constant's op_array parameter
//     is only consumed by the RES_INFO() macro
//     expansion (which ignores it); kept as
//     _op_array.
//   - zend_jit_isset_isempty_cv initialises
//     res_addr = RES_ADDR() and then reassigns the
//     same in the else branch; preserved verbatim
//     (zend_jit_type_check instead starts at 0).
//   - zend_jit_type_check's undef/false path only
//     ends into end_inputs `if (if_def)`, unlike
//     every sibling path; preserved verbatim.
//   - offsetof(zend_reference, val) == 8 (gc
//     header), as in chunk 6.

pub const ZEND_FETCH_DIM_IS: u8 = 90;
pub const ZEND_FETCH_OBJ_IS: u8 = 91;
// CACHE_SPECIAL (zend_execute.h:560).
// MAY_BE_ARRAY_KEY_ANY / MAY_BE_ARRAY_OF_ANY
// (zend_type_info.h:56,66; MAY_BE_ARRAY_SHIFT ==
// IS_REFERENCE == 10).
pub const MAY_BE_ARRAY_KEY_ANY: u32 = (1 << 21) | (1 << 22) | (1 << 23) | (1 << 29);
pub const MAY_BE_ARRAY_OF_ANY: u32 = MAY_BE_ANY << 10;

// get_ssa_var_info (zend_inference.h:161-168).
pub unsafe fn get_ssa_var_info(ssa: *const zend_ssa, ssa_var_num: c_int) -> u32 {
    if !(*ssa).var_info.is_null() && ssa_var_num >= 0 {
        (*(*ssa).var_info.add(ssa_var_num as usize)).type_
    } else {
        MAY_BE_UNDEF
            | MAY_BE_RC1
            | MAY_BE_RCN
            | MAY_BE_REF
            | MAY_BE_INDIRECT
            | MAY_BE_ANY
            | MAY_BE_ARRAY_KEY_ANY
            | MAY_BE_ARRAY_OF_ANY
            | MAY_BE_ARRAY_OF_REF
    }
}

// zend_jit_get_constant body lands with the
// zend_jit_vm_helpers.c chunk; the builder below
// only takes its address as an IR constant.
jit_deferred_abort!(zend_jit_get_constant);

/// zend_jit_is_persistent_constant (zend_jit.c:549)
/// lands with the zend_jit.c chunk; loud abort stub
/// until then, never a silent no-op. It is called
/// at JIT-compile time, so zend_jit_fetch_constant
/// cannot run until that chunk lands.
pub unsafe fn zend_jit_is_persistent_constant(_key: *mut zval, _flags: u32) -> bool {
    extern "C" {
        fn abort() -> !;
    }
    abort()
}

pub unsafe fn zend_jit_guard_fetch_result_type(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut val_addr: zend_jit_addr,
    type_: u8,
    deref: bool,
    flags: u32,
    op1_avoid_refcounting: bool,
) -> zend_jit_addr {
    let stack = &raw mut (*jit_globals.current_frame).stack as *mut zend_jit_trace_stack;
    let mut exit_point: u32;
    let mut res_exit_addr: *const c_void;
    let mut end1: ir_ref = IR_UNUSED;
    let mut ref1: ir_ref = IR_UNUSED;
    let mut ref_ = jit_zval_addr(jit, val_addr);
    let mut old_op1_info: u32 = 0;
    let old_info: u32;
    let old_ref: ir_ref;

    if (*opline).op1_type & (IS_VAR | IS_TMP_VAR | IS_CV) != 0 {
        old_op1_info = stack_info(stack, ex_var_to_num((*opline).op1.var));
        if op1_avoid_refcounting
            || ((*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                && stack_flags(stack, ex_var_to_num((*opline).op1.var))
                    & (ZREG_ZVAL_ADDREF | ZREG_THIS)
                    != 0)
        {
            set_stack_reg(stack, ex_var_to_num((*opline).op1.var), ZREG_NONE);
        }
    }
    old_info = stack_info(stack, ex_var_to_num((*opline).result.var));
    old_ref = stack_ref(stack, ex_var_to_num((*opline).result.var));
    clear_stack_ref(stack, ex_var_to_num((*opline).result.var));
    set_stack_type(
        stack,
        ex_var_to_num((*opline).result.var),
        IS_UNKNOWN,
        true,
    );

    if deref {
        let if_type: ir_ref;

        if type_ == IS_NULL
            && ((*opline).opcode == ZEND_FETCH_DIM_IS || (*opline).opcode == ZEND_FETCH_OBJ_IS)
        {
            // ir_IF(ir_ULE(jit_Z_TYPE(..), ir_CONST_U8(..)))
            // arguments evaluate right-to-left.
            let c = ir_const_u8(jctx(jit), type_);
            let t = jit_z_type(jit, val_addr);
            if_type = _ir_if(jctx(jit), cmpop(jit, IR_ULE, t, c));
        } else {
            if_type = jit_if_z_type(jit, val_addr, type_);
        }
        _ir_if_true(jctx(jit), if_type);
        end1 = _ir_end(jctx(jit));
        ref1 = ref_;
        _ir_if_false_cold(jctx(jit), if_type);

        set_stack_ref_ex(
            stack,
            ex_var_to_num((*opline).result.var),
            ref_,
            ZREG_ZVAL_COPY,
        );
        exit_point = zend_jit_trace_get_exit_point(opline.add(1), flags);
        res_exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if res_exit_addr.is_null() {
            return 0;
        }

        jit_guard_z_type(jit, val_addr, IS_REFERENCE, res_exit_addr);
        let ptr = jit_z_ptr(jit, val_addr);
        ref_ = jit_add_offset(jit, ptr, 8); // offsetof(zend_reference, val)
        val_addr = zend_addr_ref_zval(ref_);
    }

    set_stack_ref_ex(
        stack,
        ex_var_to_num((*opline).result.var),
        ref_,
        ZREG_ZVAL_COPY,
    );
    exit_point = zend_jit_trace_get_exit_point(opline.add(1), flags);
    res_exit_addr = zend_jit_trace_get_exit_addr(exit_point);
    if res_exit_addr.is_null() {
        return 0;
    }

    if !deref
        && type_ == IS_NULL
        && ((*opline).opcode == ZEND_FETCH_DIM_IS || (*opline).opcode == ZEND_FETCH_OBJ_IS)
    {
        // ir_GUARD(ir_ULE(jit_Z_TYPE(..), ir_CONST_U8(..)),
        //   ir_CONST_ADDR(..)) right-to-left.
        let addr = jit_const_addr(jit, res_exit_addr as usize);
        let c = ir_const_u8(jctx(jit), type_);
        let t = jit_z_type(jit, val_addr);
        let ule = cmpop(jit, IR_ULE, t, c);
        _ir_guard(jctx(jit), ule, addr);
    } else {
        jit_guard_z_type(jit, val_addr, type_, res_exit_addr);
    }

    if deref {
        merge_with(jit, end1);
        ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref_, ref1);
    }

    val_addr = zend_addr_ref_zval(ref_);

    set_stack_ref(stack, ex_var_to_num((*opline).result.var), old_ref);
    set_stack_info(stack, ex_var_to_num((*opline).result.var), old_info);
    if (*opline).op1_type & (IS_VAR | IS_TMP_VAR | IS_CV) != 0 {
        set_stack_info(stack, ex_var_to_num((*opline).op1.var), old_op1_info);
    }

    val_addr
}

pub unsafe fn zend_jit_fetch_constant(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    _op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    ssa_op: *const zend_ssa_op,
    res_addr: zend_jit_addr,
) -> c_int {
    // zval *zv = RT_CONSTANT(opline, opline->op2) + 1;
    // (RT_CONSTANT is opline-relative.)
    let zv = ((opline as *const u8).add((*opline).op2.constant as i32 as isize as usize)
        as *mut zval)
        .add(1);
    // RES_INFO(): _ssa_result_def_info(op_array, ssa,
    // opline, ssa_op) (zend_inference.h:207).
    let mut res_info = get_ssa_var_info(
        ssa,
        if !(*ssa).var_info.is_null() {
            (*ssa_op).result_def
        } else {
            -1
        },
    );
    let mut ref_: ir_ref;
    let ref2: ir_ref;
    let if_set: ir_ref;
    let fast_path: ir_ref;

    // JIT: c = CACHED_PTR(opline->extended_value);
    let ex_rtc = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
    let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_rtc);
    let slot = jit_add_offset(jit, rtc, (*opline).extended_value as usize);
    ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, slot);

    // JIT: if (c != NULL)
    if_set = _ir_if(jctx(jit), ref_);

    if !zend_jit_is_persistent_constant(zv, (*opline).op1.num) {
        // JIT: if (!IS_SPECIAL_CACHE_VAL(c))
        _ir_if_false_cold(jctx(jit), if_set);
        let not_set_path = _ir_end(jctx(jit));
        _ir_if_true(jctx(jit), if_set);
        // ir_IF(ir_AND_A(ref, ir_CONST_ADDR(CACHE_SPECIAL)))
        // arguments evaluate right-to-left.
        let c = jit_const_addr(jit, CACHE_SPECIAL);
        let and = binop(jit, IR_AND, IR_ADDR, ref_, c);
        let if_special = _ir_if(jctx(jit), and);
        _ir_if_true_cold(jctx(jit), if_special);
        let special_path = _ir_end(jctx(jit));
        _ir_if_false(jctx(jit), if_special);
        fast_path = _ir_end(jctx(jit));
        _ir_merge_2(jctx(jit), not_set_path, special_path);
    } else {
        _ir_if_true(jctx(jit), if_set);
        fast_path = _ir_end(jctx(jit));
        _ir_if_false_cold(jctx(jit), if_set);
    }

    // JIT: zend_jit_get_constant(RT_CONSTANT(opline, opline->op2) + 1, opline->op1.num);
    jit_set_ex_opline(jit, opline);
    // ir_CALL_2 arguments evaluate right-to-left.
    let arg2 = ir_const_u32(jctx(jit), (*opline).op1.num);
    let arg1 = jit_const_addr(jit, zv as usize);
    let f = jit_const_func(jit, zend_jit_get_constant as usize, IR_FASTCALL_FUNC);
    ref2 = _ir_call_2(jctx(jit), IR_ADDR as ir_type, f, arg1, arg2);
    // ir_GUARD arguments evaluate right-to-left.
    let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_guard(jctx(jit), ref2, stub);

    merge_with(jit, fast_path);
    ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);

    if res_info & MAY_BE_GUARD != 0 && !jit_globals.current_frame.is_null() {
        let type_ = concrete_type(res_info) as u8;
        let mut const_addr = zend_addr_ref_zval(ref_);

        const_addr =
            zend_jit_guard_fetch_result_type(jit, opline, const_addr, type_, false, 0, false);
        if const_addr == 0 {
            return 0;
        }

        res_info &= !MAY_BE_GUARD;
        (*(*ssa).var_info.add((*ssa_op).result_def as usize)).type_ &= !MAY_BE_GUARD;

        // JIT: ZVAL_COPY_OR_DUP(EX_VAR(opline->result.var), &c->value); (no dup)
        jit_zval_copy(jit, res_addr, MAY_BE_ANY, const_addr, res_info, true);
        if zend_jit_store_var_if_necessary(jit, (*opline).result.var as c_int, res_addr, res_info)
            == 0
        {
            return 0;
        }
    } else {
        // Upstream declares this `ir_ref const_addr`;
        // the value is a zend_jit_addr.
        let const_addr = zend_addr_ref_zval(ref_);

        // JIT: ZVAL_COPY_OR_DUP(EX_VAR(opline->result.var), &c->value); (no dup)
        jit_zval_copy(jit, res_addr, MAY_BE_ANY, const_addr, MAY_BE_ANY, true);
    }

    1
}

pub unsafe fn zend_jit_type_check(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> c_int {
    let mask: u32;
    // OP1_ADDR(): OP_ADDR(opline, op1_type, op1).
    let mut op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8).add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };
    let mut res_addr: zend_jit_addr = 0;
    let mut true_label: u32 = -1i32 as u32;
    let mut false_label: u32 = -1i32 as u32;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut true_inputs: ir_ref = IR_UNUSED;
    let mut false_inputs: ir_ref = IR_UNUSED;

    // TODO: support for is_resource() ???
    debug_assert!((*opline).extended_value != MAY_BE_RESOURCE);

    if smart_branch_opcode != 0 && exit_addr.is_null() {
        if smart_branch_opcode == ZEND_JMPZ {
            true_label = target_label2;
            false_label = target_label;
        } else if smart_branch_opcode == ZEND_JMPNZ {
            true_label = target_label;
            false_label = target_label2;
        } else {
            unreachable!() // ZEND_UNREACHABLE()
        }
    } else {
        // RES_ADDR(): OP_ADDR(opline, result_type, result).
        res_addr = if (*opline).result_type == IS_CONST {
            let zv = (opline as *const u8).add((*opline).result.constant as i32 as isize as usize)
                as *const zval;
            zend_addr_const_zval(zv)
        } else {
            zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize)
        };
    }

    if op1_info & MAY_BE_UNDEF != 0 {
        let mut if_def: ir_ref = IR_UNUSED;

        if op1_info & (MAY_BE_ANY | MAY_BE_REF) != 0 {
            if_def = jit_if_not_z_type(jit, op1_addr, IS_UNDEF);
            _ir_if_false_cold(jctx(jit), if_def);
        }

        jit_set_ex_opline(jit, opline);
        // ir_CALL_1 arguments evaluate right-to-left.
        let c = ir_const_u32(jctx(jit), (*opline).op1.var);
        let f = jit_const_func(jit, zend_jit_undefined_op_helper as usize, IR_FASTCALL_FUNC);
        _ir_call_1(jctx(jit), IR_VOID as ir_type, f, c);
        zend_jit_check_exception_undef_result(jit, opline);
        if (*opline).extended_value & MAY_BE_NULL != 0 {
            if !exit_addr.is_null() {
                if smart_branch_opcode == ZEND_JMPNZ {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                } else {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            } else if smart_branch_opcode != 0 {
                true_inputs = _ir_end_list(jctx(jit), true_inputs);
            } else {
                jit_set_z_type_info(jit, res_addr, IS_TRUE as u32);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else {
            if !exit_addr.is_null() {
                if smart_branch_opcode == ZEND_JMPZ {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                } else {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            } else if smart_branch_opcode != 0 {
                false_inputs = _ir_end_list(jctx(jit), false_inputs);
            } else {
                jit_set_z_type_info(jit, res_addr, IS_FALSE as u32);
                if if_def != 0 {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            }
        }

        if if_def != 0 {
            _ir_if_true(jctx(jit), if_def);
            op1_info |= MAY_BE_NULL;
        }
    }

    if op1_info & (MAY_BE_ANY | MAY_BE_REF) != 0 {
        mask = (*opline).extended_value;
        if op1_info & MAY_BE_GUARD == 0 && op1_info & (MAY_BE_ANY - mask) == 0 {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
            if !exit_addr.is_null() {
                if smart_branch_opcode == ZEND_JMPNZ {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                } else if end_inputs != 0 {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            } else if smart_branch_opcode != 0 {
                true_inputs = _ir_end_list(jctx(jit), true_inputs);
            } else {
                jit_set_z_type_info(jit, res_addr, IS_TRUE as u32);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else if op1_info & MAY_BE_GUARD == 0 && op1_info & mask == 0 {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
            if !exit_addr.is_null() {
                if smart_branch_opcode == ZEND_JMPZ {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                } else if end_inputs != 0 {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            } else if smart_branch_opcode != 0 {
                false_inputs = _ir_end_list(jctx(jit), false_inputs);
            } else {
                jit_set_z_type_info(jit, res_addr, IS_FALSE as u32);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else {
            let mut ref_: ir_ref;
            let mut invert = false;
            let type_: u8;

            // switch (mask) -- case order as upstream.
            if mask == MAY_BE_NULL {
                type_ = IS_NULL;
            } else if mask == MAY_BE_FALSE {
                type_ = IS_FALSE;
            } else if mask == MAY_BE_TRUE {
                type_ = IS_TRUE;
            } else if mask == MAY_BE_LONG {
                type_ = IS_LONG;
            } else if mask == MAY_BE_DOUBLE {
                type_ = IS_DOUBLE;
            } else if mask == MAY_BE_STRING {
                type_ = IS_STRING;
            } else if mask == MAY_BE_ARRAY {
                type_ = IS_ARRAY;
            } else if mask == MAY_BE_OBJECT {
                type_ = IS_OBJECT;
            } else if mask == MAY_BE_ANY - MAY_BE_NULL {
                type_ = IS_NULL;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_FALSE {
                type_ = IS_FALSE;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_TRUE {
                type_ = IS_TRUE;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_LONG {
                type_ = IS_LONG;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_DOUBLE {
                type_ = IS_DOUBLE;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_STRING {
                type_ = IS_STRING;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_ARRAY {
                type_ = IS_ARRAY;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_OBJECT {
                type_ = IS_OBJECT;
                invert = true;
            } else if mask == MAY_BE_ANY - MAY_BE_RESOURCE {
                type_ = IS_OBJECT;
                invert = true;
            } else {
                type_ = 0;
            }

            if op1_info & MAY_BE_REF != 0 {
                let mut ref2 = jit_zval_addr(jit, op1_addr);
                ref2 = jit_zval_deref_ref(jit, ref2);
                op1_addr = zend_addr_ref_zval(ref2);
            }
            if type_ == 0 {
                // ir_AND_U32(ir_SHL_U32(ir_CONST_U32(1),
                //   jit_Z_TYPE(..)), ir_CONST_U32(mask))
                // right-to-left.
                let c_mask = ir_const_u32(jctx(jit), mask);
                let t = jit_z_type(jit, op1_addr);
                let c1 = ir_const_u32(jctx(jit), 1);
                let shl = binop(jit, IR_SHL, IR_U32, c1, t);
                ref_ = binop(jit, IR_AND, IR_U32, shl, c_mask);
                if smart_branch_opcode == 0 {
                    let c0 = ir_const_u32(jctx(jit), 0);
                    ref_ = cmpop(jit, IR_NE, ref_, c0);
                }
            } else if invert {
                let c = ir_const_u8(jctx(jit), type_);
                let t = jit_z_type(jit, op1_addr);
                ref_ = cmpop(jit, IR_NE, t, c);
            } else {
                let c = ir_const_u8(jctx(jit), type_);
                let t = jit_z_type(jit, op1_addr);
                ref_ = cmpop(jit, IR_EQ, t, c);
            }

            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);

            if !exit_addr.is_null() {
                let addr = jit_const_addr(jit, exit_addr as usize);
                if smart_branch_opcode == ZEND_JMPZ {
                    _ir_guard(jctx(jit), ref_, addr);
                } else {
                    _ir_guard_not(jctx(jit), ref_, addr);
                }
                if end_inputs != 0 {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            } else if smart_branch_opcode != 0 {
                let if_val = _ir_if(jctx(jit), ref_);
                _ir_if_true(jctx(jit), if_val);
                true_inputs = _ir_end_list(jctx(jit), true_inputs);
                _ir_if_false(jctx(jit), if_val);
                false_inputs = _ir_end_list(jctx(jit), false_inputs);
            } else {
                // ir_ADD_U32(ir_ZEXT_U32(ref),
                //   ir_CONST_U32(IS_FALSE)) right-to-left,
                // before jit_ZVAL_ADDR(res_addr).
                let c = ir_const_u32(jctx(jit), IS_FALSE as u32);
                let zext = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
                let v = binop(jit, IR_ADD, IR_U32, zext, c);
                let dst = jit_zval_addr(jit, res_addr);
                jit_set_z_type_info_ref(jit, dst, v);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        }
    }

    if smart_branch_opcode == 0 || !exit_addr.is_null() {
        if end_inputs != 0 {
            _ir_merge_list(jctx(jit), end_inputs);
        } else if !exit_addr.is_null() && ctx_control(jctx(jit)) == 0 {
            _ir_begin(jctx(jit), IR_UNUSED); /* unreachable block */
        }
    } else {
        _zend_jit_merge_smart_branch_inputs(jit, true_label, false_label, true_inputs, false_inputs);
    }

    1
}

pub unsafe fn zend_jit_isset_isempty_cv(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> c_int {
    // RES_ADDR(): OP_ADDR(opline, result_type, result).
    let mut res_addr = if (*opline).result_type == IS_CONST {
        let zv = (opline as *const u8).add((*opline).result.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize)
    };
    let mut true_label: u32 = -1i32 as u32;
    let mut false_label: u32 = -1i32 as u32;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut true_inputs: ir_ref = IR_UNUSED;
    let mut false_inputs: ir_ref = IR_UNUSED;

    // TODO: support for empty() ???
    debug_assert!((*opline).extended_value != MAY_BE_RESOURCE);

    if smart_branch_opcode != 0 && exit_addr.is_null() {
        if smart_branch_opcode == ZEND_JMPZ {
            true_label = target_label2;
            false_label = target_label;
        } else if smart_branch_opcode == ZEND_JMPNZ {
            true_label = target_label;
            false_label = target_label2;
        } else {
            unreachable!() // ZEND_UNREACHABLE()
        }
    } else {
        // RES_ADDR() again (upstream reassigns the
        // same value; preserved verbatim).
        res_addr = if (*opline).result_type == IS_CONST {
            let zv = (opline as *const u8).add((*opline).result.constant as i32 as isize as usize)
                as *const zval;
            zend_addr_const_zval(zv)
        } else {
            zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize)
        };
    }

    if op1_info & MAY_BE_REF != 0 {
        let mut ref_ = jit_zval_addr(jit, op1_addr);
        ref_ = jit_zval_deref_ref(jit, ref_);
        op1_addr = zend_addr_ref_zval(ref_);
    }

    if op1_info & (MAY_BE_UNDEF | MAY_BE_NULL) == 0 {
        if !exit_addr.is_null() {
            debug_assert!(smart_branch_opcode == ZEND_JMPZ);
        } else if smart_branch_opcode != 0 {
            true_inputs = _ir_end_list(jctx(jit), true_inputs);
        } else {
            jit_set_z_type_info(jit, res_addr, IS_TRUE as u32);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    } else if op1_info & (MAY_BE_ANY - MAY_BE_NULL) == 0 {
        if !exit_addr.is_null() {
            debug_assert!(smart_branch_opcode == ZEND_JMPNZ);
        } else if smart_branch_opcode != 0 {
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        } else {
            jit_set_z_type_info(jit, res_addr, IS_FALSE as u32);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    } else {
        // ir_GT(jit_Z_TYPE(..), ir_CONST_U8(IS_NULL))
        // arguments evaluate right-to-left.
        let c = ir_const_u8(jctx(jit), IS_NULL);
        let t = jit_z_type(jit, op1_addr);
        let ref_ = cmpop(jit, IR_GT, t, c);
        if !exit_addr.is_null() {
            let addr = jit_const_addr(jit, exit_addr as usize);
            if smart_branch_opcode == ZEND_JMPNZ {
                _ir_guard_not(jctx(jit), ref_, addr);
            } else {
                _ir_guard(jctx(jit), ref_, addr);
            }
        } else if smart_branch_opcode != 0 {
            let if_val = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_val);
            true_inputs = _ir_end_list(jctx(jit), true_inputs);
            _ir_if_false(jctx(jit), if_val);
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        } else {
            // ir_ADD_U32(ir_ZEXT_U32(ref),
            //   ir_CONST_U32(IS_FALSE)) right-to-left,
            // before jit_ZVAL_ADDR(res_addr).
            let c = ir_const_u32(jctx(jit), IS_FALSE as u32);
            let zext = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), ref_);
            let v = binop(jit, IR_ADD, IR_U32, zext, c);
            let dst = jit_zval_addr(jit, res_addr);
            jit_set_z_type_info_ref(jit, dst, v);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    }

    if smart_branch_opcode == 0 || !exit_addr.is_null() {
        if end_inputs != 0 {
            _ir_merge_list(jctx(jit), end_inputs);
        }
    } else {
        _zend_jit_merge_smart_branch_inputs(jit, true_label, false_label, true_inputs, false_inputs);
    }

    1
}


// ---- zend_jit_ir.c:8497-8860 (R587 chunk 7 part C:
// ---- the hidden zend_closure typedef copy at
// ---- 8497-8503 as measured offset constants,
// ---- zend_jit_stack_check 8505-8522 -- just before
// ---- the part-C range start 8524, included here
// ---- since it is the first function named for part
// ---- C and part B ends at 8493 --,
// ---- zend_jit_free_trampoline,
// ---- zend_jit_push_call_frame, zend_jit_func_guard,
// ---- zend_jit_init_fcall_guard). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module, after parts A and B (C source order).
// ---- Nothing here enables JIT.
//
// New constants (zend_vm_opcodes.h / zend_compile.h /
// zend_types.h measured, offsetof probe against the
// php-src headers 2026-12-24):
// ZEND_INIT_FCALL=61, ZEND_INIT_METHOD_CALL=112,
// ZEND_INIT_STATIC_METHOD_CALL=113 (u8; module opcode
// constants are u8), ZEND_ACC_IMMUTABLE=1<<7,
// ZEND_ACC_FAKE_CLOSURE=1<<23,
// ZEND_CALL_HAS_THIS=IS_OBJECT_EX=776
// (IS_OBJECT | refcounted<<8 | collectable<<8),
// ZEND_CALL_RELEASE_THIS=1<<21,
// ZEND_CALL_CLOSURE=1<<22, ZEND_CALL_DYNAMIC=1<<25,
// ZEND_CALL_NESTED_FUNCTION=0 (ZEND_CALL_FUNCTION |
// ZEND_CALL_NESTED, both 0), ZEND_CALL_FRAME_SLOT=5
// (sizeof(zend_execute_data)=80 / sizeof(zval)=16).
// New measured field offsets (usize): EG(vm_stack_top)
// =480, EG(vm_stack_end)=488 (executor_globals sizeof
// 2008, exception@960 already known);
// zend_execute_data This/This.value.ptr=32 (existing
// EX_THIS_OFFSET), This.u1.type_info=40,
// This.u2.num_args=44 (func=24, prev_execute_data=48
// already known); zend_function/zend_op_array
// type=0, common.fn_flags=4 (existing
// FUNC_TYPE_OFFSET/FUNC_FN_FLAGS_OFFSET),
// common.function_name=8, op_array.num_args=32,
// op_array.T=72, op_array.last_var=92,
// op_array.opcodes=104 (sizeof 256);
// zend_closure (hidden typedef copy, sizeof 344,
// zend_object std sizeof 56) func=56, func.type=56,
// func.common.fn_flags=60, func.op_array.num_args=88,
// func.op_array.last_var=148, func.op_array.T=128,
// this_ptr/this_ptr.value.ptr=312,
// this_ptr.u1.v.type=320, called_scope=328,
// orig_internal_handler=336 (unused here);
// zend_internal_function handler=88 (only the
// ZEND_WIN32 branch of zend_jit_func_guard, not
// compiled on this target, so no constant emitted).
// Import additions needed in the module's
// crate::ext_opcache_jit_ir use list: IR_UGE, IR_MIN,
// IR_COPY_HARD (ir_UGE is cmpop(jit, IR_UGE, ..),
// ir_MIN_U32 is binop(jit, IR_MIN, IR_U32, ..),
// ir_HARD_COPY_A is ir_emit2(IR_OPT(IR_COPY, IR_ADDR),
// .., IR_COPY_HARD); IR_AND/IR_OR/IR_SUB/IR_ADD/
// IR_MUL/IR_SEXT/IR_EQ/IR_ADDR/IR_U8/IR_U32/IR_VOID/
// IR_UNUSED/IR_NULL/IR_COPY and _ir_call_1/2,
// _ir_if/_true/_false/_false_cold, _ir_end,
// _ir_guard, _ir_phi_2, _ir_load, _ir_store,
// ir_const_u8/u32, ir_fold1, ir_emit2, ir_opt are
// already imported; ir_AND_U8/U32, ir_OR_U32,
// ir_SUB_U32/A, ir_ADD_A, ir_MUL_U32 are
// binop(jit, IR_AND/IR_OR/IR_SUB/IR_ADD/IR_MUL,
// IR_U8/IR_U32/IR_ADDR, ..), ir_SEXT_A is
// ir_fold1(IR_OPT(IR_SEXT, IR_ADDR)), ir_LOAD_U8/U32/A
// are _ir_load(IR_U8/IR_U32/IR_ADDR), ir_STORE is
// _ir_store, ir_IF/ir_IF_TRUE/ir_IF_FALSE/
// ir_IF_FALSE_cold/ir_END are the _ir_* functions,
// ir_GUARD is _ir_guard, ir_PHI_2 is _ir_phi_2,
// ir_ADD_OFFSET is jit_add_offset, ir_MERGE_WITH is
// merge_with, ir_MERGE_WITH_EMPTY_TRUE/FALSE are
// merge_with_empty_true/false).
// ir_CONST_ADDR is jit_const_addr (the macro is
// redefined at zend_jit_ir.c:94 to jit_CONST_ADDR,
// the addr_hash-cached form), as in chunks 2-5;
// chunk 6 used the raw ir_const_addr for exit
// addresses instead -- flagging the discrepancy for
// the splice probe, this part follows the macro.
// New extern "C" real symbol: zend_accel_in_shm
// (*mut c_void) -> bool (zend_shared_alloc.h:161;
// called at JIT-compile time by
// zend_jit_init_fcall_guard).
// New loud abort stubs via jit_deferred_abort!
// (zend_jit_helpers.c bodies land with the helpers
// chunk; builders only take their addresses):
// zend_jit_free_trampoline_helper (helpers:3453),
// zend_jit_extend_stack_helper (helpers:296),
// zend_jit_int_extend_stack_helper (helpers:304),
// zend_jit_init_func_run_time_cache_helper
// (helpers:43; returns zend_op_array* upstream, the
// call site here discards it with IR_VOID).
// zend_vm_calc_used_stack (zend_execute.h:362-371,
// static inline) is translated verbatim below since
// zend_jit_push_call_frame calls it at JIT-compile
// time. ZEND_OBSERVER_ENABLED (zend_observer.h:47)
// is (zend_observer_fcall_op_array_extension != -1),
// read inline; that extern static already exists in
// the module (chunk 5).
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with, merge_with_empty_true,
// merge_with_empty_false, jit_const_addr,
// jit_const_func (+IR_FASTCALL_FUNC), jit_eg,
// jit_call, jit_ex, jit_ip, jit_store_ip,
// jit_add_offset, jit_set_ex_opline, jit_gc_addref,
// zend_jit_start_reuse_ip,
// zend_jit_trace_get_exit_point (existing loud abort
// stub; stack_check / push_call_frame hot-trace path
// / init_fcall_guard cannot run until the trace
// chunk), zend_jit_trace_get_exit_addr, func_type,
// func_fn_flags, jit_globals.trigger, (*jit).trace
// exit_info poly_func/poly_this ref_ fields, zend_op
// fields opcode/op1_type/op2_type/extended_value,
// zend_op_array view fields t/last_var/opcodes.
// View gaps (offsets above are measured; no field
// invented): the zend_op_array view has no num_args
// (would sit at 32, in the current _pad0) and the
// zend_function union view has no common member
// (function_name at 8), so compile-time reads go
// through the offset constants, func_type /
// func_fn_flags style; there is no zend_closure or
// zend_execute_data view at all, only offsets, as
// with jit_CALL/jit_EX in earlier chunks. Splice may
// instead add num_args/function_name fields to the
// views and drop the raw reads.
// Evaluation order: nested builder macros follow the
// module's gcc right-to-left convention (const/func/
// exit-address arguments materialised before the
// left-hand load/lval argument, right operand's load
// chain before the left operand is combined), as in
// chunks 3-6.
// Open points / preserved upstream quirks:
//   - zend_jit_push_call_frame's op_array parameter
//     is unused upstream; kept as _op_array.
//   - The unknown-func used_stack comment says
//     used_stack += (last_var + T - MIN(num_args,
//     num_args)) * sizeof(zval), but the code
//     computes (MIN - last_var - T) * sizeof(zval)
//     and subtracts it; preserved verbatim.
//   - Hot-trace INIT_METHOD_CALL skips the initial
//     This.u1.type_info store and later stores only
//     ZEND_CALL_HAS_THIS[_RELEASE_THIS] (no OR, no
//     IS_UNDEF/NESTED bits); preserved verbatim.
//   - The _WIN32 if (0) branches (push_call_frame
//     internal-fcall test) and the ZEND_WIN32
//     handler guard (func_guard) are not compiled on
//     this target, exactly as in the C build.
//   - OPTIMIZE_FOR_SIZE == 0 in this build, so
//     top = rx; the ir_emit2 LOAD alternative is
//     preprocessor-dead and kept as a comment only.
//   - zend_jit_trace_get_exit_point returns uint32_t
//     upstream although the C locals here are
//     int32_t; kept as u32 to match the existing
//     zend_jit_trace_get_exit_addr(u32), as in
//     chunk 5.
//   - ir_CONST_ADDR(used_stack) with used_stack == 0
//     would yield IR_NULL via jit_const_addr, as in
//     C; not special-cased.

pub const ZEND_INIT_FCALL: u8 = 61;
pub const ZEND_INIT_METHOD_CALL: u8 = 112;
pub const ZEND_INIT_STATIC_METHOD_CALL: u8 = 113;
pub const ZEND_ACC_IMMUTABLE: u32 = 1 << 7;
pub const ZEND_ACC_FAKE_CLOSURE: u32 = 1 << 23;
// ZEND_CALL_HAS_THIS == IS_OBJECT_EX (zend_compile.h:637,
// zend_types.h:854).
pub const ZEND_CALL_HAS_THIS: u32 = 776;
pub const ZEND_CALL_RELEASE_THIS: u32 = 1 << 21;
pub const ZEND_CALL_CLOSURE: u32 = 1 << 22;
pub const ZEND_CALL_DYNAMIC: u32 = 1 << 25;
// ZEND_CALL_FUNCTION | ZEND_CALL_NESTED, both 0.
pub const ZEND_CALL_NESTED_FUNCTION: u32 = 0;
// (sizeof(zend_execute_data) + sizeof(zval) - 1) /
// sizeof(zval) == 80 / 16.
pub const ZEND_CALL_FRAME_SLOT: u32 = 5;

// executor_globals field offsets (measured offsetof).
pub const EG_VM_STACK_TOP_OFFSET: usize = 480;
pub const EG_VM_STACK_END_OFFSET: usize = 488;
// zend_execute_data field offsets (measured);
// This/This.value.ptr is the existing EX_THIS_OFFSET.
pub const EX_THIS_TYPE_INFO_OFFSET: usize = 40;
pub const EX_THIS_NUM_ARGS_OFFSET: usize = 44;
// zend_function / zend_op_array field offsets
// (measured); type/fn_flags are the existing
// FUNC_TYPE_OFFSET/FUNC_FN_FLAGS_OFFSET.
pub const FUNC_FUNCTION_NAME_OFFSET: usize = 8;
pub const OP_ARRAY_NUM_ARGS_OFFSET: usize = 32;
pub const OP_ARRAY_T_OFFSET: usize = 72;
pub const OP_ARRAY_LAST_VAR_OFFSET: usize = 92;
pub const OP_ARRAY_OPCODES_OFFSET: usize = 104;
// zend_closure field offsets (measured; hidden
// typedef copy at zend_jit_ir.c:8497-8503).
pub const CLOSURE_FUNC_OFFSET: usize = 56;
pub const CLOSURE_FUNC_TYPE_OFFSET: usize = 56;
pub const CLOSURE_FUNC_FN_FLAGS_OFFSET: usize = 60;
pub const CLOSURE_FUNC_NUM_ARGS_OFFSET: usize = 88;
pub const CLOSURE_FUNC_LAST_VAR_OFFSET: usize = 148;
pub const CLOSURE_FUNC_T_OFFSET: usize = 128;
pub const CLOSURE_THIS_PTR_OFFSET: usize = 312;
pub const CLOSURE_THIS_PTR_VALUE_PTR_OFFSET: usize = 312;
pub const CLOSURE_THIS_PTR_TYPE_OFFSET: usize = 320;
pub const CLOSURE_CALLED_SCOPE_OFFSET: usize = 328;

extern "C" {
    fn zend_accel_in_shm(ptr: *mut c_void) -> bool;
}

// zend_jit_helpers.c bodies land with the helpers
// chunk; loud abort stubs until then (round-582
// pattern), never silent no-ops. The builders below
// only take their addresses as IR constants.
jit_deferred_abort!(zend_jit_free_trampoline_helper);
jit_deferred_abort!(zend_jit_extend_stack_helper);
jit_deferred_abort!(zend_jit_int_extend_stack_helper);
jit_deferred_abort!(zend_jit_init_func_run_time_cache_helper);

// func->common.function_name raw read at the measured
// offset (the zend_function view has no common
// member), func_type/func_fn_flags style.
unsafe fn func_function_name(func: *const zend_function) -> *const c_void {
    *((func as *const u8).add(FUNC_FUNCTION_NAME_OFFSET) as *const *const c_void)
}

// zend_vm_calc_used_stack (zend_execute.h:362-371).
pub unsafe fn zend_vm_calc_used_stack(num_args: u32, func: *mut zend_function) -> u32 {
    // func->common.T is op_array.T (common prefix).
    let mut used_stack = ZEND_CALL_FRAME_SLOT
        .wrapping_add(num_args)
        .wrapping_add((*func).op_array.t);
    // ZEND_USER_CODE(func->type): type != internal.
    if func_type(func) != ZEND_INTERNAL_FUNCTION {
        // func->op_array.last_var -
        // MIN(func->op_array.num_args, num_args); the
        // view has no num_args field, raw read at 32.
        let func_num_args =
            *((func as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32);
        used_stack = used_stack.wrapping_add(
            ((*func).op_array.last_var as u32)
                .wrapping_sub(::core::cmp::min(func_num_args, num_args)),
        );
    }
    used_stack.wrapping_mul(::core::mem::size_of::<zval>() as u32)
}

pub unsafe fn zend_jit_stack_check(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    used_stack: u32,
) -> c_int {
    let exit_point = zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
    let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

    if exit_addr.is_null() {
        return 0;
    }

    // JIT: if (EG(vm_stack_end) - EG(vm_stack_top) < used_stack)
    // ir_GUARD(ir_UGE(ir_SUB_A(ir_LOAD_A(jit_EG(..)),
    //   ir_LOAD_A(jit_EG(..))), ir_CONST_ADDR(..)),
    //   ir_CONST_ADDR(exit_addr)) right-to-left.
    let exit_ref = jit_const_addr(jit, exit_addr as usize);
    let used_ref = jit_const_addr(jit, used_stack as usize);
    let top_addr = jit_eg(jit, EG_VM_STACK_TOP_OFFSET);
    let top = _ir_load(jctx(jit), IR_ADDR as ir_type, top_addr);
    let end_addr = jit_eg(jit, EG_VM_STACK_END_OFFSET);
    let end = _ir_load(jctx(jit), IR_ADDR as ir_type, end_addr);
    let diff = binop(jit, IR_SUB, IR_ADDR, end, top);
    let cond = cmpop(jit, IR_UGE, diff, used_ref);
    _ir_guard(jctx(jit), cond, exit_ref);

    1
}

pub unsafe fn zend_jit_free_trampoline(jit: *mut zend_jit_ctx, func: ir_ref) -> c_int {
    // JIT: if (UNEXPECTED(func->common.fn_flags & ZEND_ACC_CALL_VIA_TRAMPOLINE))
    // ir_IF(ir_AND_U32(ir_LOAD_U32(ir_ADD_OFFSET(..)),
    //   ir_CONST_U32(..))) right-to-left.
    let c = ir_const_u32(jctx(jit), ZEND_ACC_CALL_VIA_TRAMPOLINE);
    let a = jit_add_offset(jit, func, FUNC_FN_FLAGS_OFFSET);
    let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
    let and = binop(jit, IR_AND, IR_U32, flags, c);
    let if_trampoline = _ir_if(jctx(jit), and);

    _ir_if_true(jctx(jit), if_trampoline);
    // ir_CALL_1 arguments evaluate right-to-left.
    let f = jit_const_func(
        jit,
        zend_jit_free_trampoline_helper as usize,
        IR_FASTCALL_FUNC,
    );
    _ir_call_1(jctx(jit), IR_VOID as ir_type, f, func);
    merge_with_empty_false(jit, if_trampoline);

    1
}

pub unsafe fn zend_jit_push_call_frame(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    _op_array: *const zend_op_array,
    func: *mut zend_function,
    is_closure: bool,
    delayed_fetch_this: bool,
    checked_stack: c_int,
    func_ref: ir_ref,
    this_ref: ir_ref,
) -> c_int {
    let mut used_stack: u32;
    let mut used_stack_ref: ir_ref = IR_UNUSED;
    let mut stack_check = true;
    let mut rx: ir_ref = IR_UNUSED;
    let mut ref_: ir_ref = IR_UNUSED;
    let mut top: ir_ref = IR_UNUSED;
    let mut if_enough_stack: ir_ref = IR_UNUSED;
    let mut cold_path: ir_ref = IR_UNUSED;

    debug_assert!(func_ref != IR_NULL);
    if !func.is_null() {
        used_stack = zend_vm_calc_used_stack((*opline).extended_value, func);
        if (used_stack as c_int) <= checked_stack {
            stack_check = false;
        }
        used_stack_ref = jit_const_addr(jit, used_stack as usize);
    } else {
        let num_args_ref: ir_ref;
        let mut if_internal_func: ir_ref = IR_UNUSED;
        let func_type_offset: usize = if is_closure {
            CLOSURE_FUNC_TYPE_OFFSET
        } else {
            FUNC_TYPE_OFFSET
        };

        // ZEND_OBSERVER_ENABLED is
        // (zend_observer_fcall_op_array_extension != -1).
        used_stack = ((ZEND_CALL_FRAME_SLOT
            .wrapping_add((*opline).extended_value)
            .wrapping_add((zend_observer_fcall_op_array_extension != -1) as u32))
            as usize)
            .wrapping_mul(::core::mem::size_of::<zval>()) as u32;
        used_stack_ref = jit_const_addr(jit, used_stack as usize);
        // ir_HARD_COPY_A(used_stack_ref): load constant once
        used_stack_ref = ir_emit2(
            jctx(jit),
            ir_opt(IR_COPY as u32, IR_ADDR as u32),
            used_stack_ref,
            IR_COPY_HARD,
        );

        // JIT: if (EXPECTED(ZEND_USER_CODE(func->type))) {
        let a = jit_add_offset(jit, func_ref, func_type_offset);
        let tmp = _ir_load(jctx(jit), IR_U8 as ir_type, a);
        // ir_IF(ir_AND_U8(tmp, ir_CONST_U8(1)))
        // right-to-left.
        let c = ir_const_u8(jctx(jit), 1);
        let and = binop(jit, IR_AND, IR_U8, tmp, c);
        if_internal_func = _ir_if(jctx(jit), and);
        _ir_if_false(jctx(jit), if_internal_func);

        // JIT: used_stack += (func->op_array.last_var + func->op_array.T - MIN(func->op_array.num_args, num_args)) * sizeof(zval);
        // (the code computes MIN - last_var - T and
        // subtracts it below; preserved verbatim)
        num_args_ref = ir_const_u32(jctx(jit), (*opline).extended_value);
        if !is_closure {
            // ir_SUB_U32(ir_SUB_U32(ir_MIN_U32(
            //   num_args_ref, ir_LOAD_U32(..num_args)),
            //   ir_LOAD_U32(..last_var)),
            //   ir_LOAD_U32(..T)) right-to-left: T load,
            // last_var load, num_args load, then combine.
            let a = jit_add_offset(jit, func_ref, OP_ARRAY_T_OFFSET);
            let t = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let a = jit_add_offset(jit, func_ref, OP_ARRAY_LAST_VAR_OFFSET);
            let last_var = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let a = jit_add_offset(jit, func_ref, OP_ARRAY_NUM_ARGS_OFFSET);
            let num_args = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let min = binop(jit, IR_MIN, IR_U32, num_args_ref, num_args);
            let sub = binop(jit, IR_SUB, IR_U32, min, last_var);
            ref_ = binop(jit, IR_SUB, IR_U32, sub, t);
        } else {
            let a = jit_add_offset(jit, func_ref, CLOSURE_FUNC_T_OFFSET);
            let t = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let a = jit_add_offset(jit, func_ref, CLOSURE_FUNC_LAST_VAR_OFFSET);
            let last_var = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let a = jit_add_offset(jit, func_ref, CLOSURE_FUNC_NUM_ARGS_OFFSET);
            let num_args = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let min = binop(jit, IR_MIN, IR_U32, num_args_ref, num_args);
            let sub = binop(jit, IR_SUB, IR_U32, min, last_var);
            ref_ = binop(jit, IR_SUB, IR_U32, sub, t);
        }
        // ir_MUL_U32(ref, ir_CONST_U32(sizeof(zval)))
        // right-to-left.
        let c = ir_const_u32(jctx(jit), ::core::mem::size_of::<zval>() as u32);
        ref_ = binop(jit, IR_MUL, IR_U32, ref_, c);
        if ::core::mem::size_of::<*mut c_void>() == 8 {
            // ir_SEXT_A(ref)
            ref_ = ir_fold1(jctx(jit), ir_opt(IR_SEXT as u32, IR_ADDR as u32), ref_);
        }
        ref_ = binop(jit, IR_SUB, IR_ADDR, used_stack_ref, ref_);

        merge_with_empty_true(jit, if_internal_func);
        used_stack_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref_, used_stack_ref);
    }

    zend_jit_start_reuse_ip(jit);

    // JIT: if (UNEXPECTED(used_stack > (size_t)(((char*)EG(vm_stack_end)) - (char*)call))) {
    let eg = jit_eg(jit, EG_VM_STACK_TOP_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
    jit_store_ip(jit, val);

    if stack_check {
        // JIT: Check Stack Overflow
        // ir_UGE(ir_SUB_A(ir_LOAD_A(jit_EG(vm_stack_end)),
        //   jit_IP(jit)), used_stack_ref) right-to-left.
        let ip = jit_ip(jit);
        let eg = jit_eg(jit, EG_VM_STACK_END_OFFSET);
        let end = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
        let diff = binop(jit, IR_SUB, IR_ADDR, end, ip);
        ref_ = cmpop(jit, IR_UGE, diff, used_stack_ref);

        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
            let may_be_trampoline =
                func.is_null() && (*opline).opcode == ZEND_INIT_METHOD_CALL;
            let exit_point = zend_jit_trace_get_exit_point(
                opline,
                if may_be_trampoline {
                    ZEND_JIT_EXIT_TO_VM | ZEND_JIT_EXIT_METHOD_CALL
                } else {
                    ZEND_JIT_EXIT_TO_VM
                },
            );
            let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

            if exit_addr.is_null() {
                return 0;
            }

            if may_be_trampoline {
                (*(*(*jit).trace).exit_info.add(exit_point as usize))
                    .poly_func
                    .ref_ = func_ref;
                (*(*(*jit).trace).exit_info.add(exit_point as usize))
                    .poly_this
                    .ref_ = this_ref;
            }

            // ir_GUARD(ref, ir_CONST_ADDR(exit_addr))
            // right-to-left.
            let addr = jit_const_addr(jit, exit_addr as usize);
            _ir_guard(jctx(jit), ref_, addr);
        } else {
            if_enough_stack = _ir_if(jctx(jit), ref_);
            _ir_if_false_cold(jctx(jit), if_enough_stack);

            // Non-_WIN32 branch (the _WIN32 form is
            // if (0), not compiled on this target).
            if (*opline).opcode == ZEND_INIT_FCALL
                && !func.is_null()
                && func_type(func) == ZEND_INTERNAL_FUNCTION
            {
                jit_set_ex_opline(jit, opline);
                // ir_CALL_1 arguments evaluate
                // right-to-left.
                let f = jit_const_func(
                    jit,
                    zend_jit_int_extend_stack_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_1(jctx(jit), IR_ADDR as ir_type, f, used_stack_ref);
            } else {
                if !is_closure {
                    ref_ = func_ref;
                } else {
                    ref_ = jit_add_offset(jit, func_ref, CLOSURE_FUNC_OFFSET);
                }
                jit_set_ex_opline(jit, opline);
                // ir_CALL_2 arguments evaluate
                // right-to-left.
                let f = jit_const_func(
                    jit,
                    zend_jit_extend_stack_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    f,
                    used_stack_ref,
                    ref_,
                );
            }
            jit_store_ip(jit, ref_);

            cold_path = _ir_end(jctx(jit));
            _ir_if_true(jctx(jit), if_enough_stack);
        }
    }

    ref_ = jit_eg(jit, EG_VM_STACK_TOP_OFFSET);
    rx = jit_ip(jit);
    // !OPTIMIZE_FOR_SIZE (this build): top = rx, the
    // longer but faster form; the OPTIMIZE_FOR_SIZE
    // alternative re-emits the load via
    // jit->ctx.control = ir_emit2(&jit->ctx,
    // IR_OPT(IR_LOAD, IR_ADDR), jit->ctx.control, ref)
    // and is preprocessor-dead here.
    top = rx;
    // ir_STORE(ref, ir_ADD_A(top, used_stack_ref))
    // right-to-left.
    let sum = binop(jit, IR_ADD, IR_ADDR, top, used_stack_ref);
    _ir_store(jctx(jit), ref_, sum);

    // JIT: zend_vm_init_call_frame(call, call_info, func, num_args, called_scope, object);
    if jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
        || (*opline).opcode != ZEND_INIT_METHOD_CALL
    {
        // JIT: ZEND_SET_CALL_INFO(call, 0, call_info);
        // ir_STORE(jit_CALL(rx, This.u1.type_info),
        //   ir_CONST_U32(IS_UNDEF |
        //   ZEND_CALL_NESTED_FUNCTION)) right-to-left.
        let v = ir_const_u32(
            jctx(jit),
            (IS_UNDEF as u32) | ZEND_CALL_NESTED_FUNCTION,
        );
        let a = jit_call(jit, rx, EX_THIS_TYPE_INFO_OFFSET);
        _ir_store(jctx(jit), a, v);
    }
    // Non-_WIN32 branch (the _WIN32 form is if (0),
    // not compiled on this target).
    if (*opline).opcode == ZEND_INIT_FCALL
        && !func.is_null()
        && func_type(func) == ZEND_INTERNAL_FUNCTION
    {
        if cold_path != IR_UNUSED {
            merge_with(jit, cold_path);
            rx = jit_ip(jit);
        }

        // JIT: call->func = func;
        let a = jit_call(jit, rx, EX_FUNC_OFFSET);
        _ir_store(jctx(jit), a, func_ref);
    } else {
        if !is_closure {
            // JIT: call->func = func;
            let a = jit_call(jit, rx, EX_FUNC_OFFSET);
            _ir_store(jctx(jit), a, func_ref);
        } else {
            // JIT: call->func = &closure->func;
            // ir_STORE(jit_CALL(rx, func),
            //   ir_ADD_OFFSET(func_ref,
            //   offsetof(zend_closure, func)))
            // right-to-left.
            let v = jit_add_offset(jit, func_ref, CLOSURE_FUNC_OFFSET);
            let a = jit_call(jit, rx, EX_FUNC_OFFSET);
            _ir_store(jctx(jit), a, v);
        }
        if cold_path != IR_UNUSED {
            merge_with(jit, cold_path);
            rx = jit_ip(jit);
        }
    }
    if (*opline).opcode == ZEND_INIT_METHOD_CALL {
        // JIT: Z_PTR(call->This) = obj;
        debug_assert!(this_ref != IR_NULL);
        let a = jit_call(jit, rx, EX_THIS_OFFSET);
        _ir_store(jctx(jit), a, this_ref);
        if (*opline).op1_type == IS_UNUSED || delayed_fetch_this {
            // JIT: call->call_info |= ZEND_CALL_HAS_THIS;
            ref_ = jit_call(jit, rx, EX_THIS_TYPE_INFO_OFFSET);
            if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
                let v = ir_const_u32(jctx(jit), ZEND_CALL_HAS_THIS);
                _ir_store(jctx(jit), ref_, v);
            } else {
                // ir_STORE(ref, ir_OR_U32(
                //   ir_LOAD_U32(ref),
                //   ir_CONST_U32(ZEND_CALL_HAS_THIS)))
                // right-to-left.
                let c = ir_const_u32(jctx(jit), ZEND_CALL_HAS_THIS);
                let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
                let v = binop(jit, IR_OR, IR_U32, cur, c);
                _ir_store(jctx(jit), ref_, v);
            }
        } else {
            if (*opline).op1_type == IS_CV {
                // JIT: GC_ADDREF(obj);
                jit_gc_addref(jit, this_ref);
            }

            // JIT: call->call_info |= ZEND_CALL_HAS_THIS | ZEND_CALL_RELEASE_THIS;
            ref_ = jit_call(jit, rx, EX_THIS_TYPE_INFO_OFFSET);
            if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
                let v = ir_const_u32(
                    jctx(jit),
                    ZEND_CALL_HAS_THIS | ZEND_CALL_RELEASE_THIS,
                );
                _ir_store(jctx(jit), ref_, v);
            } else {
                let c = ir_const_u32(
                    jctx(jit),
                    ZEND_CALL_HAS_THIS | ZEND_CALL_RELEASE_THIS,
                );
                let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
                let v = binop(jit, IR_OR, IR_U32, cur, c);
                _ir_store(jctx(jit), ref_, v);
            }
        }
    } else if (*opline).opcode == ZEND_INIT_STATIC_METHOD_CALL {
        // JIT: Z_CE(call->This) = called_scope;
        let a = jit_call(jit, rx, EX_THIS_OFFSET);
        _ir_store(jctx(jit), a, this_ref);
    } else if !is_closure {
        // JIT: Z_CE(call->This) = called_scope;
        let a = jit_call(jit, rx, EX_THIS_OFFSET);
        _ir_store(jctx(jit), a, IR_NULL);
    } else {
        let mut object_or_called_scope: ir_ref;
        let mut call_info: ir_ref;
        let call_info2: ir_ref;
        let object: ir_ref;
        let if_cond: ir_ref;
        let mut if_cond_user: ir_ref = IR_UNUSED;

        if (*opline).op2_type == IS_CV {
            // JIT: GC_ADDREF(closure);
            jit_gc_addref(jit, func_ref);
        }

        // JIT: RX(object_or_called_scope) = closure->called_scope;
        let a = jit_add_offset(jit, func_ref, CLOSURE_CALLED_SCOPE_OFFSET);
        object_or_called_scope = _ir_load(jctx(jit), IR_ADDR as ir_type, a);

        // JIT: call_info = ZEND_CALL_NESTED_FUNCTION | ZEND_CALL_DYNAMIC | ZEND_CALL_CLOSURE |
        //      (closure->func->common.fn_flags & ZEND_ACC_FAKE_CLOSURE);
        // ir_OR_U32(ir_AND_U32(ir_LOAD_U32(
        //   ir_ADD_OFFSET(..)), ir_CONST_U32(..)),
        //   ir_CONST_U32(..)) right-to-left.
        let c = ir_const_u32(
            jctx(jit),
            ZEND_CALL_NESTED_FUNCTION | ZEND_CALL_DYNAMIC | ZEND_CALL_CLOSURE,
        );
        let c2 = ir_const_u32(jctx(jit), ZEND_ACC_FAKE_CLOSURE);
        let a = jit_add_offset(jit, func_ref, CLOSURE_FUNC_FN_FLAGS_OFFSET);
        let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
        let and = binop(jit, IR_AND, IR_U32, flags, c2);
        call_info = binop(jit, IR_OR, IR_U32, and, c);
        // JIT: if (Z_TYPE(closure->this_ptr) != IS_UNDEF) {
        let a = jit_add_offset(jit, func_ref, CLOSURE_THIS_PTR_TYPE_OFFSET);
        let t = _ir_load(jctx(jit), IR_U8 as ir_type, a);
        if_cond = _ir_if(jctx(jit), t);
        _ir_if_true(jctx(jit), if_cond);

        // JIT: call_info |= ZEND_CALL_HAS_THIS;
        // ir_OR_U32(call_info,
        //   ir_CONST_U32(ZEND_CALL_HAS_THIS))
        // right-to-left.
        let c = ir_const_u32(jctx(jit), ZEND_CALL_HAS_THIS);
        call_info2 = binop(jit, IR_OR, IR_U32, call_info, c);

        // JIT: object_or_called_scope = Z_OBJ(closure->this_ptr);
        let a = jit_add_offset(jit, func_ref, CLOSURE_THIS_PTR_VALUE_PTR_OFFSET);
        object = _ir_load(jctx(jit), IR_ADDR as ir_type, a);

        merge_with_empty_false(jit, if_cond);
        call_info = _ir_phi_2(jctx(jit), IR_U32 as ir_type, call_info2, call_info);
        object_or_called_scope = _ir_phi_2(
            jctx(jit),
            IR_ADDR as ir_type,
            object,
            object_or_called_scope,
        );

        // JIT: ZEND_SET_CALL_INFO(call, 0, call_info);
        ref_ = jit_call(jit, rx, EX_THIS_TYPE_INFO_OFFSET);
        // ir_STORE(ref, ir_OR_U32(ir_LOAD_U32(ref),
        //   call_info)) right-to-left.
        let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
        let v = binop(jit, IR_OR, IR_U32, cur, call_info);
        _ir_store(jctx(jit), ref_, v);

        // JIT: Z_PTR(call->This) = object_or_called_scope;
        let a = jit_call(jit, rx, EX_THIS_OFFSET);
        _ir_store(jctx(jit), a, object_or_called_scope);

        if func.is_null() {
            // JIT: if (closure->func.common.type & ZEND_USER_FUNCTION)
            let a = jit_add_offset(jit, func_ref, CLOSURE_FUNC_TYPE_OFFSET);
            let type_ = _ir_load(jctx(jit), IR_U8 as ir_type, a);
            // ir_IF(ir_AND_U8(type,
            //   ir_CONST_U8(ZEND_USER_FUNCTION)))
            // right-to-left.
            let c = ir_const_u8(jctx(jit), ZEND_USER_FUNCTION);
            let and = binop(jit, IR_AND, IR_U8, type_, c);
            if_cond_user = _ir_if(jctx(jit), and);
            _ir_if_true(jctx(jit), if_cond_user);
        }

        if func.is_null() || func_type(func) == ZEND_USER_FUNCTION {
            // JIT: zend_jit_init_func_run_time_cache_helper(closure->func);
            // ir_CALL_1 arguments evaluate
            // right-to-left: the ir_ADD_OFFSET
            // argument before ir_CONST_FC_FUNC.
            let arg = jit_add_offset(jit, func_ref, CLOSURE_FUNC_OFFSET);
            let f = jit_const_func(
                jit,
                zend_jit_init_func_run_time_cache_helper as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);
        }

        if func.is_null() {
            merge_with_empty_false(jit, if_cond_user);
        }
    }

    // JIT: ZEND_CALL_NUM_ARGS(call) = num_args;
    // ir_STORE(jit_CALL(rx, This.u2.num_args),
    //   ir_CONST_U32(opline->extended_value))
    // right-to-left.
    let v = ir_const_u32(jctx(jit), (*opline).extended_value);
    let a = jit_call(jit, rx, EX_THIS_NUM_ARGS_OFFSET);
    _ir_store(jctx(jit), a, v);

    1
}

pub unsafe fn zend_jit_func_guard(
    jit: *mut zend_jit_ctx,
    func_ref: ir_ref,
    func: *const zend_function,
    exit_addr: *const c_void,
) -> c_int {
    if func_type(func) == ZEND_USER_FUNCTION
        && (func_fn_flags(func) & ZEND_ACC_IMMUTABLE == 0
            || func_fn_flags(func) & ZEND_ACC_CLOSURE != 0
            || func_function_name(func).is_null())
    {
        let opcodes = (*func).op_array.opcodes;

        // JIT: if (call->func.op_array.opcodes != opcodes) goto exit_addr;
        // ir_GUARD(ir_EQ(ir_LOAD_A(ir_ADD_OFFSET(..)),
        //   ir_CONST_ADDR(opcodes)),
        //   ir_CONST_ADDR(exit_addr)) right-to-left.
        let exit_ref = jit_const_addr(jit, exit_addr as usize);
        let opcodes_ref = jit_const_addr(jit, opcodes as usize);
        let a = jit_add_offset(jit, func_ref, OP_ARRAY_OPCODES_OFFSET);
        let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        let eq = cmpop(jit, IR_EQ, loaded, opcodes_ref);
        _ir_guard(jctx(jit), eq, exit_ref);
    // The ZEND_WIN32 else-if (internal-function
    // handler guard, offsetof(zend_internal_function,
    // handler) == 88) is not compiled on this target,
    // exactly as in the C build.
    } else {
        // JIT: if (call->func != func) goto exit_addr;
        // ir_GUARD(ir_EQ(func_ref, ir_CONST_ADDR(func)),
        //   ir_CONST_ADDR(exit_addr)) right-to-left.
        let exit_ref = jit_const_addr(jit, exit_addr as usize);
        let func_const = jit_const_addr(jit, func as usize);
        let eq = cmpop(jit, IR_EQ, func_ref, func_const);
        _ir_guard(jctx(jit), eq, exit_ref);
    }

    1
}

pub unsafe fn zend_jit_init_fcall_guard(
    jit: *mut zend_jit_ctx,
    mut level: u32,
    func: *const zend_function,
    to_opline: *const zend_op,
) -> c_int {
    let exit_point: u32;
    let exit_addr: *const c_void;
    let mut call: ir_ref;

    if func_type(func) == ZEND_USER_FUNCTION
        && !zend_accel_in_shm((*func).op_array.opcodes as *mut c_void)
    {
        /* op_array and op_array->opcodes are not persistent. We can't link. */
        return 0;
    }

    exit_point =
        zend_jit_trace_get_exit_point(to_opline, ZEND_JIT_EXIT_POLYMORPHISM);
    exit_addr = zend_jit_trace_get_exit_addr(exit_point);
    if exit_addr.is_null() {
        return 0;
    }

    // call = EX(call);
    let a = jit_ex(jit, EX_CALL_OFFSET);
    call = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    while level > 0 {
        // call = call->prev_execute_data
        let a = jit_call(jit, call, EX_PREV_EXECUTE_DATA_OFFSET);
        call = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        level -= 1;
    }

    // zend_jit_func_guard(jit,
    //   ir_LOAD_A(jit_CALL(call, func)), func,
    //   exit_addr): the load chain is the only
    // argument with builder side effects.
    let a = jit_call(jit, call, EX_FUNC_OFFSET);
    let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    zend_jit_func_guard(jit, loaded, func, exit_addr)
}

// ---- zend_jit.c:259-444 (zend_jit_needs_call_chain)
// ---- + zend_jit_trace.c:599-660
// ---- (zend_jit_trace_op_len), R588 chunk 8 part D.
// ---- Splice into src/ext_opcache_jit_zend_jit_ir.rs
// ---- at end of module; nothing here enables JIT.
// ---- Brought forward ahead of the trace chunk (same
// ---- precedent as chunk 6 is_constant_cmp_long_long):
// ---- chunk 8's init_fcall / init_method_call /
// ---- init_static_method_call / init_closure_call call
// ---- zend_jit_needs_call_chain at JIT-compile time, so
// ---- the probe cannot run the init paths without it.
// ---- zend_jit_trace_op_len is forward-declared at
// ---- zend_jit.c:108 upstream; Rust needs no forward
// ---- declaration, C order kept below. The trailing
// ---- zend_jit_trace_add_phis header in chunk8D.c
// ---- (zend_jit_trace.c:662+) is the next chunk's and
// ---- is NOT translated here.
//
// New opcode constants (Zend/zend_vm_opcodes.h,
// grep-verified, all u8; module opcode constants are
// u8): ZEND_JMP=42, ZEND_SEND_VAR_NO_REF_EX=50,
// ZEND_INIT_FCALL_BY_NAME=59, ZEND_RECV_INIT=64,
// ZEND_SEND_VAL=65, ZEND_SEND_VAR_EX=66,
// ZEND_SEND_REF=67, ZEND_NEW=68,
// ZEND_INIT_NS_FCALL_BY_NAME=69, ZEND_FE_FETCH_R=78,
// ZEND_SEND_VAR_NO_REF=106, ZEND_SEND_VAL_EX=116,
// ZEND_SEND_VAR=117, ZEND_INIT_USER_CALL=118,
// ZEND_SEND_ARRAY=119, ZEND_SEND_USER=120,
// ZEND_FE_RESET_RW=125, ZEND_FE_FETCH_RW=126,
// ZEND_INIT_DYNAMIC_CALL=128, ZEND_DO_ICALL=129,
// ZEND_DECLARE_ANON_CLASS=146, ZEND_ASSERT_CHECK=151,
// ZEND_JMP_SET=152, ZEND_SEND_UNPACK=165,
// ZEND_BIND_GLOBAL=168, ZEND_COALESCE=169,
// ZEND_SEND_FUNC_ARG=185, ZEND_JMP_NULL=198,
// ZEND_CALLABLE_CONVERT=202,
// ZEND_BIND_INIT_STATIC_OR_JMP=203,
// ZEND_JMP_FRAMELESS=208,
// ZEND_INIT_PARENT_PROPERTY_HOOK_CALL=209.
// Already in the module (not redefined):
// ZEND_ASSIGN_DIM=23, ZEND_ASSIGN_OBJ=24,
// ZEND_ASSIGN_STATIC_PROP=25, ZEND_ASSIGN_DIM_OP=27,
// ZEND_ASSIGN_OBJ_OP=28,
// ZEND_ASSIGN_STATIC_PROP_OP=29,
// ZEND_ASSIGN_OBJ_REF=32,
// ZEND_ASSIGN_STATIC_PROP_REF=33, ZEND_JMPZ=43,
// ZEND_JMPNZ=44, ZEND_JMPZ_EX=46, ZEND_JMPNZ_EX=47,
// ZEND_DO_FCALL=60, ZEND_INIT_FCALL=61,
// ZEND_FE_RESET_R=77, ZEND_CATCH=107,
// ZEND_INIT_METHOD_CALL=112,
// ZEND_INIT_STATIC_METHOD_CALL=113, ZEND_DO_UCALL=130,
// ZEND_DO_FCALL_BY_NAME=131, ZEND_FAST_CALL=162,
// ZEND_FRAMELESS_ICALL_3=207,
// ZEND_DECLARE_ATTRIBUTED_CONST=210,
// IS_SMART_BRANCH_JMPZ=1<<4. New:
// IS_SMART_BRANCH_JMPNZ=1<<5 (u8,
// Zend/zend_compile.h:851; JMPZ at :850).
// Parallel-part collision warning: chunk 8 parts A/B
// also reference ZEND_INIT_FCALL_BY_NAME,
// ZEND_INIT_NS_FCALL_BY_NAME, ZEND_SEND_VAL,
// ZEND_SEND_VAL_EX, ZEND_SEND_VAR_EX,
// ZEND_SEND_FUNC_ARG, ZEND_SEND_VAR_NO_REF,
// ZEND_SEND_VAR_NO_REF_EX and ZEND_JIT_TRACE_END;
// integrator dedupes identical definitions at splice.
// The commented-out cases in zend_jit_trace_op_len
// (IS_IDENTICAL etc.) are recorded as comments only;
// their opcode constants are not defined here.
//
// New trace-op constants (zend_jit_internal.h:364-375
// enum zend_jit_trace_op, offsetof/enum-probed, u8 to
// match the trace_rec op field):
// ZEND_JIT_TRACE_VM=0, ZEND_JIT_TRACE_ENTER=6,
// ZEND_JIT_TRACE_BACK=7, ZEND_JIT_TRACE_END=8.
// (ZEND_JIT_TRACE_INIT_CALL=4 is part A/B's.)
//
// Field offsets (offsetof-probed 2026-12-24 with a
// small C program including the php-src headers in
// zend_jit.c's include order; NOT layout-derived):
// OP_ARRAY_LAST_OFFSET=96 (zend_op_array.last, u32;
// opcodes@104, last_var@92, T@72, sizeof 256 -- the
// module's zend_op_array view has no `last` field, it
// sits in _pad2, so it is read by offset here),
// TRACE_REC_OP_OFFSET=0 (u8),
// TRACE_REC_OPLINE_OFFSET=8 (const zend_op*),
// TRACE_REC_SIZE=16 (sizeof zend_jit_trace_rec).
// WARNING: the module's existing zend_jit_trace_rec
// opaque view is [u64; 4] = 32 bytes, twice the real
// sizeof 16; p++ is therefore done as a 16-byte stride
// on a byte pointer here, never p.add(1), so this
// stays correct whether or not the integrator fixes
// the view to [u64; 2] at splice. zend_call_info
// (Optimizer/zend_call_graph.h:30-44) is not in the
// module yet; the view below is offsetof-probed:
// caller_op_array@0, caller_init_opline@8,
// caller_call_opline@16, callee_func@24,
// next_caller@32, next_callee@40, recursive@48,
// send_unpack@49, named_args@50, is_prototype@51,
// is_frameless@52, num_args@56, arg_info@64,
// sizeof 72. Part A needs the same type
// (caller_init_opline/next_callee/callee_func/
// is_prototype); integrator keeps one definition.
// Existing measured views relied on: zend_op
// opcode@28/result_type@31/sizeof 32, zend_ssa
// cfg@0/ops@56, zend_cfg blocks@8, zend_basic_block
// start@12/len@16/sizeof 64, zend_ssa_op sizeof 36
// (only pointer arithmetic on it here).
//
// ADVANCE_SSA_OP is defined in zend_jit.c:254-257
// itself (not zend_jit_internal.h):
//   #define ADVANCE_SSA_OP(ssa_op, offset)
//     do { if (ssa_op) ssa_op += offset; } while (0)
// Mapped to inline null-checked wrapping_add at each
// use site (no new helper name to collide with
// parallel parts). Note the offset expression is only
// evaluated when ssa_op is non-null, so
// zend_jit_trace_op_len(opline) is likewise only
// called then; preserved.
//
// New extern "C" (real Zend symbol, called at
// JIT-compile time exactly as in C):
// zend_may_throw(*const zend_op, *const zend_ssa_op,
// *const zend_op_array, *const zend_ssa) -> bool
// (Zend/Optimizer/zend_inference.h:237, ZEND_API).
// No other externs, no deferred-abort stubs, no IR
// builder helpers: both functions are pure
// compile-time scans. Existing types relied on:
// zend_op, zend_op_array, zend_ssa, zend_ssa_op,
// zend_jit_trace_rec (opaque, byte-offset access),
// zend_function (call_info field type only).
//
// Open points / preserved upstream quirks:
//   - Trace branch: the switch dispatches on
//     p->opline->opcode, but zend_may_throw and
//     zend_jit_trace_op_len are passed the ORIGINAL
//     `opline` parameter, which is never advanced in
//     the trace loop (zend_jit.c:314,322 verbatim).
//     Preserved exactly; do not "fix" to p->opline.
//   - Trace branch has no call_level/skip handling
//     and no DO_FCALL basic-block check, unlike both
//     non-trace branches; SEND_* merely break to the
//     ssa_op advance. The while (1) loop only exits
//     via return; a trace with no VM/ENTER/BACK/END
//     record walks off the end upstream too.
//   - !call_info branch: zend_may_throw is checked
//     BEFORE the opcode switch (so even SEND_*/DO_*
//     opcodes are may_throw-checked once skip clears),
//     while the call_info branch checks may_throw
//     only in the !skip arm and never switches then;
//     and its skip arm returns 1 on
//     SEND_ARRAY/SEND_USER/SEND_UNPACK where the
//     !call_info branch only returns 1 on those via
//     the shared big case list. All verbatim.
//   - skip is a C int set from (call_level == 1) and
//     cleared by the first SEND_*; kept as c_int.
//   - end - op_array->opcodes is a ptrdiff compared
//     against blocks[b].start + blocks[b].len (ints);
//     mapped to offset_from vs (start + len) as isize.
//   - zend_jit_trace_op_len's RECV_INIT/BIND_GLOBAL
//     runs count consecutive same-opcode oplines
//     (reading one past the run); the commented-out
//     smart-branch case list above `default:` is
//     recorded verbatim as comments.

pub const ZEND_JMP: u8 = 42;
pub const ZEND_SEND_VAR_NO_REF_EX: u8 = 50;
pub const ZEND_INIT_FCALL_BY_NAME: u8 = 59;
pub const ZEND_RECV_INIT: u8 = 64;
pub const ZEND_SEND_VAL: u8 = 65;
pub const ZEND_SEND_VAR_EX: u8 = 66;
pub const ZEND_SEND_REF: u8 = 67;
pub const ZEND_NEW: u8 = 68;
pub const ZEND_INIT_NS_FCALL_BY_NAME: u8 = 69;
pub const ZEND_FE_FETCH_R: u8 = 78;
pub const ZEND_SEND_VAR_NO_REF: u8 = 106;
pub const ZEND_SEND_VAL_EX: u8 = 116;
pub const ZEND_SEND_VAR: u8 = 117;
pub const ZEND_INIT_USER_CALL: u8 = 118;
pub const ZEND_SEND_ARRAY: u8 = 119;
pub const ZEND_SEND_USER: u8 = 120;
pub const ZEND_FE_RESET_RW: u8 = 125;
pub const ZEND_FE_FETCH_RW: u8 = 126;
pub const ZEND_INIT_DYNAMIC_CALL: u8 = 128;
pub const ZEND_DO_ICALL: u8 = 129;
pub const ZEND_DECLARE_ANON_CLASS: u8 = 146;
pub const ZEND_ASSERT_CHECK: u8 = 151;
pub const ZEND_JMP_SET: u8 = 152;
pub const ZEND_SEND_UNPACK: u8 = 165;
pub const ZEND_BIND_GLOBAL: u8 = 168;
pub const ZEND_COALESCE: u8 = 169;
pub const ZEND_SEND_FUNC_ARG: u8 = 185;
pub const ZEND_JMP_NULL: u8 = 198;
pub const ZEND_CALLABLE_CONVERT: u8 = 202;
pub const ZEND_BIND_INIT_STATIC_OR_JMP: u8 = 203;
pub const ZEND_JMP_FRAMELESS: u8 = 208;
pub const ZEND_INIT_PARENT_PROPERTY_HOOK_CALL: u8 = 209;
// IS_SMART_BRANCH_JMPNZ (zend_compile.h:851): (1<<5).
pub const IS_SMART_BRANCH_JMPNZ: u8 = 1 << 5;
// zend_jit_trace_op (zend_jit_internal.h:364-375).
pub const ZEND_JIT_TRACE_VM: u8 = 0;
pub const ZEND_JIT_TRACE_ENTER: u8 = 6;
pub const ZEND_JIT_TRACE_BACK: u8 = 7;
pub const ZEND_JIT_TRACE_END: u8 = 8;
// offsetof(zend_op_array, last) (probed, see header).
pub const OP_ARRAY_LAST_OFFSET: usize = 96;
// zend_jit_trace_rec layout (probed, see header):
// op@0, opline@8, sizeof 16.
pub const TRACE_REC_OP_OFFSET: usize = 0;
pub const TRACE_REC_OPLINE_OFFSET: usize = 8;
pub const TRACE_REC_SIZE: usize = 16;

/// `zend_send_arg_info` view
/// (Optimizer/zend_call_graph.h): opline@0, sizeof 8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_send_arg_info {
    pub opline: *mut zend_op,
}

/// `zend_call_info` view
/// (Optimizer/zend_call_graph.h:30-44, offsetof-probed
/// 2026-12-24): caller_call_opline@16, sizeof 72.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_call_info {
    pub caller_op_array: *mut zend_op_array,
    pub caller_init_opline: *mut zend_op,
    pub caller_call_opline: *mut zend_op,
    pub callee_func: *mut zend_function,
    pub next_caller: *mut zend_call_info,
    pub next_callee: *mut zend_call_info,
    pub recursive: bool,
    pub send_unpack: bool,
    pub named_args: bool,
    pub is_prototype: bool,
    pub is_frameless: bool,
    pub _pad0: [u8; 3],
    pub num_args: c_int,
    pub _pad1: [u8; 4],
    pub arg_info: [zend_send_arg_info; 1],
}

extern "C" {
    // zend_inference.h:237 (ZEND_API, bool return).
    fn zend_may_throw(
        opline: *const zend_op,
        ssa_op: *const zend_ssa_op,
        op_array: *const zend_op_array,
        ssa: *const zend_ssa,
    ) -> bool;
}

// zend_jit.c:259-444. ADVANCE_SSA_OP (zend_jit.c:
// 254-257) is inlined as a null-checked wrapping_add
// at each use site.
pub unsafe fn zend_jit_needs_call_chain(
    call_info: *mut zend_call_info,
    b: u32,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    mut ssa_op: *const zend_ssa_op,
    mut opline: *const zend_op,
    call_level: c_int,
    trace: *mut zend_jit_trace_rec,
) -> c_int {
    let mut skip: c_int;

    if !trace.is_null() {
        // zend_jit_trace_rec *p = trace; byte pointer
        // with the real 16-byte stride (see header).
        let mut p: *const u8 = trace as *const u8;

        // ADVANCE_SSA_OP(ssa_op, 1);
        if !ssa_op.is_null() {
            ssa_op = ssa_op.wrapping_add(1);
        }
        loop {
            // p->op
            let p_op = *p.add(TRACE_REC_OP_OFFSET);
            if p_op == ZEND_JIT_TRACE_VM {
                // p->opline
                let p_opline =
                    *(p.add(TRACE_REC_OPLINE_OFFSET) as *const *const zend_op);
                match (*p_opline).opcode {
                    ZEND_SEND_ARRAY
                    | ZEND_SEND_USER
                    | ZEND_SEND_UNPACK
                    | ZEND_INIT_FCALL
                    | ZEND_INIT_METHOD_CALL
                    | ZEND_INIT_STATIC_METHOD_CALL
                    | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL
                    | ZEND_INIT_FCALL_BY_NAME
                    | ZEND_INIT_NS_FCALL_BY_NAME
                    | ZEND_INIT_DYNAMIC_CALL
                    | ZEND_NEW
                    | ZEND_INIT_USER_CALL
                    | ZEND_FAST_CALL
                    | ZEND_JMP
                    | ZEND_JMPZ
                    | ZEND_JMPNZ
                    | ZEND_JMPZ_EX
                    | ZEND_JMPNZ_EX
                    | ZEND_FE_RESET_R
                    | ZEND_FE_RESET_RW
                    | ZEND_JMP_SET
                    | ZEND_COALESCE
                    | ZEND_JMP_NULL
                    | ZEND_ASSERT_CHECK
                    | ZEND_CATCH
                    | ZEND_DECLARE_ANON_CLASS
                    | ZEND_FE_FETCH_R
                    | ZEND_FE_FETCH_RW
                    | ZEND_BIND_INIT_STATIC_OR_JMP
                    | ZEND_JMP_FRAMELESS => {
                        return 1;
                    }
                    ZEND_DO_ICALL
                    | ZEND_DO_UCALL
                    | ZEND_DO_FCALL_BY_NAME
                    | ZEND_DO_FCALL
                    | ZEND_CALLABLE_CONVERT => {
                        return 0;
                    }
                    ZEND_SEND_VAL
                    | ZEND_SEND_VAR
                    | ZEND_SEND_VAL_EX
                    | ZEND_SEND_VAR_EX
                    | ZEND_SEND_FUNC_ARG
                    | ZEND_SEND_REF
                    | ZEND_SEND_VAR_NO_REF
                    | ZEND_SEND_VAR_NO_REF_EX => {
                        /* skip */
                    }
                    _ => {
                        // NB: original `opline`, not
                        // p->opline (upstream quirk).
                        if zend_may_throw(opline, ssa_op, op_array, ssa) {
                            return 1;
                        }
                    }
                }
                // ADVANCE_SSA_OP(ssa_op,
                //   zend_jit_trace_op_len(opline));
                // offset only evaluated if ssa_op
                // non-null; original `opline` again.
                if !ssa_op.is_null() {
                    ssa_op = ssa_op
                        .wrapping_offset(zend_jit_trace_op_len(opline) as isize);
                }
            } else if p_op == ZEND_JIT_TRACE_ENTER
                || p_op == ZEND_JIT_TRACE_BACK
                || p_op == ZEND_JIT_TRACE_END
            {
                return 1;
            }
            // p++;
            p = p.add(TRACE_REC_SIZE);
        }
    }

    if call_info.is_null() {
        // const zend_op *end =
        //   op_array->opcodes + op_array->last;
        // (last read by offset, see header)
        let last = *((op_array as *const u8).add(OP_ARRAY_LAST_OFFSET)
            as *const u32);
        let mut end: *const zend_op =
            (*op_array).opcodes.wrapping_add(last as usize);

        opline = opline.wrapping_add(1);
        // ADVANCE_SSA_OP(ssa_op, 1);
        if !ssa_op.is_null() {
            ssa_op = ssa_op.wrapping_add(1);
        }
        skip = (call_level == 1) as c_int;
        while opline != end {
            if skip == 0 {
                if zend_may_throw(opline, ssa_op, op_array, ssa) {
                    return 1;
                }
            }
            match (*opline).opcode {
                ZEND_SEND_VAL
                | ZEND_SEND_VAR
                | ZEND_SEND_VAL_EX
                | ZEND_SEND_VAR_EX
                | ZEND_SEND_FUNC_ARG
                | ZEND_SEND_REF
                | ZEND_SEND_VAR_NO_REF
                | ZEND_SEND_VAR_NO_REF_EX => {
                    skip = 0;
                }
                ZEND_SEND_ARRAY
                | ZEND_SEND_USER
                | ZEND_SEND_UNPACK
                | ZEND_INIT_FCALL
                | ZEND_INIT_METHOD_CALL
                | ZEND_INIT_STATIC_METHOD_CALL
                | ZEND_INIT_PARENT_PROPERTY_HOOK_CALL
                | ZEND_INIT_FCALL_BY_NAME
                | ZEND_INIT_NS_FCALL_BY_NAME
                | ZEND_INIT_DYNAMIC_CALL
                | ZEND_NEW
                | ZEND_INIT_USER_CALL
                | ZEND_FAST_CALL
                | ZEND_JMP
                | ZEND_JMPZ
                | ZEND_JMPNZ
                | ZEND_JMPZ_EX
                | ZEND_JMPNZ_EX
                | ZEND_FE_RESET_R
                | ZEND_FE_RESET_RW
                | ZEND_JMP_SET
                | ZEND_COALESCE
                | ZEND_JMP_NULL
                | ZEND_ASSERT_CHECK
                | ZEND_CATCH
                | ZEND_DECLARE_ANON_CLASS
                | ZEND_FE_FETCH_R
                | ZEND_FE_FETCH_RW
                | ZEND_BIND_INIT_STATIC_OR_JMP
                | ZEND_JMP_FRAMELESS => {
                    return 1;
                }
                ZEND_DO_ICALL
                | ZEND_DO_UCALL
                | ZEND_DO_FCALL_BY_NAME
                | ZEND_DO_FCALL
                | ZEND_CALLABLE_CONVERT => {
                    end = opline;
                    if end.offset_from((*op_array).opcodes)
                        >= ((*(*ssa).cfg.blocks.add(b as usize)).start
                            + (*(*ssa).cfg.blocks.add(b as usize)).len)
                            as isize
                    {
                        /* INIT_FCALL and DO_FCALL in different BasicBlocks */
                        return 1;
                    }
                    return 0;
                }
                _ => {}
            }
            opline = opline.wrapping_add(1);
            // ADVANCE_SSA_OP(ssa_op, 1);
            if !ssa_op.is_null() {
                ssa_op = ssa_op.wrapping_add(1);
            }
        }

        return 1;
    } else {
        let end: *const zend_op = (*call_info).caller_call_opline;

        /* end may be null if an opcode like EXIT is part of the argument list. */
        if end.is_null()
            || end.offset_from((*op_array).opcodes)
                >= ((*(*ssa).cfg.blocks.add(b as usize)).start
                    + (*(*ssa).cfg.blocks.add(b as usize)).len)
                    as isize
        {
            /* INIT_FCALL and DO_FCALL in different BasicBlocks */
            return 1;
        }

        opline = opline.wrapping_add(1);
        // ADVANCE_SSA_OP(ssa_op, 1);
        if !ssa_op.is_null() {
            ssa_op = ssa_op.wrapping_add(1);
        }
        skip = (call_level == 1) as c_int;
        while opline != end {
            if skip != 0 {
                match (*opline).opcode {
                    ZEND_SEND_VAL
                    | ZEND_SEND_VAR
                    | ZEND_SEND_VAL_EX
                    | ZEND_SEND_VAR_EX
                    | ZEND_SEND_FUNC_ARG
                    | ZEND_SEND_REF
                    | ZEND_SEND_VAR_NO_REF
                    | ZEND_SEND_VAR_NO_REF_EX => {
                        skip = 0;
                    }
                    ZEND_SEND_ARRAY | ZEND_SEND_USER | ZEND_SEND_UNPACK => {
                        return 1;
                    }
                    _ => {}
                }
            } else {
                if zend_may_throw(opline, ssa_op, op_array, ssa) {
                    return 1;
                }
            }
            opline = opline.wrapping_add(1);
            // ADVANCE_SSA_OP(ssa_op, 1);
            if !ssa_op.is_null() {
                ssa_op = ssa_op.wrapping_add(1);
            }
        }

        return 0;
    }
}

// zend_jit_trace.c:599-660
// (static zend_always_inline upstream).
pub unsafe fn zend_jit_trace_op_len(mut opline: *const zend_op) -> c_int {
    let mut len: c_int;

    match (*opline).opcode {
        ZEND_ASSIGN_DIM
        | ZEND_ASSIGN_OBJ
        | ZEND_ASSIGN_STATIC_PROP
        | ZEND_ASSIGN_DIM_OP
        | ZEND_ASSIGN_OBJ_OP
        | ZEND_ASSIGN_STATIC_PROP_OP
        | ZEND_ASSIGN_OBJ_REF
        | ZEND_ASSIGN_STATIC_PROP_REF
        | ZEND_FRAMELESS_ICALL_3
        | ZEND_DECLARE_ATTRIBUTED_CONST => {
            return 2; /* OP_DATA */
        }
        ZEND_RECV_INIT => {
            len = 1;
            opline = opline.wrapping_add(1);
            while (*opline).opcode == ZEND_RECV_INIT {
                len += 1;
                opline = opline.wrapping_add(1);
            }
            return len;
        }
        ZEND_BIND_GLOBAL => {
            len = 1;
            opline = opline.wrapping_add(1);
            while (*opline).opcode == ZEND_BIND_GLOBAL {
                len += 1;
                opline = opline.wrapping_add(1);
            }
            return len;
        }
        //      case ZEND_IS_IDENTICAL:
        //      case ZEND_IS_NOT_IDENTICAL:
        //      case ZEND_IS_EQUAL:
        //      case ZEND_IS_NOT_EQUAL:
        //      case ZEND_IS_SMALLER:
        //      case ZEND_IS_SMALLER_OR_EQUAL:
        //      case ZEND_CASE:
        //      case ZEND_ISSET_ISEMPTY_CV:
        //      case ZEND_ISSET_ISEMPTY_VAR:
        //      case ZEND_ISSET_ISEMPTY_DIM_OBJ:
        //      case ZEND_ISSET_ISEMPTY_PROP_OBJ:
        //      case ZEND_ISSET_ISEMPTY_STATIC_PROP:
        //      case ZEND_INSTANCEOF:
        //      case ZEND_TYPE_CHECK:
        //      case ZEND_DEFINED:
        //      case ZEND_IN_ARRAY:
        //      case ZEND_ARRAY_KEY_EXISTS:
        _ => {
            if (*opline).result_type
                & (IS_SMART_BRANCH_JMPZ | IS_SMART_BRANCH_JMPNZ)
                != 0
            {
                return 2; /* JMPZ/JMPNZ */
            }
            return 1;
        }
    }
}

// ---- zend_jit_ir.c:8862-9446 (R588 chunk 8 part A:
// ---- zend_jit_init_fcall, zend_jit_init_method_call,
// ---- zend_jit_init_static_method_call). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module (after chunk 7 zend_jit_init_fcall_guard);
// ---- nothing here enables JIT.
//
// Signatures mirror C with module types:
// zend_jit_init_fcall(jit, opline, b: u32, op_array,
// ssa, ssa_op, call_level: c_int, trace, checked_stack:
// c_int) -> c_int; zend_jit_init_method_call adds
// op1_info: u32, op1_addr: zend_jit_addr, ce / trace_ce
// as *mut c_void (zend_class_entry*; both unused in the
// body, as are ce_is_instanceof, so all three are
// underscore params -- the module has no zend_class_entry
// view in the existing signatures, cf.
// zend_jit_trace_stack_frame.ce), ce_is_instanceof /
// on_this / delayed_fetch_this / polymorphic_side_trace:
// bool, func_ref / this_ref: ir_ref (mut, reassigned);
// zend_jit_init_static_method_call is init_fcall's shape.
// zend_jit_push_call_frame is called with its existing
// module signature (func: *mut zend_function,
// is_closure / delayed_fetch_this: bool), so the C 0/0
// and 0/delayed_fetch_this arguments are false/false and
// false/delayed_fetch_this; zend_jit_func_guard takes
// func: *const zend_function; zend_jit_save_call_chain
// takes call_level: u32 (C int call_level /
// jit->delayed_call_level cast, verbatim values).
// New constants (grep-verified in php-src, values also
// printed by the offsetof probe below):
// ZEND_INIT_FCALL_BY_NAME=59 (zend_vm_opcodes.h:183),
// ZEND_INIT_NS_FCALL_BY_NAME=69 (zend_vm_opcodes.h:193)
// (both u8; ZEND_INIT_FCALL=61 already landed),
// ZEND_ACC_PUBLIC=1<<0, ZEND_ACC_PROTECTED=1<<1,
// ZEND_ACC_STATIC=1<<4, ZEND_ACC_LINKED=1<<3
// (zend_compile.h:220,221,228,288; ZEND_ACC_IMMUTABLE /
// ZEND_ACC_CLOSURE already landed),
// ZEND_FETCH_CLASS_SELF=1, ZEND_FETCH_CLASS_PARENT=2,
// ZEND_FETCH_CLASS_MASK=0x0f (zend_compile.h:1028-1034,
// u32 to match znode_op.num), ZEND_JIT_TRACE_INIT_CALL=4,
// ZEND_JIT_TRACE_END=8 (zend_jit_internal.h:365-375
// zend_jit_trace_op enum order, u8 to match trace->op;
// ZEND_JIT_TRACE_STOP_INTERPRETER is the existing
// zend_jit_trace_stop variant = 5, compared as u8).
// Field offsets (offsetof-probed 2026-12-24 with a small
// C program including main/php.h, ZendAccelerator.h,
// zend_execute.h, jit/zend_jit.h, Optimizer/
// zend_call_graph.h and jit/zend_jit_internal.h against
// the built php-src tree; all values below are the
// probe's printed output, not layout guesses):
// zend_call_info caller_init_opline=8, callee_func=24,
// next_callee=40, is_prototype=51, sizeof=72;
// zend_func_info callee_info=96, sizeof=152 (zend_ssa
// sizeof=80); zend_jit_trace_rec op=0, stop=2, func=8,
// sizeof=16 (the module's opaque view is [u64; 4], so
// trace fields are read through the offset constants
// below, func_type/func_fn_flags style);
// zend_class_entry ce_flags=28, function_table=64;
// zend_object ce=16; zend_op_array scope=16 (fn_flags=4,
// function_name=8, reserved=208 already known as
// FUNC_FN_FLAGS_OFFSET / FUNC_FUNCTION_NAME_OFFSET /
// OP_ARRAY_RESERVED_OFFSET); zend_function
// common.scope=16 (common.fn_flags=4 already known);
// zend_execute_data This=This.value.ref=32 (existing
// EX_THIS_OFFSET), run_time_cache=64 (existing
// EX_RUN_TIME_CACHE_OFFSET), func=24 (existing
// EX_FUNC_OFFSET). ZEND_INIT_FCALL=61 and the
// ZEND_JIT_EXIT_INVALIDATE/METHOD_CALL/TO_VM values were
// probe-confirmed against the existing constants.
// Import additions needed in the module's
// crate::ext_opcache_jit_ir use list: _ir_alloca,
// _ir_afree, _ir_end_phi_list, _ir_phi_list
// (ir_ALLOCA/ir_AFREE are _ir_alloca/_ir_afree of the
// ir_CONST_ADDR size, ir_END_PHI_list/ir_PHI_list are
// _ir_end_phi_list/_ir_phi_list with assignment back;
// IR_AND/IR_EQ/IR_ADDR/IR_U8/IR_U32/IR_VOID/IR_UNUSED/
// IR_COPY/IR_COPY_HARD and _ir_call_1/2/3, _ir_if,
// _ir_if_true/_false/_true_cold/_false_cold, _ir_end,
// _ir_merge_2, _ir_phi_2, _ir_guard, _ir_ijmp,
// _ir_load, _ir_store, _ir_rload, ir_const_u8/u32,
// ir_emit2, ir_opt are already imported;
// ir_AND_U32 is binop(jit, IR_AND, IR_U32, ..), ir_EQ
// is cmpop(jit, IR_EQ, ..), ir_LOAD_A/U32 is _ir_load
// with IR_ADDR/IR_U32, ir_STORE is _ir_store,
// ir_HARD_COPY_A is ir_emit2(IR_OPT(IR_COPY, IR_ADDR),
// .., IR_COPY_HARD), ir_RLOAD_A(IR_REG_SP) is
// _ir_rload(IR_ADDR, IR_REG_SP as ir_ref),
// ir_ADD_OFFSET is jit_add_offset, ir_CONST_ADDR is
// jit_const_addr (the deduping macro form,
// zend_jit_ir.c:94), ir_CONST_FC_FUNC is jit_const_func
// with IR_FASTCALL_FUNC, ir_MERGE_WITH is merge_with,
// ir_MERGE_WITH_EMPTY_TRUE/FALSE are
// merge_with_empty_true/false, jit_EX(field) is
// jit_ex(jit, EX_<FIELD>_OFFSET), jit_FP is jit_fp,
// jit_STORE_IP is jit_store_ip, jit_SET_EX_OPLINE is
// jit_set_ex_opline, jit_STUB_ADDR is jit_stub_addr,
// jit_ZVAL_ADDR is jit_zval_addr, jit_Z_PTR is
// jit_z_ptr, jit_Z_TYPE is jit_z_type, jit_Z_TYPE_ref
// is jit_z_type_ref, jit_ZVAL_DEREF_ref is
// jit_zval_deref_ref, jit_if_Z_TYPE is jit_if_z_type).
// New extern "C" (real Zend symbols, called at
// JIT-compile time exactly as in C):
// zend_hash_find(*const HashTable, *mut zend_string)
// -> *mut zval (zend_hash.h:196),
// instanceof_function_slow(*const zend_class_entry,
// *const zend_class_entry) -> bool
// (zend_operators.h:81).
// New loud abort stubs via jit_deferred_abort!
// (zend_jit_helpers.c bodies land with the helpers
// chunk; builders only take their addresses as IR
// constants, never called at JIT-compile time here):
// zend_jit_find_func_helper (helpers:56),
// zend_jit_find_ns_func_helper (helpers:80),
// zend_jit_invalid_method_call (helpers:99),
// zend_jit_invalid_method_call_tmp (helpers:118),
// zend_jit_unref_helper (helpers:127),
// zend_jit_find_method_helper (helpers:141),
// zend_jit_find_method_tmp_helper (helpers:171),
// zend_jit_find_class_helper (helpers:190),
// zend_jit_find_static_method_helper (helpers:209),
// zend_jit_push_this_method_call_frame (helpers:262),
// zend_jit_push_static_method_call_frame (helpers:275),
// zend_jit_push_static_method_call_frame_tmp
// (helpers:282). zend_jit_init_func_run_time_cache_
// helper already has its stub in the module and is
// reused, not redeclared.
// New loud abort stubs with real signatures (static
// zend_jit.c functions, called at JIT-compile time;
// bodies land with the zend_jit.c chunk; same pattern
// as the existing zend_jit_trace_get_exit_point stub,
// NOT jit_deferred_abort! since these take arguments
// and return values):
// zend_jit_needs_call_chain (zend_jit.c:259),
// zend_jit_may_be_modified (zend_jit.c:762),
// zend_get_known_class (zend_jit.c:568).
// Probe reachability, stated plainly: because those
// three abort, the probe CANNOT run any of the three
// builders to completion yet --
// zend_jit_needs_call_chain is called unconditionally
// at the end of all three (init_fcall and
// init_method_call emit their full IR first, then
// abort there; the delayed_call_chain /
// delayed_call_level else-branch and the trace-END
// set_ip tail are unreachable), zend_get_known_class
// is called near the top of
// zend_jit_init_static_method_call before any IR is
// emitted (that builder emits nothing before
// aborting), and zend_jit_may_be_modified is called
// in init_method_call / init_static_method_call
// whenever func is non-null (short-circuit: not
// called when func is null). Chunk 8 part B's
// zend_jit_init_closure_call also calls
// zend_jit_needs_call_chain; the single definition
// here is the one to keep at splice time.
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with, merge_with_empty_true,
// merge_with_empty_false, jit_const_addr,
// jit_const_func (+IR_FASTCALL_FUNC), jit_ex, jit_fp,
// jit_store_ip, jit_add_offset, jit_set_ex_opline,
// jit_stub_addr (jit_stub_exception_handler /
// jit_stub_undefined_function), jit_zval_addr,
// jit_z_ptr, jit_z_type, jit_z_type_ref,
// jit_zval_deref_ref, jit_if_z_type,
// zend_jit_save_call_chain, zend_jit_set_ip,
// zend_jit_start_reuse_ip, zend_jit_push_call_frame,
// zend_jit_func_guard, zend_jit_prefer_const_addr_load,
// zend_jit_trace_get_exit_point (existing loud abort
// stub; every hot-trace / trace INIT_CALL path that
// reaches it cannot run until the trace chunk),
// zend_jit_trace_get_exit_addr, func_type,
// func_fn_flags, zend_addr_mem_zval,
// zend_addr_ref_zval, z_reg, z_type_p,
// zend_func_info_rid (existing extern; ZEND_FUNC_INFO
// is op_array->reserved[zend_func_info_rid], read at
// JIT-compile time at OP_ARRAY_RESERVED_OFFSET +
// rid*8, the module's existing shape), jit_globals.
// trigger, (*jit).delayed_call_level, (*jit).ctx.
// fixed_call_stack_size, (*jit).trace exit_info
// poly_func/poly_this ref_ fields, delayed_call_chain
// global, zend_op fields opcode/op1/op2/result/
// op1_type/op2_type/extended_value, MAY_BE_*/IS_*
// constants. RT_CONSTANT(opline, node) is inlined
// opline-relative (non-abs const addr, same shape as
// chunks 5-7); Z_STR_P(zv)/Z_PTR_P(zv) are
// (*zv).value.ptr casts; &func->op_array is func itself
// (op_array@0 in the zend_function view).
// Evaluation order: nested builder macros follow the
// module's gcc right-to-left convention (const/func/
// stub/exit-address arguments materialised before the
// left-hand load/lval argument, right operand's load
// chain before the left operand is combined), as in
// chunks 3-7. In particular ir_CALL_2/3 materialise
// the last argument, then ir_CONST_ADDR /
// ir_CONST_U32 arguments, then ir_CONST_FC_FUNC;
// ir_GUARD materialises its address argument before
// its condition chain; ir_MERGE_2(cold_path, ir_END())
// emits ir_END() before the merge.
// Open points / preserved upstream quirks:
//   - The _WIN32 branches (trace func ASLR test in
//     init_fcall, the if (0) internal-fcall test, and
//     the _WIN64 IR_SHADOW_ARGS stack-slot form in
//     init_method_call) are not compiled on this
//     target, exactly as in the C build; the
//     non-Windows forms are translated.
//   - init_method_call's ce / ce_is_instanceof /
//     trace_ce parameters are unused upstream; kept.
//   - The static-method trace block's poly_func /
//     poly_this assignments are commented out
//     upstream; kept as a comment, not emitted.
//   - delayed_call_chain / delayed_call_level are
//     assigned in opposite orders in init_fcall /
//     init_static_method_call vs init_method_call
//     upstream; preserved verbatim per function.
//   - init_method_call's second tmp test is written
//     ((opline->op1_type & (IS_VAR|IS_TMP_VAR) &&
//     !delayed_fetch_this)) upstream; C precedence
//     makes it ((op1_type & mask) && !delayed), which
//     is what is translated.
//   - ZEND_UNREACHABLE() in init_fcall's opcode
//     dispatch is unreachable!(); ZEND_ASSERT is
//     debug_assert! throughout.

pub const ZEND_ACC_PUBLIC: u32 = 1 << 0;
pub const ZEND_ACC_PROTECTED: u32 = 1 << 1;
pub const ZEND_ACC_LINKED: u32 = 1 << 3;
pub const ZEND_ACC_STATIC: u32 = 1 << 4;
pub const ZEND_FETCH_CLASS_SELF: u32 = 1;
pub const ZEND_FETCH_CLASS_PARENT: u32 = 2;
pub const ZEND_FETCH_CLASS_MASK: u32 = 0x0f;
// zend_jit_trace_op (zend_jit_internal.h:365-375).
pub const ZEND_JIT_TRACE_INIT_CALL: u8 = 4;
// Field offsets (offsetof-probed, see header note).
pub const CALL_INFO_CALLER_INIT_OPLINE_OFFSET: usize = 8;
pub const CALL_INFO_CALLEE_FUNC_OFFSET: usize = 24;
pub const CALL_INFO_NEXT_CALLEE_OFFSET: usize = 40;
pub const CALL_INFO_IS_PROTOTYPE_OFFSET: usize = 51;
pub const FUNC_INFO_CALLEE_INFO_OFFSET: usize = 96;
pub const TRACE_REC_STOP_OFFSET: usize = 2;
pub const TRACE_REC_FUNC_OFFSET: usize = 8;
pub const CE_CE_FLAGS_OFFSET: usize = 28;
pub const CE_FUNCTION_TABLE_OFFSET: usize = 64;
pub const OBJECT_CE_OFFSET: usize = 16;
pub const OP_ARRAY_SCOPE_OFFSET: usize = 16;
pub const FUNC_SCOPE_OFFSET: usize = 16;

/// `zend_call_info` view (zend_call_graph.h:30-44):
/// caller_init_opline@8, callee_func@24,
/// next_callee@40, is_prototype@51, sizeof 72
/// (offsetof-probed).
#[repr(C)]
#[derive(Clone, Copy)]
/// `zend_func_info` view (zend_call_graph.h:46-54):
/// callee_info@96, sizeof 152 (offsetof-probed; the
/// zend_ssa member at 8 is padding here).
#[repr(C)]
pub struct zend_func_info {
    pub num: c_int,
    pub flags: u32,
    pub _pad0: [u8; 96 - 8],
    pub callee_info: *mut zend_call_info,
    pub _pad1: [u8; 152 - 104],
}

/// `zend_class_entry` view (zend.h:147-238):
/// ce_flags@28, function_table@64 (offsetof-probed).
/// Only the fields this chunk reads at JIT-compile
/// time are named; the rest is padding.
#[repr(C)]
pub struct zend_class_entry {
    pub _pad0: [u8; 28],
    pub ce_flags: u32,
    pub _pad1: [u8; 64 - 32],
    pub function_table: HashTable,
}

extern "C" {
    fn zend_hash_find(ht: *const HashTable, key: *mut zend_string) -> *mut zval;
    fn instanceof_function_slow(
        instance_ce: *const zend_class_entry,
        ce: *const zend_class_entry,
    ) -> bool;
}

// zend_jit_helpers.c bodies land with the helpers
// chunk; loud abort stubs until then (round-582
// pattern), never silent no-ops. The builders below
// only take their addresses as IR constants.
jit_deferred_abort!(zend_jit_find_func_helper);
jit_deferred_abort!(zend_jit_find_ns_func_helper);
jit_deferred_abort!(zend_jit_invalid_method_call);
jit_deferred_abort!(zend_jit_invalid_method_call_tmp);
jit_deferred_abort!(zend_jit_unref_helper);
jit_deferred_abort!(zend_jit_find_method_helper);
jit_deferred_abort!(zend_jit_find_method_tmp_helper);
jit_deferred_abort!(zend_jit_find_class_helper);
jit_deferred_abort!(zend_jit_find_static_method_helper);
jit_deferred_abort!(zend_jit_push_this_method_call_frame);
jit_deferred_abort!(zend_jit_push_static_method_call_frame);
jit_deferred_abort!(zend_jit_push_static_method_call_frame_tmp);

// zend_jit.c bodies land with the zend_jit.c chunk;
// loud abort stubs until then, never silent no-ops.
// Unlike the helpers above these are called at
// JIT-compile time, so the builders below cannot run
// to completion until that chunk lands (see the
// probe-reachability note in the header).
// trace->op / trace->stop / trace->func raw reads at
// the measured offsets (the zend_jit_trace_rec view
// is opaque), func_type/func_fn_flags style.
unsafe fn trace_op(trace: *const zend_jit_trace_rec) -> u8 {
    *((trace as *const u8).add(TRACE_REC_OP_OFFSET))
}
unsafe fn trace_stop(trace: *const zend_jit_trace_rec) -> u8 {
    *((trace as *const u8).add(TRACE_REC_STOP_OFFSET))
}
unsafe fn trace_func(trace: *const zend_jit_trace_rec) -> *const zend_function {
    *((trace as *const u8).add(TRACE_REC_FUNC_OFFSET) as *const *const zend_function)
}

// ZEND_FUNC_INFO(op_array) is
// op_array->reserved[zend_func_info_rid], read at
// JIT-compile time exactly as in C.
unsafe fn zend_func_info_of(op_array: *const zend_op_array) -> *mut zend_func_info {
    *((op_array as *const u8).add(
        OP_ARRAY_RESERVED_OFFSET
            + (zend_func_info_rid as usize) * size_of::<*const c_void>(),
    ) as *const *mut zend_func_info)
}

// func->common.scope / op_array->scope raw reads at
// the measured offset (neither view has a scope
// member), func_type/func_fn_flags style.
unsafe fn func_scope(func: *const zend_function) -> *mut zend_class_entry {
    *((func as *const u8).add(FUNC_SCOPE_OFFSET) as *const *mut zend_class_entry)
}
unsafe fn op_array_scope(op_array: *const zend_op_array) -> *mut zend_class_entry {
    *((op_array as *const u8).add(OP_ARRAY_SCOPE_OFFSET)
        as *const *mut zend_class_entry)
}

pub unsafe fn zend_jit_init_fcall(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    b: u32,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    ssa_op: *const zend_ssa_op,
    call_level: c_int,
    trace: *mut zend_jit_trace_rec,
    checked_stack: c_int,
) -> c_int {
    let info = zend_func_info_of(op_array);
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut();
    let mut func: *mut zend_function = ::core::ptr::null_mut();
    let mut func_ref: ir_ref = IR_UNUSED;

    if (*jit).delayed_call_level != 0 {
        if zend_jit_save_call_chain(jit, (*jit).delayed_call_level) == 0 {
            return 0;
        }
    }

    if !info.is_null() {
        call_info = (*info).callee_info;
        while !call_info.is_null() && (*call_info).caller_init_opline != opline as *mut zend_op {
            call_info = (*call_info).next_callee;
        }
        if !call_info.is_null()
            && !(*call_info).callee_func.is_null()
            && !(*call_info).is_prototype
        {
            func = (*call_info).callee_func;
        }
    }

    if func.is_null() && !trace.is_null() && trace_op(trace) == ZEND_JIT_TRACE_INIT_CALL {
        // Non-_WIN32 branch (the _WIN32 form tests
        // trace->func->type for ASLR, not compiled on
        // this target).
        func = trace_func(trace) as *mut zend_function;
    }

    // Non-_WIN32 branch (the _WIN32 form is if (0),
    // not compiled on this target).
    if (*opline).opcode == ZEND_INIT_FCALL
        && !func.is_null()
        && func_type(func) == ZEND_INTERNAL_FUNCTION
    {
        /* load constant address later */
        func_ref = jit_const_addr(jit, func as usize);
    } else if !func.is_null() && op_array == &raw const (*func).op_array {
        /* recursive call */
        if func_fn_flags(func) & ZEND_ACC_IMMUTABLE == 0
            || zend_jit_prefer_const_addr_load(jit, func as usize)
        {
            // ir_LOAD_A(jit_EX(func))
            let a = jit_ex(jit, EX_FUNC_OFFSET);
            func_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        } else {
            func_ref = jit_const_addr(jit, func as usize);
        }
    } else {
        let if_func: ir_ref;
        let cache_slot_ref: ir_ref;
        let mut ref_: ir_ref;

        // JIT: if (CACHED_PTR(opline->result.num))
        // ir_ADD_OFFSET(ir_LOAD_A(jit_EX(run_time_cache)),
        //   opline->result.num)
        let a = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
        let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        cache_slot_ref = jit_add_offset(jit, rtc, (*opline).result.num as usize);
        func_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, cache_slot_ref);
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
            && !func.is_null()
            && func_fn_flags(func) & ZEND_ACC_IMMUTABLE != 0
            && (*opline).opcode != ZEND_INIT_FCALL
        {
            /* Called func may be changed because of recompilation. See ext/opcache/tests/jit/init_fcall_003.phpt */
            // ir_IF(ir_EQ(func_ref, ir_CONST_ADDR(func)))
            // arguments evaluate right-to-left.
            let c = jit_const_addr(jit, func as usize);
            let eq = cmpop(jit, IR_EQ, func_ref, c);
            if_func = _ir_if(jctx(jit), eq);
        } else {
            if_func = _ir_if(jctx(jit), func_ref);
        }
        _ir_if_false_cold(jctx(jit), if_func);
        if (*opline).opcode == ZEND_INIT_FCALL
            && !func.is_null()
            && func_type(func) == ZEND_USER_FUNCTION
            && func_fn_flags(func) & ZEND_ACC_IMMUTABLE != 0
        {
            // ir_HARD_COPY_A(ir_CONST_ADDR(func))
            /* load constant once */
            let c = jit_const_addr(jit, func as usize);
            ref_ = ir_emit2(
                jctx(jit),
                ir_opt(IR_COPY as u32, IR_ADDR as u32),
                c,
                IR_COPY_HARD,
            );
            _ir_store(jctx(jit), cache_slot_ref, ref_);
            // ir_CALL_1 arguments evaluate
            // right-to-left.
            let f = jit_const_func(
                jit,
                zend_jit_init_func_run_time_cache_helper as usize,
                IR_FASTCALL_FUNC,
            );
            ref_ = _ir_call_1(jctx(jit), IR_ADDR as ir_type, f, ref_);
        } else {
            // zval *zv = RT_CONSTANT(opline, opline->op2)
            // (RT_CONSTANT is opline-relative.)
            let zv = (opline as *const u8)
                .add((*opline).op2.constant as i32 as isize as usize)
                as *mut zval;

            if (*opline).opcode == ZEND_INIT_FCALL {
                // ir_CALL_2 arguments evaluate
                // right-to-left: ir_CONST_ADDR before
                // ir_CONST_FC_FUNC.
                let name_ref =
                    jit_const_addr(jit, (*zv).value.ptr as usize); // Z_STR_P(zv)
                let f = jit_const_func(
                    jit,
                    zend_jit_find_func_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    f,
                    name_ref,
                    cache_slot_ref,
                );
            } else if (*opline).opcode == ZEND_INIT_FCALL_BY_NAME {
                // ir_CALL_2 arguments evaluate
                // right-to-left.
                let name_ref =
                    jit_const_addr(jit, (*zv.add(1)).value.ptr as usize); // Z_STR_P(zv + 1)
                let f = jit_const_func(
                    jit,
                    zend_jit_find_func_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    f,
                    name_ref,
                    cache_slot_ref,
                );
            } else if (*opline).opcode == ZEND_INIT_NS_FCALL_BY_NAME {
                // ir_CALL_2 arguments evaluate
                // right-to-left.
                let zv_ref = jit_const_addr(jit, zv as usize);
                let f = jit_const_func(
                    jit,
                    zend_jit_find_ns_func_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    f,
                    zv_ref,
                    cache_slot_ref,
                );
            } else {
                unreachable!()
            }
            if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
                let exit_point = zend_jit_trace_get_exit_point(
                    opline,
                    if !func.is_null()
                        && func_fn_flags(func) & ZEND_ACC_IMMUTABLE != 0
                    {
                        ZEND_JIT_EXIT_INVALIDATE
                    } else {
                        0
                    },
                );
                let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

                if exit_addr.is_null() {
                    return 0;
                }
                if func.is_null() || (*opline).opcode == ZEND_INIT_FCALL {
                    // ir_GUARD arguments evaluate
                    // right-to-left.
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    _ir_guard(jctx(jit), ref_, addr);
                } else if zend_jit_func_guard(jit, ref_, func, exit_addr) == 0 {
                    return 0;
                }
            } else {
                jit_set_ex_opline(jit, opline);
                // ir_GUARD arguments evaluate
                // right-to-left.
                let stub =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_undefined_function);
                _ir_guard(jctx(jit), ref_, stub);
            }
        }
        merge_with_empty_true(jit, if_func);
        func_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref_, func_ref);
    }

    if zend_jit_push_call_frame(
        jit,
        opline,
        op_array,
        func,
        false,
        false,
        checked_stack,
        func_ref,
        IR_UNUSED,
    ) == 0
    {
        return 0;
    }

    if zend_jit_needs_call_chain(
        call_info,
        b,
        op_array,
        ssa,
        ssa_op,
        opline,
        call_level,
        trace,
    ) != 0
    {
        if zend_jit_save_call_chain(jit, call_level as u32) == 0 {
            return 0;
        }
    } else {
        debug_assert!(call_level > 0);
        (*jit).delayed_call_level = call_level as u32;
        delayed_call_chain = true;
    }

    if !trace.is_null()
        && trace_op(trace) == ZEND_JIT_TRACE_END
        && trace_stop(trace) >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER as u8
    {
        if zend_jit_set_ip(jit, opline.add(1)) == 0 {
            return 0;
        }
    }

    1
}

pub unsafe fn zend_jit_init_method_call(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    b: u32,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    ssa_op: *const zend_ssa_op,
    call_level: c_int,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    _ce: *mut c_void, // zend_class_entry*, unused upstream
    _ce_is_instanceof: bool, // unused upstream
    on_this: bool,
    delayed_fetch_this: bool,
    _trace_ce: *mut c_void, // zend_class_entry*, unused upstream
    trace: *mut zend_jit_trace_rec,
    checked_stack: c_int,
    mut func_ref: ir_ref,
    mut this_ref: ir_ref,
    polymorphic_side_trace: bool,
) -> c_int {
    let info = zend_func_info_of(op_array);
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut();
    let mut func: *mut zend_function = ::core::ptr::null_mut();
    let function_name: *mut zval;
    let mut if_static: ir_ref = IR_UNUSED;
    let mut cold_path: ir_ref = IR_UNUSED;

    debug_assert!((*opline).op2_type == IS_CONST);
    debug_assert!(op1_info & MAY_BE_OBJECT != 0);

    // function_name = RT_CONSTANT(opline, opline->op2)
    // (RT_CONSTANT is opline-relative.)
    function_name = (opline as *const u8)
        .add((*opline).op2.constant as i32 as isize as usize)
        as *mut zval;

    if !info.is_null() {
        call_info = (*info).callee_info;
        while !call_info.is_null() && (*call_info).caller_init_opline != opline as *mut zend_op {
            call_info = (*call_info).next_callee;
        }
        if !call_info.is_null()
            && !(*call_info).callee_func.is_null()
            && !(*call_info).is_prototype
        {
            func = (*call_info).callee_func;
        }
    }

    if polymorphic_side_trace {
        /* function is passed from parent snapshot */
        debug_assert!(func_ref != IR_UNUSED && this_ref != IR_UNUSED);
    } else {
        let mut ref_: ir_ref;
        let ref2: ir_ref;
        let if_found: ir_ref;
        let fast_path: ir_ref;
        let mut run_time_cache: ir_ref = IR_UNUSED;
        let mut this_ref2: ir_ref;

        if on_this {
            // ZEND_ADDR_MEM_ZVAL(ZREG_FP,
            //   offsetof(zend_execute_data, This))
            let this_addr =
                zend_addr_mem_zval(ZREG_FP as i32, EX_THIS_OFFSET);
            this_ref = jit_z_ptr(jit, this_addr);
        } else {
            if op1_info & MAY_BE_REF != 0 {
                if (*opline).op1_type == IS_CV {
                    // JIT: ZVAL_DEREF(op1)
                    let mut r = jit_zval_addr(jit, op1_addr);
                    r = jit_zval_deref_ref(jit, r);
                    op1_addr = zend_addr_ref_zval(r);
                } else {
                    let if_ref: ir_ref;

                    /* Hack: Convert reference to regular value to simplify JIT code */
                    debug_assert!(z_reg(op1_addr) == ZREG_FP);

                    if_ref = jit_if_z_type(jit, op1_addr, IS_REFERENCE);
                    _ir_if_true(jctx(jit), if_ref);
                    // ir_CALL_1 arguments evaluate
                    // right-to-left: jit_ZVAL_ADDR before
                    // ir_CONST_FC_FUNC.
                    let arg = jit_zval_addr(jit, op1_addr);
                    let f = jit_const_func(
                        jit,
                        zend_jit_unref_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);

                    merge_with_empty_false(jit, if_ref);
                }
            }
            if op1_info & ((MAY_BE_UNDEF | MAY_BE_ANY) - MAY_BE_OBJECT) != 0 {
                if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
                    let exit_point = zend_jit_trace_get_exit_point(
                        opline,
                        ZEND_JIT_EXIT_TO_VM,
                    );
                    let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

                    if exit_addr.is_null() {
                        return 0;
                    }
                    // ir_GUARD(ir_EQ(jit_Z_TYPE(..),
                    //   ir_CONST_U8(IS_OBJECT)),
                    //   ir_CONST_ADDR(exit_addr))
                    // right-to-left.
                    let exit_ref = jit_const_addr(jit, exit_addr as usize);
                    let c = ir_const_u8(jctx(jit), IS_OBJECT);
                    let t = jit_z_type(jit, op1_addr);
                    let eq = cmpop(jit, IR_EQ, t, c);
                    _ir_guard(jctx(jit), eq, exit_ref);
                } else {
                    let if_object = jit_if_z_type(jit, op1_addr, IS_OBJECT);

                    _ir_if_false_cold(jctx(jit), if_object);

                    jit_set_ex_opline(jit, opline);
                    if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                        && !delayed_fetch_this
                    {
                        // ir_CALL_1 arguments evaluate
                        // right-to-left.
                        let arg = jit_zval_addr(jit, op1_addr);
                        let f = jit_const_func(
                            jit,
                            zend_jit_invalid_method_call_tmp as usize,
                            IR_FASTCALL_FUNC,
                        );
                        _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);
                    } else {
                        // ir_CALL_1 arguments evaluate
                        // right-to-left.
                        let arg = jit_zval_addr(jit, op1_addr);
                        let f = jit_const_func(
                            jit,
                            zend_jit_invalid_method_call as usize,
                            IR_FASTCALL_FUNC,
                        );
                        _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);
                    }
                    // ir_IJMP(jit_STUB_ADDR(..))
                    let stub =
                        jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
                    _ir_ijmp(jctx(jit), stub);
                    _ir_if_true(jctx(jit), if_object);
                }
            }

            this_ref = jit_z_ptr(jit, op1_addr);
        }

        if (*jit).delayed_call_level != 0 {
            if zend_jit_save_call_chain(jit, (*jit).delayed_call_level) == 0 {
                return 0;
            }
        }

        if !func.is_null() {
            // JIT: fbc = CACHED_PTR(opline->result.num + sizeof(void*));
            let a = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
            let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            let slot = jit_add_offset(
                jit,
                rtc,
                (*opline).result.num as usize + size_of::<*mut c_void>(),
            );
            ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, slot);

            if_found = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_found);
            fast_path = _ir_end(jctx(jit));
        } else {
            // JIT: if (CACHED_PTR(opline->result.num) == obj->ce)) {
            let a = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
            run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            // ir_EQ(ir_LOAD_A(ir_ADD_OFFSET(
            //     run_time_cache, opline->result.num)),
            //   ir_LOAD_A(ir_ADD_OFFSET(this_ref,
            //     offsetof(zend_object, ce))))
            // right-to-left: the ce load chain first.
            let a = jit_add_offset(jit, this_ref, OBJECT_CE_OFFSET);
            let ce_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            let a =
                jit_add_offset(jit, run_time_cache, (*opline).result.num as usize);
            let cached = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            ref_ = cmpop(jit, IR_EQ, cached, ce_ref);
            if_found = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_found);

            // JIT: fbc = CACHED_PTR(opline->result.num + sizeof(void*));
            let slot = jit_add_offset(
                jit,
                run_time_cache,
                (*opline).result.num as usize + size_of::<*mut c_void>(),
            );
            ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, slot);
            fast_path = _ir_end(jctx(jit));
        }

        _ir_if_false_cold(jctx(jit), if_found);
        jit_set_ex_opline(jit, opline);

        if (*jit).ctx.fixed_call_stack_size == 0 {
            // JIT: alloca(sizeof(void*));
            // ir_ALLOCA(ir_CONST_ADDR(0x10))
            let size = jit_const_addr(jit, 0x10);
            this_ref2 = _ir_alloca(jctx(jit), size);
        } else {
            // Non-_WIN64 branch (the _WIN64 form adds
            // IR_SHADOW_ARGS, not compiled on this
            // target).
            // ir_HARD_COPY_A(ir_RLOAD_A(IR_REG_SP))
            let sp = _ir_rload(jctx(jit), IR_ADDR as ir_type, IR_REG_SP as ir_ref);
            this_ref2 = ir_emit2(
                jctx(jit),
                ir_opt(IR_COPY as u32, IR_ADDR as u32),
                sp,
                IR_COPY_HARD,
            );
        }
        _ir_store(jctx(jit), this_ref2, this_ref);

        if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0 && !delayed_fetch_this {
            // ir_CALL_3 arguments evaluate
            // right-to-left: ir_CONST_ADDR before
            // ir_CONST_FC_FUNC.
            let name_ref = jit_const_addr(jit, function_name as usize);
            let f = jit_const_func(
                jit,
                zend_jit_find_method_tmp_helper as usize,
                IR_FASTCALL_FUNC,
            );
            ref2 = _ir_call_3(
                jctx(jit),
                IR_ADDR as ir_type,
                f,
                this_ref,
                name_ref,
                this_ref2,
            );
        } else {
            // ir_CALL_3 arguments evaluate
            // right-to-left.
            let name_ref = jit_const_addr(jit, function_name as usize);
            let f = jit_const_func(
                jit,
                zend_jit_find_method_helper as usize,
                IR_FASTCALL_FUNC,
            );
            ref2 = _ir_call_3(
                jctx(jit),
                IR_ADDR as ir_type,
                f,
                this_ref,
                name_ref,
                this_ref2,
            );
        }

        if (*jit).ctx.fixed_call_stack_size == 0 {
            // ir_LOAD_A(ir_RLOAD_A(IR_REG_SP))
            let sp = _ir_rload(jctx(jit), IR_ADDR as ir_type, IR_REG_SP as ir_ref);
            this_ref2 = _ir_load(jctx(jit), IR_ADDR as ir_type, sp);
            // JIT: revert alloca
            // ir_AFREE(ir_CONST_ADDR(0x10))
            let size = jit_const_addr(jit, 0x10);
            _ir_afree(jctx(jit), size);
        } else {
            // Non-_WIN64 branch (see above).
            let sp = _ir_rload(jctx(jit), IR_ADDR as ir_type, IR_REG_SP as ir_ref);
            this_ref2 = _ir_load(jctx(jit), IR_ADDR as ir_type, sp);
        }

        // ir_GUARD arguments evaluate right-to-left.
        let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
        _ir_guard(jctx(jit), ref2, stub);

        merge_with(jit, fast_path);
        func_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
        this_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, this_ref2, this_ref);
    }

    if (func.is_null() || zend_jit_may_be_modified(func, op_array))
        && !trace.is_null()
        && trace_op(trace) == ZEND_JIT_TRACE_INIT_CALL
        && !trace_func(trace).is_null()
    {
        let exit_point = zend_jit_trace_get_exit_point(
            opline,
            if !func.is_null() {
                ZEND_JIT_EXIT_INVALIDATE
            } else {
                ZEND_JIT_EXIT_METHOD_CALL
            },
        );
        let exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if exit_addr.is_null() {
            return 0;
        }

        (*(*(*jit).trace).exit_info.add(exit_point as usize))
            .poly_func
            .ref_ = func_ref;
        (*(*(*jit).trace).exit_info.add(exit_point as usize))
            .poly_this
            .ref_ = this_ref;

        func = trace_func(trace) as *mut zend_function;

        if zend_jit_func_guard(jit, func_ref, func, exit_addr) == 0 {
            return 0;
        }
    }

    if func.is_null() {
        // JIT: if (fbc->common.fn_flags & ZEND_ACC_STATIC) {
        // ir_IF(ir_AND_U32(ir_LOAD_U32(ir_ADD_OFFSET(
        //   func_ref, offsetof(zend_function,
        //   common.fn_flags))),
        //   ir_CONST_U32(ZEND_ACC_STATIC)))
        // right-to-left.
        let c = ir_const_u32(jctx(jit), ZEND_ACC_STATIC);
        let a = jit_add_offset(jit, func_ref, FUNC_FN_FLAGS_OFFSET);
        let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
        let and = binop(jit, IR_AND, IR_U32, flags, c);
        if_static = _ir_if(jctx(jit), and);
        _ir_if_true_cold(jctx(jit), if_static);
    }

    if func.is_null() || func_fn_flags(func) & ZEND_ACC_STATIC != 0 {
        let ret: ir_ref;

        if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0 && !delayed_fetch_this {
            // ir_CALL_3 arguments evaluate
            // right-to-left: ir_CONST_U32 before
            // ir_CONST_FC_FUNC.
            let num_args = ir_const_u32(jctx(jit), (*opline).extended_value);
            let f = jit_const_func(
                jit,
                zend_jit_push_static_method_call_frame_tmp as usize,
                IR_FASTCALL_FUNC,
            );
            ret = _ir_call_3(
                jctx(jit),
                IR_ADDR as ir_type,
                f,
                this_ref,
                func_ref,
                num_args,
            );
        } else {
            // ir_CALL_3 arguments evaluate
            // right-to-left.
            let num_args = ir_const_u32(jctx(jit), (*opline).extended_value);
            let f = jit_const_func(
                jit,
                zend_jit_push_static_method_call_frame as usize,
                IR_FASTCALL_FUNC,
            );
            ret = _ir_call_3(
                jctx(jit),
                IR_ADDR as ir_type,
                f,
                this_ref,
                func_ref,
                num_args,
            );
        }

        if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0 && !delayed_fetch_this {
            // ir_GUARD arguments evaluate
            // right-to-left.
            let stub =
                jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
            _ir_guard(jctx(jit), ret, stub);
        }
        jit_store_ip(jit, ret);
    }

    if func.is_null() {
        cold_path = _ir_end(jctx(jit));
        _ir_if_false(jctx(jit), if_static);
    }

    if func.is_null() || func_fn_flags(func) & ZEND_ACC_STATIC == 0 {
        if zend_jit_push_call_frame(
            jit,
            opline,
            ::core::ptr::null(),
            func,
            false,
            delayed_fetch_this,
            checked_stack,
            func_ref,
            this_ref,
        ) == 0
        {
            return 0;
        }
    }

    if func.is_null() {
        merge_with(jit, cold_path);
    }
    zend_jit_start_reuse_ip(jit);

    if zend_jit_needs_call_chain(
        call_info,
        b,
        op_array,
        ssa,
        ssa_op,
        opline,
        call_level,
        trace,
    ) != 0
    {
        if zend_jit_save_call_chain(jit, call_level as u32) == 0 {
            return 0;
        }
    } else {
        debug_assert!(call_level > 0);
        delayed_call_chain = true;
        (*jit).delayed_call_level = call_level as u32;
    }

    if !trace.is_null()
        && trace_op(trace) == ZEND_JIT_TRACE_END
        && trace_stop(trace) >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER as u8
    {
        if zend_jit_set_ip(jit, opline.add(1)) == 0 {
            return 0;
        }
    }

    1
}

pub unsafe fn zend_jit_init_static_method_call(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    b: u32,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    ssa_op: *const zend_ssa_op,
    call_level: c_int,
    trace: *mut zend_jit_trace_rec,
    checked_stack: c_int,
) -> c_int {
    let info = zend_func_info_of(op_array);
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut();
    let ce: *mut zend_class_entry;
    let mut func: *mut zend_function = ::core::ptr::null_mut();
    let mut func_ref: ir_ref;
    let func_ref2: ir_ref;
    let mut scope_ref: ir_ref;
    let scope_ref2: ir_ref;
    let if_cached: ir_ref;
    let mut cold_path: ir_ref;
    let mut if_static: ir_ref = IR_UNUSED;

    if !info.is_null() {
        call_info = (*info).callee_info;
        while !call_info.is_null() && (*call_info).caller_init_opline != opline as *mut zend_op {
            call_info = (*call_info).next_callee;
        }
        if !call_info.is_null()
            && !(*call_info).callee_func.is_null()
            && !(*call_info).is_prototype
        {
            func = (*call_info).callee_func;
        }
    }

    ce = zend_get_known_class(op_array, opline, (*opline).op1_type, (*opline).op1);
    if func.is_null() && !ce.is_null() {
        // zval *zv = RT_CONSTANT(opline, opline->op2)
        // (RT_CONSTANT is opline-relative.)
        let mut zv = (opline as *const u8)
            .add((*opline).op2.constant as i32 as isize as usize)
            as *mut zval;
        let method_name: *mut zend_string;

        debug_assert!(z_type_p(zv) == IS_STRING);
        method_name = (*zv).value.ptr as *mut zend_string; // Z_STR_P(zv)
        zv = zend_hash_find(&raw const (*ce).function_table, method_name);
        if !zv.is_null() {
            let fn_: *mut zend_function =
                (*zv).value.ptr as *mut zend_function; // Z_PTR_P(zv)

            if func_scope(fn_) == op_array_scope(op_array)
                || func_fn_flags(fn_) & ZEND_ACC_PUBLIC != 0
                || (func_fn_flags(fn_) & ZEND_ACC_PROTECTED != 0
                    && !op_array_scope(op_array).is_null()
                    && instanceof_function_slow(
                        op_array_scope(op_array),
                        func_scope(fn_),
                    ))
            {
                func = fn_;
            }
        }
    }

    if (*jit).delayed_call_level != 0 {
        if zend_jit_save_call_chain(jit, (*jit).delayed_call_level) == 0 {
            return 0;
        }
    }

    // JIT: fbc = CACHED_PTR(opline->result.num + sizeof(void*));
    let a = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
    let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    let slot = jit_add_offset(
        jit,
        rtc,
        (*opline).result.num as usize + size_of::<*mut c_void>(),
    );
    func_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, slot);

    // JIT: if (fbc)
    if_cached = _ir_if(jctx(jit), func_ref);
    _ir_if_false_cold(jctx(jit), if_cached);

    jit_set_ex_opline(jit, opline);
    // ir_CALL_1 arguments evaluate right-to-left:
    // jit_FP before ir_CONST_FC_FUNC.
    let fp = jit_fp(jit);
    let f = jit_const_func(
        jit,
        zend_jit_find_class_helper as usize,
        IR_FASTCALL_FUNC,
    );
    scope_ref2 = _ir_call_1(jctx(jit), IR_ADDR as ir_type, f, fp);
    // ir_GUARD arguments evaluate right-to-left.
    let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_guard(jctx(jit), scope_ref2, stub);

    // ir_CALL_2 arguments evaluate right-to-left:
    // jit_FP before ir_CONST_FC_FUNC.
    let fp = jit_fp(jit);
    let f = jit_const_func(
        jit,
        zend_jit_find_static_method_helper as usize,
        IR_FASTCALL_FUNC,
    );
    func_ref2 = _ir_call_2(jctx(jit), IR_ADDR as ir_type, f, fp, scope_ref2);
    // ir_GUARD arguments evaluate right-to-left.
    let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_guard(jctx(jit), func_ref2, stub);

    cold_path = _ir_end(jctx(jit));

    _ir_if_true(jctx(jit), if_cached);
    if !ce.is_null()
        && (*ce).ce_flags & ZEND_ACC_IMMUTABLE != 0
        && (*ce).ce_flags & ZEND_ACC_LINKED != 0
    {
        scope_ref = jit_const_addr(jit, ce as usize);
    } else {
        // ir_LOAD_A(ir_ADD_OFFSET(ir_LOAD_A(
        //   jit_EX(run_time_cache)), opline->result.num))
        let a = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
        let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        let slot = jit_add_offset(jit, rtc, (*opline).result.num as usize);
        scope_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, slot);
    }

    // ir_MERGE_2(cold_path, ir_END()): ir_END()
    // evaluates before the merge.
    let end = _ir_end(jctx(jit));
    _ir_merge_2(jctx(jit), cold_path, end);
    func_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, func_ref2, func_ref);
    scope_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, scope_ref2, scope_ref);

    if (func.is_null() || zend_jit_may_be_modified(func, op_array))
        && !trace.is_null()
        && trace_op(trace) == ZEND_JIT_TRACE_INIT_CALL
        && !trace_func(trace).is_null()
    {
        let exit_point = zend_jit_trace_get_exit_point(
            opline,
            if !func.is_null() {
                ZEND_JIT_EXIT_INVALIDATE
            } else {
                0
            },
        );
        let exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if exit_addr.is_null() {
            return 0;
        }

        //		jit->trace->exit_info[exit_point].poly_func_ref = func_ref;
        //		jit->trace->exit_info[exit_point].poly_this_ref = scope_ref;

        func = trace_func(trace) as *mut zend_function;

        if zend_jit_func_guard(jit, func_ref, func, exit_addr) == 0 {
            return 0;
        }
    }

    if func.is_null() || func_fn_flags(func) & ZEND_ACC_STATIC == 0 {
        if func.is_null() {
            // JIT: if (fbc->common.fn_flags & ZEND_ACC_STATIC) {
            // ir_IF(ir_AND_U32(ir_LOAD_U32(ir_ADD_OFFSET(
            //   func_ref, offsetof(zend_function,
            //   common.fn_flags))),
            //   ir_CONST_U32(ZEND_ACC_STATIC)))
            // right-to-left.
            let c = ir_const_u32(jctx(jit), ZEND_ACC_STATIC);
            let a = jit_add_offset(jit, func_ref, FUNC_FN_FLAGS_OFFSET);
            let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let and = binop(jit, IR_AND, IR_U32, flags, c);
            if_static = _ir_if(jctx(jit), and);
            _ir_if_false_cold(jctx(jit), if_static);
        }

        jit_set_ex_opline(jit, opline);
        // ir_CALL_3 arguments evaluate
        // right-to-left: ir_CONST_U32 before
        // ir_CONST_FC_FUNC.
        let num_args = ir_const_u32(jctx(jit), (*opline).extended_value);
        let f = jit_const_func(
            jit,
            zend_jit_push_this_method_call_frame as usize,
            IR_FASTCALL_FUNC,
        );
        let ref_ = _ir_call_3(
            jctx(jit),
            IR_ADDR as ir_type,
            f,
            scope_ref,
            func_ref,
            num_args,
        );
        // ir_GUARD arguments evaluate right-to-left.
        let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
        _ir_guard(jctx(jit), ref_, stub);
        jit_store_ip(jit, ref_);

        if func.is_null() {
            cold_path = _ir_end(jctx(jit));
            _ir_if_true(jctx(jit), if_static);
        }
    }

    if func.is_null() || func_fn_flags(func) & ZEND_ACC_STATIC != 0 {
        if (*opline).op1_type == IS_UNUSED
            && (((*opline).op1.num & ZEND_FETCH_CLASS_MASK)
                == ZEND_FETCH_CLASS_PARENT
                || ((*opline).op1.num & ZEND_FETCH_CLASS_MASK)
                    == ZEND_FETCH_CLASS_SELF)
        {
            // op_array->fn_flags is at FUNC_FN_FLAGS_OFFSET
            // (common prefix), op_array->function_name at
            // FUNC_FUNCTION_NAME_OFFSET.
            let op_array_fn_flags =
                *((op_array as *const u8).add(FUNC_FN_FLAGS_OFFSET) as *const u32);
            if op_array_fn_flags & ZEND_ACC_STATIC != 0 {
                // ir_LOAD_A(jit_EX(This.value.ref))
                let a = jit_ex(jit, EX_THIS_OFFSET);
                scope_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            } else if op_array_fn_flags & ZEND_ACC_CLOSURE != 0
                || (*((op_array as *const u8).add(FUNC_FUNCTION_NAME_OFFSET)
                    as *const *const c_void))
                    .is_null()
            {
                /* Closures can be unbound, file/eval inherits This from the existing frame's scope. */
                let if_object: ir_ref;
                let mut values: ir_ref = IR_UNUSED;

                // ir_IF(ir_EQ(jit_Z_TYPE_ref(jit,
                //   jit_EX(This)), ir_CONST_U8(IS_OBJECT)))
                // right-to-left.
                let c = ir_const_u8(jctx(jit), IS_OBJECT);
                let this_addr = jit_ex(jit, EX_THIS_OFFSET);
                let t = jit_z_type_ref(jit, this_addr);
                let eq = cmpop(jit, IR_EQ, t, c);
                if_object = _ir_if(jctx(jit), eq);
                _ir_if_true(jctx(jit), if_object);
                // ir_END_PHI_list(values, ir_LOAD_A(
                //   ir_ADD_OFFSET(ir_LOAD_A(
                //     jit_EX(This.value.ref)),
                //     offsetof(zend_object, ce))))
                let a = jit_ex(jit, EX_THIS_OFFSET);
                let this_ptr = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                let a = jit_add_offset(jit, this_ptr, OBJECT_CE_OFFSET);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                values = _ir_end_phi_list(jctx(jit), values, val);
                _ir_if_false(jctx(jit), if_object);
                // ir_END_PHI_list(values, ir_LOAD_A(
                //   jit_EX(This.value.ref)))
                let a = jit_ex(jit, EX_THIS_OFFSET);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                values = _ir_end_phi_list(jctx(jit), values, val);
                scope_ref = _ir_phi_list(jctx(jit), values);
            } else {
                // ir_LOAD_A(ir_ADD_OFFSET(ir_LOAD_A(
                //   jit_EX(This.value.ref)),
                //   offsetof(zend_object, ce)))
                let a = jit_ex(jit, EX_THIS_OFFSET);
                let this_ptr = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                let a = jit_add_offset(jit, this_ptr, OBJECT_CE_OFFSET);
                scope_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            }
        }
        if zend_jit_push_call_frame(
            jit,
            opline,
            op_array,
            func,
            false,
            false,
            checked_stack,
            func_ref,
            scope_ref,
        ) == 0
        {
            return 0;
        }

        if func.is_null() {
            // ir_MERGE_2(cold_path, ir_END()): ir_END()
            // evaluates before the merge.
            let end = _ir_end(jctx(jit));
            _ir_merge_2(jctx(jit), cold_path, end);
        }
    }

    zend_jit_start_reuse_ip(jit);
    if zend_jit_needs_call_chain(
        call_info,
        b,
        op_array,
        ssa,
        ssa_op,
        opline,
        call_level,
        trace,
    ) != 0
    {
        if zend_jit_save_call_chain(jit, call_level as u32) == 0 {
            return 0;
        }
    } else {
        debug_assert!(call_level > 0);
        (*jit).delayed_call_level = call_level as u32;
        delayed_call_chain = true;
    }

    if !trace.is_null()
        && trace_op(trace) == ZEND_JIT_TRACE_END
        && trace_stop(trace) >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER as u8
    {
        if zend_jit_set_ip(jit, opline.add(1)) == 0 {
            return 0;
        }
    }

    1
}

// ---- zend_jit_ir.c:9447-9997 (R588 chunk 8 part B:
// ---- zend_jit_init_closure_call, zend_jit_send_val,
// ---- zend_jit_send_ref, zend_jit_send_var). Splice
// ---- into src/ext_opcache_jit_zend_jit_ir.rs at end
// ---- of module, after part A (C source order; part A
// ---- init_fcall/init_method_call/
// ---- init_static_method_call are translated in
// ---- parallel and are NOT called from this part).
// ---- Nothing here enables JIT.
//
// New constants (grep-verified in php-src headers):
// ZEND_SEND_VAR_NO_REF_EX=50, ZEND_SEND_VAL=65,
// ZEND_SEND_VAR_EX=66, ZEND_SEND_VAR_NO_REF=106,
// ZEND_SEND_VAL_EX=116, ZEND_SEND_FUNC_ARG=185
// (zend_vm_opcodes.h:174,189,190,229,239,308; u8,
// module opcode constants are u8),
// MAY_BE_CLASS_GUARD=1<<27
// (Zend/Optimizer/zend_inference.h:32),
// IS_REFERENCE_EX=778 (zend_types.h:856:
// IS_REFERENCE | refcounted<<8 | collectable<<8),
// GC_REFERENCE=26 (zend_types.h:834: IS_REFERENCE |
// GC_NOT_COLLECTABLE<<0), ZEND_SEND_BY_REF=1,
// ZEND_SEND_PREFER_REF=2 (zend_compile.h:1109-1110),
// MAX_ARG_FLAG_NUM=12 (zend_compile.h:1165),
// ZEND_CALL_SEND_ARG_BY_REF=1<<31
// (zend_compile.h:659), ZEND_ACC_VARIADIC=1<<14
// (zend_compile.h:354), ZEND_JIT_TRACE_INIT_CALL=4,
// ZEND_JIT_TRACE_END=8 (zend_jit_internal.h:365-374
// zend_jit_trace_op enum order; u8 because
// zend_jit_trace_rec.op is uint8_t).
// Field offsets/sizes (offsetof/sizeof probe compiled
// against the php-src headers 2026-12-24, not layout
// guesses): zend_object.ce=16 (sizeof zend_object
// 56); zend_closure.func.op_array.opcodes=160
// (func=56 + op_array.opcodes=104, both already
// landed as CLOSURE_FUNC_OFFSET /
// OP_ARRAY_OPCODES_OFFSET; sizeof zend_closure 344);
// zend_function.quick_arg_flags=0 (union overlay on
// type/arg_flags, zend_compile.h:600-602),
// common.num_args=32 (same offset as the existing
// OP_ARRAY_NUM_ARGS_OFFSET), common.arg_info=40,
// common.fn_flags=4 (existing FUNC_FN_FLAGS_OFFSET);
// zend_arg_info sizeof 32, type.type_mask=16
// (zend_type sizeof 16, type_mask@8);
// zend_reference sizeof 32, gc.u.type_info=4, val=8
// (existing ZEND_REFERENCE_VAL_OFFSET),
// sources.ptr=24; zend_execute_data func=24
// (existing EX_FUNC_OFFSET), This.u1.type_info=40
// (existing EX_THIS_TYPE_INFO_OFFSET);
// zend_jit_trace_rec sizeof 16, op=0 (u8), stop=2
// (u8), func=8 (ptr union); zend_ssa_var_info
// sizeof 40, type=0, ce=32, is_instanceof is bit 1
// of the flags byte at 4 (probe: setting it yields
// byte 0x02 at offset 4); zend_call_info sizeof 72.
// View gaps (no field invented; raw offset reads,
// func_type/func_fn_flags style): the module's
// zend_jit_trace_rec view is opaque [u64; 4] (32
// bytes, larger than the real 16; only pointers to
// it are used) and zend_ssa_var_info has only type_
// plus padding, so trace->op/stop/func and
// var_info->ce/is_instanceof go through the offset
// constants + small raw accessors below. Splice may
// instead give the views real fields and drop the
// accessors. zend_call_info (zend_call_graph.h:30)
// is added as an opaque 72-byte view only so
// zend_jit_needs_call_chain can mirror its C
// signature; part A needs the same type and the
// same zend_jit_needs_call_chain stub, the same
// trace_rec accessors and possibly the same
// ZEND_JIT_TRACE_* / MAY_BE_CLASS_GUARD /
// OBJECT_CE_OFFSET constants -- integrator dedup
// whichever part lands second. Part C likewise
// overlaps ZEND_SEND_BY_REF/ZEND_SEND_PREFER_REF/
// ZEND_CALL_SEND_ARG_BY_REF/FUNC_QUICK_ARG_FLAGS_
// OFFSET and the ARG_*_SENT_BY_REF wrappers.
// Import additions needed: none. _ir_if/_true/
// _false/_true_cold/_false_cold, _ir_end,
// _ir_end_list, _ir_merge_list, _ir_guard,
// _ir_guard_not, _ir_ijmp, _ir_load, _ir_store,
// _ir_call_1, ir_const_u32 and IR_AND/IR_EQ/IR_U32/
// IR_I32/IR_ADDR/IR_VOID/IR_NULL/IR_UNUSED/IR_FALSE
// are already imported; ir_AND_U32 is
// binop(jit, IR_AND, IR_U32, ..), ir_EQ is cmpop,
// ir_LOAD_A/U32 is _ir_load(IR_ADDR/IR_U32),
// ir_STORE is _ir_store, ir_ADD_OFFSET is
// jit_add_offset, ir_CONST_ADDR is jit_const_addr
// (the deduping jit_CONST_ADDR redefinition at
// zend_jit_ir.c:94, per chunk 8 convention),
// ir_CONST_FC_FUNC is jit_const_func with
// IR_FASTCALL_FUNC, ir_CONST_U32 is ir_const_u32,
// ir_IF/ir_IF_TRUE/ir_IF_FALSE{,_cold}/ir_END/
// ir_END_list (assigns back)/ir_MERGE_list/
// ir_MERGE_WITH/ir_MERGE_WITH_EMPTY_TRUE are the
// _ir_*/merge_with/merge_with_empty_true
// equivalents, ir_GUARD/ir_GUARD_NOT are
// _ir_guard/_ir_guard_not, ir_IJMP is _ir_ijmp,
// ir_CALL_1 is _ir_call_1, jit_STUB_ADDR is
// jit_stub_addr, jit_SIDE_EXIT is jit_side_exit,
// jit_RX(func) is jit_rx(jit, EX_FUNC_OFFSET),
// jit_RX(This.u1.type_info) is
// jit_rx(jit, EX_THIS_TYPE_INFO_OFFSET),
// jit_Z_PTR/jit_set_Z_PTR/jit_Z_TYPE/jit_ZVAL_ADDR/
// jit_set_Z_TYPE_INFO/jit_if_Z_TYPE/
// jit_if_not_Z_TYPE/jit_if_REFCOUNTED/
// jit_GC_ADDREF/jit_GC_DELREF/jit_set_GC_REFCOUNT/
// jit_ZVAL_COPY/jit_ZVAL_COPY_CONST/jit_FREE_OP/
// jit_EMALLOC/jit_EFREE/jit_SET_EX_OPLINE are the
// module's jit_z_ptr/jit_set_z_ptr/jit_z_type/
// jit_zval_addr/jit_set_z_type_info/jit_if_z_type/
// jit_if_not_z_type/jit_if_refcounted/
// jit_gc_addref/jit_gc_delref/jit_set_gc_refcount/
// jit_zval_copy/jit_zval_copy_const/jit_free_op/
// jit_emalloc/jit_efree/jit_set_ex_opline.
// OP1_ADDR() in zend_jit_send_ref is inlined
// (non-abs RT_CONSTANT is opline-relative, same
// shape as chunk 5-7 OP1_ADDR/RES_ADDR inlining; no
// new op_addr helper, to avoid colliding with
// parallel parts). RT_CONSTANT in zend_jit_send_val
// is the same opline-relative form.
// ARG_MUST/SHOULD/MAY_BE_SENT_BY_REF
// (zend_compile.h:1155-1163) are
// zend_check_arg_send_type (zend_compile.h:
// 1143-1153, static inline) translated verbatim
// below since the send builders call it at
// JIT-compile time; the three wrappers mirror the
// macros' masks (BY_REF / BY_REF|PREFER_REF /
// PREFER_REF). Note zend_check_arg_send_type
// decrements arg_num first and indexes
// common.arg_info[arg_num] (arg_info[-1] is the
// return-value info, never touched here since
// arg_num >= 1 at every call site).
// New extern "C" real symbol: zend_ce_closure
// (*mut c_void; zend_class_entry*, opaque here;
// zend_closures.h:36; read at JIT-compile time and
// taken as an IR constant, exactly as in C).
// New loud abort stubs: zend_jit_only_vars_by_
// reference via jit_deferred_abort!
// (zend_jit_helpers.c:2673, helpers chunk; builders
// only take its address as an IR constant, never
// called at JIT-compile time), and
// zend_jit_needs_call_chain as a signature stub
// (zend_jit.c:259, static there so no real symbol
// exists; it IS called at JIT-compile time by
// zend_jit_init_closure_call, so that function
// cannot run -- and the probe cannot compare it --
// until the zend_jit.c chunk lands the body;
// zend_jit_send_val/send_ref/send_var do not call
// it and stay probe-runnable except for the paths
// noted below).
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with, merge_with_empty_true, jit_const_addr,
// jit_const_func (+IR_FASTCALL_FUNC), jit_rx,
// jit_add_offset, jit_set_ex_opline, jit_zval_addr,
// jit_z_ptr, jit_set_z_ptr, jit_z_type,
// jit_set_z_type_info, jit_if_z_type,
// jit_if_not_z_type, jit_if_refcounted,
// jit_gc_addref, jit_gc_delref, jit_set_gc_refcount,
// jit_zval_copy, jit_zval_copy_const, jit_free_op,
// jit_emalloc, jit_efree, jit_zval_deref_ref,
// jit_zval_indirect_deref, jit_stub_addr
// (jit_stub_throw_cannot_pass_by_ref,
// jit_stub_exception_handler), jit_side_exit,
// zend_jit_reuse_ip, zend_jit_save_call_chain,
// zend_jit_set_ip, zend_jit_push_call_frame,
// zend_jit_check_exception, zend_jit_update_regs,
// zend_jit_trace_get_exit_point (existing loud
// abort stub; the class-guard, closure-call-guard
// and hot-trace exit paths below cannot run until
// the trace chunk lands),
// zend_jit_trace_get_exit_addr,
// zend_jit_undefined_op_helper (existing loud abort
// stub; address only), func_type, delayed_call_chain
// (bool static), jit_globals trigger/current_frame
// (call/func fields), (*jit).delayed_call_level,
// zend_op fields opcode/op1/op2/result/op1_type,
// zend_op_array view field opcodes (via
// (*func).op_array.opcodes), zend_ssa var_info,
// zend_ssa_op op2_use, MAY_BE_*/IS_* constants,
// ZREG_FP/ZREG_RX, zend_addr_mem_zval,
// zend_addr_ref_zval, zend_addr_const_zval, z_mode.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention
// (const/func/stub/exit-address arguments
// materialised before the left-hand load/lval
// argument), as in chunks 3-7. In particular
// ir_GUARD(ir_EQ(load, ir_CONST_ADDR(x)),
// ir_CONST_ADDR(exit)) materialises exit, then x,
// then the load chain; ir_AND_U32(load,
// ir_CONST_U32(mask)) materialises the mask first;
// ir_CALL_1 materialises the value argument before
// ir_CONST_FC_FUNC; ir_STORE(addr, ir_CONST_U32(v))
// materialises the constant before the address
// chain; ir_GUARD(ref, jit_STUB_ADDR(..))
// materialises the stub address first.
// Open points / preserved upstream quirks:
//   - zend_jit_init_closure_call dereferences
//     ssa->var_info[ssa_op->op2_use] unconditionally
//     in the first condition, before the
//     `ssa->var_info && ssa_op->op2_use >= 0` guard
//     that only protects the write-back; preserved
//     (a NULL var_info or negative op2_use crashes
//     exactly as in C).
//   - zend_jit_send_ref's `cold` parameter is
//     unused upstream (callers pass 0/1); kept in
//     the signature as _cold.
//   - zend_jit_send_var's hot-trace
//     ZEND_SEND_VAR_NO_REF_EX path emits the
//     ZVAL_COPY before the ARG_MAY_BE_SENT_BY_REF
//     check that can still return 0 ("don't
//     generate code that always throws"), leaving
//     already-emitted IR behind on failure;
//     preserved verbatim. The same path guards
//     ir_EQ(jit_Z_TYPE(..) /* U8 load */,
//     ir_CONST_U32(IS_REFERENCE)) -- mixed widths,
//     verbatim.
//   - The non-hot ZEND_SEND_VAR_NO_REF path calls
//     zend_jit_only_vars_by_reference +
//     check_exception with no ir_END_list after,
//     unlike the ZEND_SEND_VAR_NO_REF_EX path which
//     appends one; preserved.
//   - zend_jit_send_var compares op1_addr !=
//     op1_def_addr as raw zend_jit_addr values (not
//     zend_jit_same_addr); preserved.
//   - zend_jit_send_val's ZEND_SEND_VAL_EX
//     by-ref check: hot trace with a recorded call
//     func returns 0 at compile time when the arg
//     must be sent by ref; hot trace without one
//     falls into the runtime check and guards to
//     the VM exit instead of the cold throw stub;
//     preserved.
//   - delayed_call_chain is set to 1 (true) in
//     zend_jit_init_closure_call's else branch
//     together with jit->delayed_call_level, under
//     ZEND_ASSERT(call_level > 0); verbatim.

// MAY_BE_CLASS_GUARD (zend_inference.h:32).
pub const MAY_BE_CLASS_GUARD: u32 = 1 << 27;
// IS_REFERENCE_EX (zend_types.h:856).
pub const IS_REFERENCE_EX: u32 = 778;
// GC_REFERENCE (zend_types.h:834).
pub const GC_REFERENCE: u32 = 26;
// ZEND_SEND_BY_REF / ZEND_SEND_PREFER_REF
// (zend_compile.h:1109-1110).
pub const ZEND_SEND_BY_REF: u32 = 1;
pub const ZEND_SEND_PREFER_REF: u32 = 2;
// MAX_ARG_FLAG_NUM (zend_compile.h:1165).
pub const MAX_ARG_FLAG_NUM: u32 = 12;
// ZEND_CALL_SEND_ARG_BY_REF (zend_compile.h:659).
pub const ZEND_CALL_SEND_ARG_BY_REF: u32 = 1 << 31;
// ZEND_ACC_VARIADIC (zend_compile.h:354).
pub const ZEND_ACC_VARIADIC: u32 = 1 << 14;
// zend_jit_trace_op (zend_jit_internal.h:365-374).
// offsetof(zend_object, ce) (measured).
// offsetof(zend_closure, func.op_array.opcodes)
// (measured; CLOSURE_FUNC_OFFSET 56 +
// OP_ARRAY_OPCODES_OFFSET 104).
pub const CLOSURE_FUNC_OP_ARRAY_OPCODES_OFFSET: usize = 160;
// offsetof(zend_function, quick_arg_flags)
// (measured; union overlay at 0).
pub const FUNC_QUICK_ARG_FLAGS_OFFSET: usize = 0;
// offsetof(zend_function, common.arg_info)
// (measured).
pub const FUNC_ARG_INFO_OFFSET: usize = 40;
// sizeof(zend_arg_info) /
// offsetof(zend_arg_info, type.type_mask)
// (measured).
pub const SIZEOF_ZEND_ARG_INFO: usize = 32;
pub const ARG_INFO_TYPE_MASK_OFFSET: usize = 16;
// sizeof(zend_reference) /
// offsetof(zend_reference, gc.u.type_info) /
// offsetof(zend_reference, sources.ptr) (measured).
pub const SIZEOF_ZEND_REFERENCE: usize = 32;
pub const REFERENCE_GC_TYPE_INFO_OFFSET: usize = 4;
pub const REFERENCE_SOURCES_PTR_OFFSET: usize = 24;
// offsetof(zend_jit_trace_rec, op/stop/func)
// (measured; sizeof 16).
// offsetof(zend_ssa_var_info, ce) and the flags
// byte holding is_instanceof at bit 1 (measured;
// sizeof 40, type@0).
pub const SSA_VAR_INFO_CE_OFFSET: usize = 32;
pub const SSA_VAR_INFO_FLAGS_OFFSET: usize = 4;
pub const SSA_VAR_INFO_IS_INSTANCEOF_BIT: u8 = 1 << 1;

/// `zend_call_info` opaque view (zend_call_graph.h:
/// 30): sizeof 72 (measured). Only its pointer is
/// used here (NULL from zend_jit_init_closure_call).
extern "C" {
    /// zend_ce_closure (zend_closures.h:36);
    /// zend_class_entry* read at JIT-compile time.
    static mut zend_ce_closure: *mut c_void;
}

// zend_jit_helpers.c body lands with the helpers
// chunk; loud abort stub until then (round-582
// pattern), never a silent no-op. The builders
// below only take its address as an IR constant.
jit_deferred_abort!(zend_jit_only_vars_by_reference);

/// zend_jit_needs_call_chain (zend_jit.c:259) lands
/// with the zend_jit.c chunk; loud abort stub until
/// then (round-582 pattern), never a silent no-op.
/// Unlike the helper above it is called at
/// JIT-compile time, so zend_jit_init_closure_call
/// cannot run until that chunk lands.
// trace->op / trace->stop / trace->func raw reads
// at the measured offsets (the zend_jit_trace_rec
// view is opaque; see header note).
unsafe fn trace_rec_op(trace: *const zend_jit_trace_rec) -> u8 {
    *((trace as *const u8).add(TRACE_REC_OP_OFFSET))
}
unsafe fn trace_rec_stop(trace: *const zend_jit_trace_rec) -> u8 {
    *((trace as *const u8).add(TRACE_REC_STOP_OFFSET))
}
unsafe fn trace_rec_func(trace: *const zend_jit_trace_rec) -> *const zend_function {
    *((trace as *const u8).add(TRACE_REC_FUNC_OFFSET) as *const *const zend_function)
}

// ssa->var_info[i].ce / .is_instanceof raw access
// at the measured offsets (the zend_ssa_var_info
// view has only type_; see header note).
unsafe fn ssa_var_info_ce(info: *const zend_ssa_var_info) -> *mut c_void {
    *((info as *const u8).add(SSA_VAR_INFO_CE_OFFSET) as *const *mut c_void)
}
unsafe fn set_ssa_var_info_ce(info: *mut zend_ssa_var_info, ce: *mut c_void) {
    *((info as *mut u8).add(SSA_VAR_INFO_CE_OFFSET) as *mut *mut c_void) = ce;
}
unsafe fn clear_ssa_var_info_is_instanceof(info: *mut zend_ssa_var_info) {
    let flags = (info as *mut u8).add(SSA_VAR_INFO_FLAGS_OFFSET);
    *flags &= !SSA_VAR_INFO_IS_INSTANCEOF_BIT;
}

/// zend_check_arg_send_type (zend_compile.h:
/// 1143-1153), static inline upstream, translated
/// verbatim: the send builders call it at
/// JIT-compile time on the recorded call func.
pub unsafe fn zend_check_arg_send_type(
    zf: *const zend_function,
    mut arg_num: u32,
    mask: u32,
) -> bool {
    arg_num -= 1;
    // zf->common.num_args (offset 32, the existing
    // OP_ARRAY_NUM_ARGS_OFFSET).
    let num_args = *((zf as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32);
    if arg_num >= num_args {
        if func_fn_flags(zf) & ZEND_ACC_VARIADIC == 0 {
            return false;
        }
        arg_num = num_args;
    }
    // ZEND_ARG_SEND_MODE(&zf->common.arg_info[arg_num])
    // is (type.type_mask >> 25) & 3
    // (zend_compile.h:1118-1119, _ZEND_SEND_MODE_SHIFT
    // == _ZEND_TYPE_EXTRA_FLAGS_SHIFT == 25).
    let arg_info = *((zf as *const u8).add(FUNC_ARG_INFO_OFFSET) as *const *const u8);
    let type_mask = *(arg_info
        .add(arg_num as usize * SIZEOF_ZEND_ARG_INFO + ARG_INFO_TYPE_MASK_OFFSET)
        as *const u32);
    ((type_mask >> 25) & 3) & mask != 0
}

// ARG_MUST/SHOULD/MAY_BE_SENT_BY_REF
// (zend_compile.h:1155-1163).
pub unsafe fn arg_must_be_sent_by_ref(zf: *const zend_function, arg_num: u32) -> bool {
    zend_check_arg_send_type(zf, arg_num, ZEND_SEND_BY_REF)
}
pub unsafe fn arg_should_be_sent_by_ref(zf: *const zend_function, arg_num: u32) -> bool {
    zend_check_arg_send_type(zf, arg_num, ZEND_SEND_BY_REF | ZEND_SEND_PREFER_REF)
}
pub unsafe fn arg_may_be_sent_by_ref(zf: *const zend_function, arg_num: u32) -> bool {
    zend_check_arg_send_type(zf, arg_num, ZEND_SEND_PREFER_REF)
}

pub unsafe fn zend_jit_init_closure_call(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    b: u32,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    ssa_op: *const zend_ssa_op,
    call_level: c_int,
    trace: *mut zend_jit_trace_rec,
    checked_stack: c_int,
) -> c_int {
    let mut func: *mut zend_function = ::core::ptr::null_mut();
    let op2_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize);
    let ref_: ir_ref;

    ref_ = jit_z_ptr(jit, op2_addr);

    // ssa->var_info[ssa_op->op2_use] is dereferenced
    // unconditionally here, exactly as upstream.
    let var_info = (*ssa).var_info.add((*ssa_op).op2_use as usize);
    if ssa_var_info_ce(var_info) != zend_ce_closure
        && (*var_info).type_ & MAY_BE_CLASS_GUARD == 0
    {
        let exit_point =
            zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
        let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

        if exit_addr.is_null() {
            return 0;
        }

        // ir_GUARD(ir_EQ(ir_LOAD_A(ir_ADD_OFFSET(ref,
        //   offsetof(zend_object, ce))),
        //   ir_CONST_ADDR(zend_ce_closure)),
        //   ir_CONST_ADDR(exit_addr)) right-to-left.
        let exit_ref = jit_const_addr(jit, exit_addr as usize);
        let ce_ref = jit_const_addr(jit, zend_ce_closure as usize);
        let a = jit_add_offset(jit, ref_, OBJECT_CE_OFFSET);
        let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        let eq = cmpop(jit, IR_EQ, loaded, ce_ref);
        _ir_guard(jctx(jit), eq, exit_ref);

        if !(*ssa).var_info.is_null() && (*ssa_op).op2_use >= 0 {
            (*var_info).type_ |= MAY_BE_CLASS_GUARD;
            set_ssa_var_info_ce(var_info, zend_ce_closure);
            clear_ssa_var_info_is_instanceof(var_info);
        }
    }

    if !trace.is_null()
        && trace_rec_op(trace) == ZEND_JIT_TRACE_INIT_CALL
        && !trace_rec_func(trace).is_null()
        && func_type(trace_rec_func(trace)) == ZEND_USER_FUNCTION
    {
        let opcodes: *const zend_op;
        let exit_point: u32;
        let exit_addr: *const c_void;

        func = trace_rec_func(trace) as *mut zend_function;
        opcodes = (*func).op_array.opcodes;
        exit_point =
            zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_CLOSURE_CALL);
        exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if exit_addr.is_null() {
            return 0;
        }

        // ir_GUARD(ir_EQ(ir_LOAD_A(ir_ADD_OFFSET(ref,
        //   offsetof(zend_closure,
        //     func.op_array.opcodes))),
        //   ir_CONST_ADDR(opcodes)),
        //   ir_CONST_ADDR(exit_addr)) right-to-left.
        let exit_ref = jit_const_addr(jit, exit_addr as usize);
        let opcodes_ref = jit_const_addr(jit, opcodes as usize);
        let a = jit_add_offset(jit, ref_, CLOSURE_FUNC_OP_ARRAY_OPCODES_OFFSET);
        let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        let eq = cmpop(jit, IR_EQ, loaded, opcodes_ref);
        _ir_guard(jctx(jit), eq, exit_ref);
    }

    if (*jit).delayed_call_level != 0 {
        if zend_jit_save_call_chain(jit, (*jit).delayed_call_level) == 0 {
            return 0;
        }
    }

    if zend_jit_push_call_frame(
        jit,
        opline,
        ::core::ptr::null(),
        func,
        true,
        false,
        checked_stack,
        ref_,
        IR_UNUSED,
    ) == 0
    {
        return 0;
    }

    if zend_jit_needs_call_chain(
        ::core::ptr::null_mut(),
        b,
        op_array,
        ssa,
        ssa_op,
        opline,
        call_level,
        trace,
    ) != 0
    {
        if zend_jit_save_call_chain(jit, call_level as u32) == 0 {
            return 0;
        }
    } else {
        debug_assert!(call_level > 0);
        delayed_call_chain = true;
        (*jit).delayed_call_level = call_level as u32;
    }

    if !trace.is_null()
        && trace_rec_op(trace) == ZEND_JIT_TRACE_END
        && trace_rec_stop(trace)
            >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER as u8
    {
        if zend_jit_set_ip(jit, opline.add(1)) == 0 {
            return 0;
        }
    }

    1
}

pub unsafe fn zend_jit_send_val(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_addr: zend_jit_addr,
) -> c_int {
    let arg_num: u32 = (*opline).op2.num;
    let arg_addr: zend_jit_addr;

    debug_assert!((*opline).opcode == ZEND_SEND_VAL || arg_num <= MAX_ARG_FLAG_NUM);

    if zend_jit_reuse_ip(jit) == 0 {
        return 0;
    }

    if (*opline).opcode == ZEND_SEND_VAL_EX {
        let mask: u32 = ZEND_SEND_BY_REF << ((arg_num + 3) * 2);

        debug_assert!(arg_num <= MAX_ARG_FLAG_NUM);

        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
            && !jit_globals.current_frame.is_null()
            && !(*jit_globals.current_frame).call.is_null()
            && !(*(*jit_globals.current_frame).call).func.is_null()
        {
            if arg_must_be_sent_by_ref(
                (*(*jit_globals.current_frame).call).func,
                arg_num,
            ) {
                /* Don't generate code that always throws exception */
                return 0;
            }
        } else {
            // ir_AND_U32(ir_LOAD_U32(ir_ADD_OFFSET(
            //   ir_LOAD_A(jit_RX(func)),
            //   offsetof(zend_function,
            //     quick_arg_flags))),
            //   ir_CONST_U32(mask)) right-to-left.
            let c = ir_const_u32(jctx(jit), mask);
            let rx_func = jit_rx(jit, EX_FUNC_OFFSET);
            let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, rx_func);
            let a = jit_add_offset(jit, loaded, FUNC_QUICK_ARG_FLAGS_OFFSET);
            let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U32, flags, c);

            if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
                let exit_point =
                    zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
                let exit_addr = zend_jit_trace_get_exit_addr(exit_point);
                if exit_addr.is_null() {
                    return 0;
                }
                // ir_GUARD_NOT(cond, ir_CONST_ADDR(exit_addr))
                let exit_ref = jit_const_addr(jit, exit_addr as usize);
                _ir_guard_not(jctx(jit), cond, exit_ref);
            } else {
                let if_pass_by_ref: ir_ref;

                if_pass_by_ref = _ir_if(jctx(jit), cond);

                _ir_if_true_cold(jctx(jit), if_pass_by_ref);
                if z_mode(op1_addr) == IS_REG {
                    /* set type to avoid zval_ptr_dtor() on uninitialized value */
                    let addr =
                        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize);
                    jit_set_z_type_info(jit, addr, IS_UNDEF as u32);
                }
                jit_set_ex_opline(jit, opline);
                // ir_IJMP(jit_STUB_ADDR(jit,
                //   jit_stub_throw_cannot_pass_by_ref))
                let stub = jit_stub_addr(
                    jit,
                    jit_stub_id::jit_stub_throw_cannot_pass_by_ref,
                );
                _ir_ijmp(jctx(jit), stub);

                _ir_if_false(jctx(jit), if_pass_by_ref);
            }
        }
    }

    arg_addr = zend_addr_mem_zval(ZREG_RX as i32, (*opline).result.var as usize);

    if (*opline).op1_type == IS_CONST {
        // RT_CONSTANT(opline, opline->op1):
        // opline-relative (ZEND_USE_ABS_CONST_ADDR==0).
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *mut zval;

        jit_zval_copy_const(jit, arg_addr, MAY_BE_ANY, MAY_BE_ANY, zv, true);
    } else {
        jit_zval_copy(jit, arg_addr, MAY_BE_ANY, op1_addr, op1_info, false);
    }

    1
}

pub unsafe fn zend_jit_send_ref(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    mut op1_info: u32,
    _cold: c_int,
) -> c_int {
    let mut op1_addr: zend_jit_addr;
    let arg_addr: zend_jit_addr;
    let mut ref_path: ir_ref = IR_UNUSED;

    // OP1_ADDR() inlined (see header note).
    op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };
    arg_addr = zend_addr_mem_zval(ZREG_RX as i32, (*opline).result.var as usize);

    if zend_jit_reuse_ip(jit) == 0 {
        return 0;
    }

    if (*opline).op1_type == IS_VAR {
        if op1_info & MAY_BE_INDIRECT != 0 {
            op1_addr = jit_zval_indirect_deref(jit, op1_addr);
        }
    } else if (*opline).op1_type == IS_CV {
        if op1_info & MAY_BE_UNDEF != 0 {
            if op1_info & (MAY_BE_ANY | MAY_BE_REF) != 0 {
                // JIT: if (Z_TYPE_P(op1) == IS_UNDEF)
                let if_def = jit_if_not_z_type(jit, op1_addr, IS_UNDEF);
                _ir_if_false(jctx(jit), if_def);
                // JIT: ZVAL_NULL(op1)
                jit_set_z_type_info(jit, op1_addr, IS_NULL as u32);
                merge_with_empty_true(jit, if_def);
            }
            op1_info &= !MAY_BE_UNDEF;
            op1_info |= MAY_BE_NULL;
        }
    } else {
        unreachable!() // ZEND_UNREACHABLE()
    }

    if op1_info & (MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) != 0 {
        let ref_: ir_ref;
        let ref2: ir_ref;
        let ref_addr: zend_jit_addr;

        if op1_info & MAY_BE_REF != 0 {
            let if_ref: ir_ref;

            // JIT: if (Z_TYPE_P(op1) == IS_UNDEF)
            if_ref = jit_if_z_type(jit, op1_addr, IS_REFERENCE);
            _ir_if_true(jctx(jit), if_ref);
            // JIT: ref = Z_PTR_P(op1)
            let ref_tmp = jit_z_ptr(jit, op1_addr);
            // JIT: GC_ADDREF(ref)
            jit_gc_addref(jit, ref_tmp);
            // JIT: ZVAL_REFERENCE(arg, ref)
            jit_set_z_ptr(jit, arg_addr, ref_tmp);
            jit_set_z_type_info(jit, arg_addr, IS_REFERENCE_EX);
            ref_path = _ir_end(jctx(jit));
            _ir_if_false(jctx(jit), if_ref);
        }

        // JIT: ZVAL_NEW_REF(arg, varptr);
        // JIT: ref = emalloc(sizeof(zend_reference));
        ref_ = jit_emalloc(jit, SIZEOF_ZEND_REFERENCE, op_array, opline);
        // JIT: GC_REFCOUNT(ref) = 2
        jit_set_gc_refcount(jit, ref_, 2);
        // JIT: GC_TYPE(ref) = GC_REFERENCE
        // ir_STORE(ir_ADD_OFFSET(ref, offsetof(
        //   zend_reference, gc.u.type_info)),
        //   ir_CONST_U32(GC_REFERENCE)) right-to-left.
        let c = ir_const_u32(jctx(jit), GC_REFERENCE);
        let a = jit_add_offset(jit, ref_, REFERENCE_GC_TYPE_INFO_OFFSET);
        _ir_store(jctx(jit), a, c);
        // ir_STORE(ir_ADD_OFFSET(ref, offsetof(
        //   zend_reference, sources.ptr)), IR_NULL)
        let a = jit_add_offset(jit, ref_, REFERENCE_SOURCES_PTR_OFFSET);
        _ir_store(jctx(jit), a, IR_NULL);
        ref2 = jit_add_offset(jit, ref_, ZEND_REFERENCE_VAL_OFFSET);
        ref_addr = zend_addr_ref_zval(ref2);

        // JIT: ZVAL_COPY_VALUE(&ref->val, op1)
        jit_zval_copy(jit, ref_addr, MAY_BE_ANY, op1_addr, op1_info, false);

        // JIT: ZVAL_REFERENCE(arg, ref)
        jit_set_z_ptr(jit, op1_addr, ref_);
        jit_set_z_type_info(jit, op1_addr, IS_REFERENCE_EX);

        // JIT: ZVAL_REFERENCE(arg, ref)
        jit_set_z_ptr(jit, arg_addr, ref_);
        jit_set_z_type_info(jit, arg_addr, IS_REFERENCE_EX);
    }

    if ref_path != 0 {
        merge_with(jit, ref_path);
    }

    jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);

    1
}

pub unsafe fn zend_jit_send_var(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_def_addr: zend_jit_addr,
) -> c_int {
    let arg_num: u32 = (*opline).op2.num;
    let arg_addr: zend_jit_addr;
    let mut end_inputs: ir_ref = IR_UNUSED;

    debug_assert!(
        ((*opline).opcode != ZEND_SEND_VAR_EX
            && (*opline).opcode != ZEND_SEND_VAR_NO_REF_EX)
            || arg_num <= MAX_ARG_FLAG_NUM
    );

    arg_addr = zend_addr_mem_zval(ZREG_RX as i32, (*opline).result.var as usize);

    if zend_jit_reuse_ip(jit) == 0 {
        return 0;
    }

    if (*opline).opcode == ZEND_SEND_VAR_EX {
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
            && !jit_globals.current_frame.is_null()
            && !(*jit_globals.current_frame).call.is_null()
            && !(*(*jit_globals.current_frame).call).func.is_null()
        {
            if arg_should_be_sent_by_ref(
                (*(*jit_globals.current_frame).call).func,
                arg_num,
            ) {
                if zend_jit_send_ref(jit, opline, op_array, op1_info, 0) == 0 {
                    return 0;
                }
                return 1;
            }
        } else {
            let mask: u32 =
                (ZEND_SEND_BY_REF | ZEND_SEND_PREFER_REF) << ((arg_num + 3) * 2);

            // JIT: if (RX->func->quick_arg_flags & mask)
            // ir_IF(ir_AND_U32(ir_LOAD_U32(
            //   ir_ADD_OFFSET(ir_LOAD_A(jit_RX(func)),
            //     offsetof(zend_function,
            //       quick_arg_flags))),
            //   ir_CONST_U32(mask))) right-to-left.
            let c = ir_const_u32(jctx(jit), mask);
            let rx_func = jit_rx(jit, EX_FUNC_OFFSET);
            let loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, rx_func);
            let a = jit_add_offset(jit, loaded, FUNC_QUICK_ARG_FLAGS_OFFSET);
            let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U32, flags, c);
            let if_send_by_ref = _ir_if(jctx(jit), cond);
            _ir_if_true_cold(jctx(jit), if_send_by_ref);

            if zend_jit_send_ref(jit, opline, op_array, op1_info, 1) == 0 {
                return 0;
            }

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_send_by_ref);
        }
    } else if (*opline).opcode == ZEND_SEND_VAR_NO_REF_EX {
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
            && !jit_globals.current_frame.is_null()
            && !(*jit_globals.current_frame).call.is_null()
            && !(*(*jit_globals.current_frame).call).func.is_null()
        {
            if arg_should_be_sent_by_ref(
                (*(*jit_globals.current_frame).call).func,
                arg_num,
            ) {
                // JIT: ZVAL_COPY_VALUE(arg, op1)
                jit_zval_copy(jit, arg_addr, MAY_BE_ANY, op1_addr, op1_info, false);

                if !arg_may_be_sent_by_ref(
                    (*(*jit_globals.current_frame).call).func,
                    arg_num,
                ) {
                    if op1_info & MAY_BE_REF == 0 {
                        /* Don't generate code that always throws exception */
                        return 0;
                    } else {
                        let exit_point = zend_jit_trace_get_exit_point(
                            opline,
                            ZEND_JIT_EXIT_TO_VM,
                        );
                        let exit_addr =
                            zend_jit_trace_get_exit_addr(exit_point);
                        if exit_addr.is_null() {
                            return 0;
                        }

                        // JIT: if (Z_TYPE_P(op1) != IS_REFERENCE)
                        // ir_GUARD(ir_EQ(jit_Z_TYPE(jit,
                        //   op1_addr),
                        //   ir_CONST_U32(IS_REFERENCE)),
                        //   ir_CONST_ADDR(exit_addr))
                        // right-to-left.
                        let exit_ref = jit_const_addr(jit, exit_addr as usize);
                        let c = ir_const_u32(jctx(jit), IS_REFERENCE as u32);
                        let t = jit_z_type(jit, op1_addr);
                        let eq = cmpop(jit, IR_EQ, t, c);
                        _ir_guard(jctx(jit), eq, exit_ref);
                    }
                }
                return 1;
            }
        } else {
            let mut mask: u32 =
                (ZEND_SEND_BY_REF | ZEND_SEND_PREFER_REF) << ((arg_num + 3) * 2);
            let func: ir_ref;
            let if_send_by_ref: ir_ref;
            let if_prefer_ref: ir_ref;

            // JIT: if (RX->func->quick_arg_flags & mask)
            func = {
                let rx_func = jit_rx(jit, EX_FUNC_OFFSET);
                _ir_load(jctx(jit), IR_ADDR as ir_type, rx_func)
            };
            // ir_IF(ir_AND_U32(ir_LOAD_U32(
            //   ir_ADD_OFFSET(func, offsetof(
            //     zend_function, quick_arg_flags))),
            //   ir_CONST_U32(mask))) right-to-left.
            let c = ir_const_u32(jctx(jit), mask);
            let a = jit_add_offset(jit, func, FUNC_QUICK_ARG_FLAGS_OFFSET);
            let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U32, flags, c);
            if_send_by_ref = _ir_if(jctx(jit), cond);
            _ir_if_true_cold(jctx(jit), if_send_by_ref);

            mask = ZEND_SEND_PREFER_REF << ((arg_num + 3) * 2);

            // JIT: ZVAL_COPY_VALUE(arg, op1)
            jit_zval_copy(jit, arg_addr, MAY_BE_ANY, op1_addr, op1_info, false);

            if op1_info & MAY_BE_REF != 0 {
                let if_ref = jit_if_z_type(jit, arg_addr, IS_REFERENCE);
                _ir_if_true(jctx(jit), if_ref);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_if_false(jctx(jit), if_ref);
            }

            // JIT: if (RX->func->quick_arg_flags & mask)
            let c = ir_const_u32(jctx(jit), mask);
            let a = jit_add_offset(jit, func, FUNC_QUICK_ARG_FLAGS_OFFSET);
            let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U32, flags, c);
            if_prefer_ref = _ir_if(jctx(jit), cond);
            _ir_if_true(jctx(jit), if_prefer_ref);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_prefer_ref);

            if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
                let exit_point =
                    zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
                let exit_addr = zend_jit_trace_get_exit_addr(exit_point);
                if exit_addr.is_null() {
                    return 0;
                }
                // jit_SIDE_EXIT(jit, ir_CONST_ADDR(exit_addr))
                let exit_ref = jit_const_addr(jit, exit_addr as usize);
                jit_side_exit(jit, exit_ref);
            } else {
                jit_set_ex_opline(jit, opline);
                // ir_CALL_1(IR_VOID,
                //   ir_CONST_FC_FUNC(
                //     zend_jit_only_vars_by_reference),
                //   jit_ZVAL_ADDR(jit, arg_addr))
                // right-to-left.
                let arg = jit_zval_addr(jit, arg_addr);
                let f = jit_const_func(
                    jit,
                    zend_jit_only_vars_by_reference as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);
                zend_jit_check_exception(jit);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }

            _ir_if_false(jctx(jit), if_send_by_ref);
        }
    } else if (*opline).opcode == ZEND_SEND_FUNC_ARG {
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
            && !jit_globals.current_frame.is_null()
            && !(*jit_globals.current_frame).call.is_null()
            && !(*(*jit_globals.current_frame).call).func.is_null()
        {
            if arg_should_be_sent_by_ref(
                (*(*jit_globals.current_frame).call).func,
                arg_num,
            ) {
                if zend_jit_send_ref(jit, opline, op_array, op1_info, 0) == 0 {
                    return 0;
                }
                return 1;
            }
        } else {
            // JIT: if (RX->This.u1.type_info &
            //   ZEND_CALL_SEND_ARG_BY_REF)
            // ir_IF(ir_AND_U32(
            //   ir_LOAD_U32(jit_RX(This.u1.type_info)),
            //   ir_CONST_U32(ZEND_CALL_SEND_ARG_BY_REF)))
            // right-to-left.
            let c = ir_const_u32(jctx(jit), ZEND_CALL_SEND_ARG_BY_REF);
            let rx_this = jit_rx(jit, EX_THIS_TYPE_INFO_OFFSET);
            let type_info = _ir_load(jctx(jit), IR_U32 as ir_type, rx_this);
            let cond = binop(jit, IR_AND, IR_U32, type_info, c);
            let if_send_by_ref = _ir_if(jctx(jit), cond);
            _ir_if_true_cold(jctx(jit), if_send_by_ref);

            if zend_jit_send_ref(jit, opline, op_array, op1_info, 1) == 0 {
                return 0;
            }

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_send_by_ref);
        }
    }

    if op1_info & MAY_BE_UNDEF != 0 {
        let ref_: ir_ref;
        let mut if_def: ir_ref = IR_UNUSED;

        if op1_info & (MAY_BE_ANY | MAY_BE_REF) != 0 {
            if_def = jit_if_not_z_type(jit, op1_addr, IS_UNDEF);
            _ir_if_false_cold(jctx(jit), if_def);
        }

        // JIT: zend_jit_undefined_op_helper(opline->op1.var)
        jit_set_ex_opline(jit, opline);
        // ir_CALL_1(IR_I32, ir_CONST_FC_FUNC(
        //   zend_jit_undefined_op_helper),
        //   ir_CONST_U32(opline->op1.var))
        // right-to-left.
        let c = ir_const_u32(jctx(jit), (*opline).op1.var);
        let f = jit_const_func(
            jit,
            zend_jit_undefined_op_helper as usize,
            IR_FASTCALL_FUNC,
        );
        ref_ = _ir_call_1(jctx(jit), IR_I32 as ir_type, f, c);

        // JIT: ZVAL_NULL(arg)
        jit_set_z_type_info(jit, arg_addr, IS_NULL as u32);

        // JIT: check_exception
        // ir_GUARD(ref, jit_STUB_ADDR(jit,
        //   jit_stub_exception_handler)) right-to-left.
        let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
        _ir_guard(jctx(jit), ref_, stub);

        if op1_info & (MAY_BE_ANY | MAY_BE_REF) != 0 {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_true(jctx(jit), if_def);
        } else {
            if end_inputs != 0 {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_merge_list(jctx(jit), end_inputs);
            }
            return 1;
        }
    }

    if (*opline).opcode == ZEND_SEND_VAR_NO_REF {
        // JIT: ZVAL_COPY_VALUE(arg, op1)
        jit_zval_copy(jit, arg_addr, MAY_BE_ANY, op1_addr, op1_info, false);
        if op1_info & MAY_BE_REF != 0 {
            // JIT: if (Z_TYPE_P(arg) == IS_REFERENCE)
            let if_ref = jit_if_z_type(jit, arg_addr, IS_REFERENCE);
            _ir_if_true(jctx(jit), if_ref);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_ref);
        }
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
            let exit_point =
                zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
            let exit_addr = zend_jit_trace_get_exit_addr(exit_point);
            if exit_addr.is_null() {
                return 0;
            }
            // ir_GUARD(IR_FALSE, ir_CONST_ADDR(exit_addr))
            let exit_ref = jit_const_addr(jit, exit_addr as usize);
            _ir_guard(jctx(jit), IR_FALSE, exit_ref);
        } else {
            jit_set_ex_opline(jit, opline);
            // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
            //   zend_jit_only_vars_by_reference),
            //   jit_ZVAL_ADDR(jit, arg_addr))
            // right-to-left.
            let arg = jit_zval_addr(jit, arg_addr);
            let f = jit_const_func(
                jit,
                zend_jit_only_vars_by_reference as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);
            zend_jit_check_exception(jit);
        }
    } else {
        if op1_info & MAY_BE_REF != 0 {
            if (*opline).op1_type == IS_CV {
                let mut ref_: ir_ref;

                // JIT: ZVAL_DEREF(op1)
                ref_ = jit_zval_addr(jit, op1_addr);
                ref_ = jit_zval_deref_ref(jit, ref_);
                op1_addr = zend_addr_ref_zval(ref_);

                // JIT: ZVAL_COPY(arg, op1)
                jit_zval_copy(jit, arg_addr, MAY_BE_ANY, op1_addr, op1_info, true);
            } else {
                let if_ref: ir_ref;
                let ref_: ir_ref;
                let ref2: ir_ref;
                let refcount: ir_ref;
                let if_not_zero: ir_ref;
                let if_refcounted: ir_ref;
                let ref_addr: zend_jit_addr;

                // JIT: if (Z_TYPE_P(op1) == IS_REFERENCE)
                if_ref = jit_if_z_type(jit, op1_addr, IS_REFERENCE);
                _ir_if_true_cold(jctx(jit), if_ref);

                // JIT: ref = Z_COUNTED_P(op1);
                ref_ = jit_z_ptr(jit, op1_addr);
                ref2 = jit_add_offset(jit, ref_, ZEND_REFERENCE_VAL_OFFSET);
                ref_addr = zend_addr_ref_zval(ref2);

                // JIT: ZVAL_COPY_VALUE(arg, op1);
                jit_zval_copy(jit, arg_addr, MAY_BE_ANY, ref_addr, op1_info, false);

                // JIT: if (GC_DELREF(ref) != 0)
                refcount = jit_gc_delref(jit, ref_);
                if_not_zero = _ir_if(jctx(jit), refcount);
                _ir_if_true(jctx(jit), if_not_zero);

                // JIT: if (Z_REFCOUNTED_P(arg)
                if_refcounted = jit_if_refcounted(jit, arg_addr);
                _ir_if_true(jctx(jit), if_refcounted);
                // JIT: Z_ADDREF_P(arg)
                let arg_ptr = jit_z_ptr(jit, arg_addr);
                jit_gc_addref(jit, arg_ptr);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_if_false(jctx(jit), if_refcounted);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);

                _ir_if_false(jctx(jit), if_not_zero);

                // JIT: efree(ref)
                let _ = jit_efree(jit, ref_, SIZEOF_ZEND_REFERENCE, op_array, opline);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);

                _ir_if_false(jctx(jit), if_ref);

                // JIT: ZVAL_COPY_VALUE(arg, op1);
                jit_zval_copy(jit, arg_addr, MAY_BE_ANY, op1_addr, op1_info, false);
            }
        } else {
            if op1_addr != op1_def_addr {
                if zend_jit_update_regs(
                    jit,
                    (*opline).op1.var,
                    op1_addr,
                    op1_def_addr,
                    op1_info,
                ) == 0
                {
                    return 0;
                }
                if z_mode(op1_def_addr) == IS_REG && z_mode(op1_addr) != IS_REG {
                    op1_addr = op1_def_addr;
                }
            }

            // JIT: ZVAL_COPY_VALUE(arg, op1)
            jit_zval_copy(
                jit,
                arg_addr,
                MAY_BE_ANY,
                op1_addr,
                op1_info,
                (*opline).op1_type == IS_CV,
            );
        }
    }

    if end_inputs != 0 {
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
        _ir_merge_list(jctx(jit), end_inputs);
    }

    1
}

// ---- zend_jit_ir.c:9998-10088 (R588 chunk 8 part C:
// ---- zend_jit_check_func_arg and
// ---- zend_jit_check_undef_args). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module (after chunk 8 parts A/B); nothing here
// ---- enables JIT. Both are static upstream but
// ---- called from zend_jit.c:2156/2161 and
// ---- zend_jit_trace.c:5425/5434 (the TU #includes
// ---- this file), so they are pub here for those
// ---- later chunks.
//
// New constants (grep-verified in php-src headers):
// ZEND_SEND_BY_REF=1, ZEND_SEND_PREFER_REF=2
// (zend_compile.h:1109-1110, u32),
// ZEND_CALL_SEND_ARG_BY_REF=1u<<31,
// ZEND_CALL_MAY_HAVE_UNDEF=1<<26
// (zend_compile.h:652,659, u32; the other
// ZEND_CALL_* bits landed with earlier chunks),
// ZEND_ACC_VARIADIC=1<<14 (zend_compile.h:354, u32),
// _ZEND_SEND_MODE_SHIFT=25 (=
// _ZEND_TYPE_EXTRA_FLAGS_SHIFT, zend_compile.h:1117,
// zend_types.h:145),
// TRACE_FRAME_MASK_LAST_SEND_BY_REF=0x00000002,
// TRACE_FRAME_MASK_LAST_SEND_BY_VAL=0x00000004
// (zend_jit_internal.h:588-589, u32; the
// TRACE_FRAME_IS/SET_LAST_SEND_BY_* macros at
// zend_jit_internal.h:612-615,639-646 are expanded
// inline on the existing zend_jit_trace_stack_frame
// view's _info field).
// Overlap warning: chunk 8 part B (zend_jit_send_val /
// send_var) uses ZEND_SEND_BY_REF,
// ZEND_SEND_PREFER_REF, ZEND_CALL_SEND_ARG_BY_REF,
// offsetof(zend_function, quick_arg_flags) and
// ARG_SHOULD_BE_SENT_BY_REF too; if part B already
// landed definitions with these names/values, drop
// the duplicates below at splice time.
// Field offsets (layout-derived from the headers,
// NOT offsetof-probed; integrator probe-check):
// FUNC_QUICK_ARG_FLAGS_OFFSET=0 (quick_arg_flags is
// a direct member of union _zend_function,
// zend_compile.h:600-602, so it overlays
// type/arg_flags/fn_flags; jit_add_offset with 0 is
// a no-op, exactly the C ir_ADD_OFFSET shape),
// FUNC_ARG_INFO_OFFSET=40 (common prefix:
// num_args@32 is the existing measured
// OP_ARRAY_NUM_ARGS_OFFSET, required_num_args@36,
// arg_info@40, attributes@48, run_time_cache@56,
// doc_comment@64, T@72 measured -- consistent),
// ARG_INFO_TYPE_MASK_OFFSET=16 and
// ZEND_ARG_INFO_SIZE=32 (zend_arg_info,
// zend_compile.h:498-502: name@0, type@8 with
// zend_type ptr@8/type_mask@16, default_value@24).
// Existing offsets relied on: EX_CALL_OFFSET=8
// (jit_EX(call)), EX_FUNC_OFFSET=24 (jit_CALL(rx,
// func)), EX_THIS_TYPE_INFO_OFFSET=40
// (jit_CALL(ref, This.u1.type_info); the undef check
// loads the byte at +3, i.e. 43).
// Import additions: none. IR_AND/IR_OR/IR_U8/IR_U32/
// IR_ADDR/IR_I32, _ir_load, _ir_store, _ir_if,
// _ir_if_true_cold, _ir_if_false, _ir_end,
// _ir_guard_not, _ir_call_1, ir_const_u8/u32 are
// already imported; ir_AND_U8/U32 and ir_OR_U32 are
// binop(jit, IR_AND/IR_OR, IR_U8/IR_U32, ..),
// ir_LOAD_A/U8/U32 are _ir_load with
// IR_ADDR/IR_U8/IR_U32, ir_STORE is _ir_store,
// ir_IF/ir_IF_TRUE_cold/ir_IF_FALSE/ir_END are the
// _ir_* functions, ir_ADD_OFFSET is jit_add_offset,
// ir_CONST_U8/U32 are ir_const_u8/u32,
// ir_CONST_FC_FUNC is jit_const_func with
// IR_FASTCALL_FUNC, ir_CALL_1 is _ir_call_1,
// ir_GUARD_NOT is _ir_guard_not, ir_MERGE_WITH is
// merge_with, ir_MERGE_WITH_EMPTY_FALSE is
// merge_with_empty_false, jit_IP is jit_ip,
// jit_EX(call) is jit_ex(jit, EX_CALL_OFFSET),
// jit_CALL(x, field) is jit_call(jit, x, offset),
// jit_SET_EX_OPLINE is jit_set_ex_opline,
// jit_STUB_ADDR(jit, jit_stub_exception_handler) is
// jit_stub_addr(jit,
// jit_stub_id::jit_stub_exception_handler).
// ARG_SHOULD_BE_SENT_BY_REF(func, arg_num)
// (zend_compile.h:1158-1159) is the static inline
// zend_check_arg_send_type (zend_compile.h:
// 1145-1156) called at JIT-compile time; it is
// translated verbatim below (raw offset reads, the
// zend_function view has no common member), not an
// extern -- there is no such link symbol. Same
// overlap warning as above if part B defined it.
// New extern "C" (real Zend symbol, address taken
// as an IR constant only, never called at
// JIT-compile time here; declared with a c_void*
// parameter because the module has no
// zend_execute_data view, return is zend_result):
// zend_handle_undef_args (zend_execute.h:522,
// zend_execute.c:5627; already implemented in
// src/zend_execute.rs, so the probe may run this
// path -- no deferred stub in this part).
// Existing helpers relied on: jctx, binop,
// merge_with, merge_with_empty_false,
// jit_const_func (+IR_FASTCALL_FUNC), jit_call,
// jit_ex, jit_ip, jit_add_offset, jit_set_ex_opline,
// jit_stub_addr, zend_jit_reuse_ip, func_fn_flags,
// jit_globals trigger/current_frame,
// zend_jit_trace_stack_frame fields call/func/_info,
// zend_op field op2.num, (*jit).reuse_ip,
// ZEND_JIT_ON_HOT_TRACE.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention (the
// ir_CONST_U32/U8 operand materialises before the
// left-hand load chain is combined), as in chunks
// 3-7. In the OR/AND call-flag stores the address
// ref is a plain variable by then, so the order is
// const, load, combine, store, as in chunk 8's
// push_call_frame stores. ir_GUARD_NOT materialises
// jit_STUB_ADDR before the guard; ir_CALL_1's call
// argument is a plain variable, so only
// ir_CONST_FC_FUNC emits.
// No ZEND_ASSERT in this range.
// Open points / preserved upstream quirks:
//   - Hot-trace path: when the trace frame's last
//     send mode already matches, nothing is emitted
//     at all; the state lives only in the frame's
//     _info bits, and each SET clears the opposite
//     bit (two separate _info updates, verbatim).
//   - Non-trace path always emits both branches
//     (IF_TRUE_cold ORs the by-ref bit, IF_FALSE
//     ANDs it off) keyed on the runtime
//     quick_arg_flags mask; there is no
//     MAX_ARG_FLAG_NUM assert in this function
//     (unlike zend_jit_send_val), the caller
//     guarantees arg_num fits the quick flags.
//     mask uses wrapping_shl: identical for valid
//     arg_num, where C would be UB for a shift
//     >= 32.
//   - zend_jit_check_undef_args tests only the top
//     byte of This.u1.type_info (+3, flag >> 24),
//     a little-endian assumption kept verbatim;
//     ir_GUARD_NOT on the zend_result continues on
//     SUCCESS (0) and exits to the exception
//     handler on FAILURE (-1, nonzero).
//   - FUNC_QUICK_ARG_FLAGS_OFFSET /
//     FUNC_ARG_INFO_OFFSET / ARG_INFO_* are
//     layout-derived, not offsetof-probed (see
//     above); probe-check at splice time.

pub const ZEND_CALL_MAY_HAVE_UNDEF: u32 = 1 << 26;
// _ZEND_SEND_MODE_SHIFT == _ZEND_TYPE_EXTRA_FLAGS_SHIFT.
pub const _ZEND_SEND_MODE_SHIFT: u32 = 25;
pub const TRACE_FRAME_MASK_LAST_SEND_BY_REF: u32 = 0x0000_0002;
pub const TRACE_FRAME_MASK_LAST_SEND_BY_VAL: u32 = 0x0000_0004;

// zend_function / zend_arg_info field offsets
// (layout-derived, see header note; probe-check).
pub const ZEND_ARG_INFO_SIZE: usize = 32;

extern "C" {
    // zend_handle_undef_args(zend_execute_data *call)
    // -> zend_result; address taken only.
    fn zend_handle_undef_args(call: *mut c_void) -> c_int;
}

// zend_check_arg_send_type (zend_compile.h:1145-1156,
// static inline; ARG_SHOULD_BE_SENT_BY_REF is this
// with mask ZEND_SEND_BY_REF|ZEND_SEND_PREFER_REF).
// common.num_args is at the existing measured
// OP_ARRAY_NUM_ARGS_OFFSET (common prefix),
// common.fn_flags via func_fn_flags, common.arg_info
// at FUNC_ARG_INFO_OFFSET; ZEND_ARG_SEND_MODE is
// (type.type_mask >> _ZEND_SEND_MODE_SHIFT) & 3.
pub unsafe fn zend_jit_check_func_arg(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
) -> c_int {
    let arg_num: u32 = (*opline).op2.num;
    let mut ref_: ir_ref;

    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
        && !jit_globals.current_frame.is_null()
        && !(*jit_globals.current_frame).call.is_null()
        && !(*(*jit_globals.current_frame).call).func.is_null()
    {
        // ARG_SHOULD_BE_SENT_BY_REF(
        //   JIT_G(current_frame)->call->func, arg_num)
        if zend_check_arg_send_type(
            (*(*jit_globals.current_frame).call).func,
            arg_num,
            ZEND_SEND_BY_REF | ZEND_SEND_PREFER_REF,
        ) {
            // !TRACE_FRAME_IS_LAST_SEND_BY_REF(
            //   JIT_G(current_frame)->call)
            if (*(*jit_globals.current_frame).call)._info
                & TRACE_FRAME_MASK_LAST_SEND_BY_REF
                == 0
            {
                // TRACE_FRAME_SET_LAST_SEND_BY_REF(...)
                (*(*jit_globals.current_frame).call)._info |=
                    TRACE_FRAME_MASK_LAST_SEND_BY_REF;
                (*(*jit_globals.current_frame).call)._info &=
                    !TRACE_FRAME_MASK_LAST_SEND_BY_VAL;
                // JIT: ZEND_ADD_CALL_FLAG(EX(call), ZEND_CALL_SEND_ARG_BY_REF);
                if (*jit).reuse_ip {
                    ref_ = jit_ip(jit);
                } else {
                    let a = jit_ex(jit, EX_CALL_OFFSET);
                    ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                }
                ref_ = jit_call(jit, ref_, EX_THIS_TYPE_INFO_OFFSET);
                // ir_STORE(ref, ir_OR_U32(ir_LOAD_U32(ref),
                //   ir_CONST_U32(ZEND_CALL_SEND_ARG_BY_REF)))
                // right-to-left.
                let c = ir_const_u32(jctx(jit), ZEND_CALL_SEND_ARG_BY_REF);
                let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
                let v = binop(jit, IR_OR, IR_U32, cur, c);
                _ir_store(jctx(jit), ref_, v);
            }
        } else {
            // !TRACE_FRAME_IS_LAST_SEND_BY_VAL(
            //   JIT_G(current_frame)->call)
            if (*(*jit_globals.current_frame).call)._info
                & TRACE_FRAME_MASK_LAST_SEND_BY_VAL
                == 0
            {
                // TRACE_FRAME_SET_LAST_SEND_BY_VAL(...)
                (*(*jit_globals.current_frame).call)._info |=
                    TRACE_FRAME_MASK_LAST_SEND_BY_VAL;
                (*(*jit_globals.current_frame).call)._info &=
                    !TRACE_FRAME_MASK_LAST_SEND_BY_REF;
                // JIT: ZEND_DEL_CALL_FLAG(EX(call), ZEND_CALL_SEND_ARG_BY_REF);
                if (*jit).reuse_ip {
                    ref_ = jit_ip(jit);
                } else {
                    let a = jit_ex(jit, EX_CALL_OFFSET);
                    ref_ = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                }
                ref_ = jit_call(jit, ref_, EX_THIS_TYPE_INFO_OFFSET);
                // ir_STORE(ref, ir_AND_U32(ir_LOAD_U32(ref),
                //   ir_CONST_U32(~ZEND_CALL_SEND_ARG_BY_REF)))
                // right-to-left.
                let c = ir_const_u32(jctx(jit), !ZEND_CALL_SEND_ARG_BY_REF);
                let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
                let v = binop(jit, IR_AND, IR_U32, cur, c);
                _ir_store(jctx(jit), ref_, v);
            }
        }
    } else {
        // JIT: if (QUICK_ARG_SHOULD_BE_SENT_BY_REF(EX(call)->func, arg_num)) {
        let mask: u32 = (ZEND_SEND_BY_REF | ZEND_SEND_PREFER_REF)
            .wrapping_shl(arg_num.wrapping_add(3).wrapping_mul(2));
        let rx: ir_ref;
        let if_ref: ir_ref;
        let cold_path: ir_ref;

        if zend_jit_reuse_ip(jit) == 0 {
            return 0;
        }

        rx = jit_ip(jit);

        // ir_AND_U32(ir_LOAD_U32(ir_ADD_OFFSET(
        //   ir_LOAD_A(jit_CALL(rx, func)),
        //   offsetof(zend_function, quick_arg_flags))),
        //   ir_CONST_U32(mask)) right-to-left.
        let c = ir_const_u32(jctx(jit), mask);
        let a = jit_call(jit, rx, EX_FUNC_OFFSET);
        let func = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        let a = jit_add_offset(jit, func, FUNC_QUICK_ARG_FLAGS_OFFSET);
        let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
        ref_ = binop(jit, IR_AND, IR_U32, flags, c);
        if_ref = _ir_if(jctx(jit), ref_);
        _ir_if_true_cold(jctx(jit), if_ref);

        // JIT: ZEND_ADD_CALL_FLAG(EX(call), ZEND_CALL_SEND_ARG_BY_REF);
        ref_ = jit_call(jit, rx, EX_THIS_TYPE_INFO_OFFSET);
        // ir_STORE(ref, ir_OR_U32(ir_LOAD_U32(ref),
        //   ir_CONST_U32(ZEND_CALL_SEND_ARG_BY_REF)))
        // right-to-left.
        let c = ir_const_u32(jctx(jit), ZEND_CALL_SEND_ARG_BY_REF);
        let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
        let v = binop(jit, IR_OR, IR_U32, cur, c);
        _ir_store(jctx(jit), ref_, v);

        cold_path = _ir_end(jctx(jit));
        _ir_if_false(jctx(jit), if_ref);

        // JIT: ZEND_DEL_CALL_FLAG(EX(call), ZEND_CALL_SEND_ARG_BY_REF);
        ref_ = jit_call(jit, rx, EX_THIS_TYPE_INFO_OFFSET);
        // ir_STORE(ref, ir_AND_U32(ir_LOAD_U32(ref),
        //   ir_CONST_U32(~ZEND_CALL_SEND_ARG_BY_REF)))
        // right-to-left.
        let c = ir_const_u32(jctx(jit), !ZEND_CALL_SEND_ARG_BY_REF);
        let cur = _ir_load(jctx(jit), IR_U32 as ir_type, ref_);
        let v = binop(jit, IR_AND, IR_U32, cur, c);
        _ir_store(jctx(jit), ref_, v);

        merge_with(jit, cold_path);
    }

    1
}

pub unsafe fn zend_jit_check_undef_args(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
) -> c_int {
    let call: ir_ref;
    let if_may_have_undef: ir_ref;
    let ret: ir_ref;

    if (*jit).reuse_ip {
        call = jit_ip(jit);
    } else {
        let a = jit_ex(jit, EX_CALL_OFFSET);
        call = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
    }

    // ir_IF(ir_AND_U8(ir_LOAD_U8(ir_ADD_OFFSET(call,
    //   offsetof(zend_execute_data,
    //     This.u1.type_info) + 3)),
    //   ir_CONST_U8(ZEND_CALL_MAY_HAVE_UNDEF >> 24)))
    // right-to-left.
    let c = ir_const_u8(jctx(jit), (ZEND_CALL_MAY_HAVE_UNDEF >> 24) as u8);
    let a = jit_add_offset(jit, call, EX_THIS_TYPE_INFO_OFFSET + 3);
    let b = _ir_load(jctx(jit), IR_U8 as ir_type, a);
    let cond = binop(jit, IR_AND, IR_U8, b, c);
    if_may_have_undef = _ir_if(jctx(jit), cond);

    _ir_if_true_cold(jctx(jit), if_may_have_undef);
    jit_set_ex_opline(jit, opline);
    // ir_CALL_1(IR_I32,
    //   ir_CONST_FC_FUNC(zend_handle_undef_args), call)
    let f = jit_const_func(
        jit,
        zend_handle_undef_args as usize,
        IR_FASTCALL_FUNC,
    );
    ret = _ir_call_1(jctx(jit), IR_I32 as ir_type, f, call);
    // ir_GUARD_NOT(ret,
    //   jit_STUB_ADDR(jit, jit_stub_exception_handler))
    // right-to-left.
    let addr = jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
    _ir_guard_not(jctx(jit), ret, addr);
    merge_with_empty_false(jit, if_may_have_undef);

    1
}

// ---- zend_jit.c:568-609 + 712-853 (R588 chunk 8
// ---- part E: zend_get_known_class,
// ---- zend_jit_class_may_be_modified,
// ---- zend_jit_may_be_modified, and the trailing
// ---- zend_jit_status at 835-853). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module, AFTER part A (this part reuses part A's
// ---- zend_class_entry view, ZEND_ACC_LINKED,
// ---- ZEND_FETCH_CLASS_SELF/PARENT/MASK and the
// ---- op_array_scope/func_scope raw readers, and
// ---- replaces part A's loud abort stubs for
// ---- zend_jit_may_be_modified / zend_get_known_class
// ---- -- delete those two stubs at splice time;
// ---- zend_jit_needs_call_chain's stub stays);
// ---- nothing here enables JIT.
//
// Signatures are IDENTICAL to part A's stubs (no
// incompatibility): zend_jit_may_be_modified(func:
// *const zend_function, called_from: *const
// zend_op_array) -> bool; zend_get_known_class(
// op_array: *const zend_op_array, opline: *const
// zend_op, op_type: u8, op: znode_op) -> *mut
// zend_class_entry. New: zend_jit_class_may_be_
// modified(ce: *const zend_class_entry, called_from:
// *const zend_op_array) -> bool (C static, pub here
// like the other two) and zend_jit_status(ret: *mut
// zval) (C ZEND_EXT_API void; plain pub unsafe fn,
// NOT #[no_mangle] -- exporting the symbol is the
// zend_jit.c chunk's wiring decision, flagged here).
// C bool returns 1/0 are true/false.
// New constants (grep-verified in php-src and
// value-printed by the offsetof probe below):
// ZEND_INTERNAL_CLASS=1, ZEND_USER_CLASS=2 (u8,
// zend_compile.h:1072-1073; ce->type is C char, read
// as u8 -- values 1/2, sign never observable),
// ZEND_ACC_TRAIT=1<<1 (zend_compile.h:283; NOTE same
// bit as part A's ZEND_ACC_PROTECTED, different
// field: ce_flags here, fn_flags there),
// ZEND_ACC_PRELOADED=1<<10 (zend_compile.h:251; read
// from BOTH ce_flags and fn_flags upstream, same
// constant), ZEND_ACC_TRAIT_CLONE=1<<20
// (zend_compile.h:374, fn_flags), ZEND_FETCH_CLASS_
// TRAIT=6, ZEND_FETCH_CLASS_NO_AUTOLOAD=0x80,
// ZEND_FETCH_CLASS_SILENT=0x0100 (u32,
// zend_compile.h:1033,1035,1036; combo passed to
// zend_fetch_class_by_name is 0x186), BP_JIT_IS=6
// (c_int, zend_jit.c:808), PROFITABILITY_CHECKS=1
// (c_int, zend_jit.c:803-805 default; neither has a
// caller in chunk 8, emitted so the 784-833 stretch
// is accounted for, dedupe if a later chunk emits
// them too). IS_CONST/IS_UNUSED/IS_STRING,
// ZEND_INTERNAL_FUNCTION/ZEND_USER_FUNCTION already
// in the module; ZEND_ACC_LINKED /
// ZEND_FETCH_CLASS_SELF/PARENT/MASK from part A.
// Field offsets (offsetof-probed 2026-12-24 with a
// small C program including main/php.h,
// Zend/zend_compile.h and Zend/zend_execute.h
// against the built php-src tree, gcc -I. -Imain
// -IZend -ITSRM -Iext/date/lib; all values below are
// the probe's printed output, not layout guesses):
// zend_class_entry type=0, name=8, parent=16,
// ce_flags=28 (part A's CE_CE_FLAGS_OFFSET, read via
// the view's ce_flags field), function_table=64
// (part A), num_interfaces=424, num_traits=428,
// interfaces=440, trait_names=448,
// info.user.filename=504, sizeof=520 (part A's view
// only names ce_flags/function_table and is 120
// bytes, so every other ce field here is a raw
// offset read, func_type/func_fn_flags style; the
// view is NOT extended, to avoid colliding with
// part A); zend_class_name name=0, lc_name=8,
// sizeof=16 (new view below); zend_op_array type=0,
// fn_flags=4 (existing FUNC_FN_FLAGS_OFFSET), scope
// =16 (part A OP_ARRAY_SCOPE_OFFSET), filename=168
// (the module view's filename field), sizeof=256;
// zend_function type=0, common.fn_flags=4,
// op_array.filename=168, op_array.scope=16.
// ZEND_USE_ABS_CONST_ADDR=0 probe-confirmed, so
// RT_CONSTANT(opline, op) is the opline-relative
// form (zend_compile.h:820-822), same inlining as
// chunks 5-8A; Z_STR_P(zv) is (*zv).value.ptr cast.
// Import additions needed: none (c_char/c_int/c_void
// and the zval/zend_op/zend_op_array/zend_function/
// zend_string views, z_type_p, func_type,
// func_fn_flags, IS_ARRAY_EX, jit_globals,
// dasm_buf/dasm_end/dasm_ptr, _zend_new_array_0
// extern are already in the module).
// New extern "C" (real Zend symbols, called at
// JIT-compile time exactly as in C; NO loud abort
// stubs in this part -- every callee is either a
// real Zend symbol or defined here):
// zend_lookup_class_ex(*mut zend_string, *mut
// zend_string, u32) -> *mut zend_class_entry
// (zend_execute.h:53), zend_fetch_class_by_name
// (same shape, zend_execute.h:482),
// add_assoc_bool_ex/add_assoc_long_ex/
// add_assoc_zval_ex (zend_API.h:590,588,599; the
// add_assoc_bool/long/zval inline wrappers at
// zend_API.h:607,601,634 are inlined with literal
// strlen key lengths). array_init(&stats) is
// ZVAL_ARR(&stats, zend_new_array(0))
// (zend_API.h:538); zend_new_array(0) with the
// constant 0 is _zend_new_array_0() in the
// non-debug builtin-constant-p form (zend_hash.h:
// 347-356; the module already declares that extern
// and uses it the same way), ZVAL_ARR is
// value.ptr + u1.type_info=IS_ARRAY_EX
// (zend_types.h:1169-1175).
// Probe reachability: with these real definitions
// part A's builders now run PAST zend_get_known_
// class (init_static_method_call, before any IR)
// and zend_jit_may_be_modified (init_method_call /
// init_static_method_call when func is non-null);
// they still abort at part A's zend_jit_needs_call_
// chain stub at the end, and hot-trace paths at the
// existing zend_jit_trace_get_exit_point stub.
// zend_lookup_class_ex is called with
// ZEND_FETCH_CLASS_NO_AUTOLOAD and the trait fetch
// with NO_AUTOLOAD|SILENT, so neither autoloads nor
// throws at JIT-compile time, exactly as in C.
// Trailing 784-833 disposition (in the stated
// 762-853 range but not functions): OP_RANGE /
// OP1_RANGE / OP2_RANGE / OP1_DATA_RANGE macros
// (784-792) are NOT emitted -- the module's
// zend_ssa_var_info view has no has_range/range
// fields (padding only), so a faithful form needs
// that view extended in place by the integrator;
// no chunk 8 builder calls them. The #include lines
// (zend_jit_helpers.c, zend_cpuinfo.h,
// zend_jit_ir.c), GCC_GLOBAL_REGS (already in the
// module, =1), the clang diagnostic pragmas and the
// _WIN32/sys/mman include block are structural and
// already reflected in the module layout; nothing
// emitted for them.
// Open points / preserved upstream quirks:
//   - The _WIN32 ASLR branches (internal class /
//     internal function return 1) are not compiled
//     on this target, exactly as in the C build;
//     the non-Windows return 0 forms are translated.
//   - zend_get_known_class SELF returns
//     op_array->scope with NO internal-class /
//     filename check (unlike the IS_CONST and PARENT
//     paths); preserved verbatim.
//   - ce->parent is a union with parent_name
//     (zend.h:150-154): in zend_get_known_class it
//     is read only under ZEND_ACC_LINKED, but in
//     zend_jit_class_may_be_modified the truthiness
//     test reads it unconditionally and only the
//     recursion is gated on LINKED (short-circuit);
//     both preserved exactly. Likewise
//     ce->info.user.filename is read only after the
//     internal-class test short-circuits (info is a
//     union with the internal struct).
//   - zend_jit_class_may_be_modified falls through
//     to return 1 for a user class from another
//     file and for a ce->type that is neither
//     internal nor user; zend_jit_may_be_modified
//     likewise for a func->type that is neither.
//     Preserved.
//   - Filename comparisons are pointer equality on
//     zend_string*, as in C, not string compares.
//   - zend_jit_status's stats zval is uninitialised
//     in C except for the ZVAL_ARR fields; here it
//     is MaybeUninit with only value.ptr and
//     u1.type_info written, u2 left uninitialised
//     exactly as upstream (add_assoc_zval_ex copies
//     the whole zval either way).
//   - ZEND_ASSERT is debug_assert! throughout.

pub const ZEND_INTERNAL_CLASS: u8 = 1;
pub const ZEND_USER_CLASS: u8 = 2;
pub const ZEND_ACC_TRAIT: u32 = 1 << 1;
pub const ZEND_ACC_PRELOADED: u32 = 1 << 10;
pub const ZEND_ACC_TRAIT_CLONE: u32 = 1 << 20;
pub const ZEND_FETCH_CLASS_TRAIT: u32 = 6;
pub const ZEND_FETCH_CLASS_NO_AUTOLOAD: u32 = 0x80;
pub const ZEND_FETCH_CLASS_SILENT: u32 = 0x0100;
pub const BP_JIT_IS: u32 = 6;
pub const PROFITABILITY_CHECKS: c_int = 1;

// Field offsets (offsetof-probed, see header note;
// CE_CE_FLAGS_OFFSET=28 is part A's).
pub const CE_TYPE_OFFSET: usize = 0;
pub const CE_PARENT_OFFSET: usize = 16;
pub const CE_NUM_INTERFACES_OFFSET: usize = 424;
pub const CE_NUM_TRAITS_OFFSET: usize = 428;
pub const CE_INTERFACES_OFFSET: usize = 440;
pub const CE_TRAIT_NAMES_OFFSET: usize = 448;
pub const CE_INFO_USER_FILENAME_OFFSET: usize = 504;

/// `zend_class_name` view (zend.h:85-88): name@0,
/// lc_name@8, sizeof 16 (offsetof-probed).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_class_name {
    pub name: *mut zend_string,
    pub lc_name: *mut zend_string,
}

extern "C" {
    fn zend_lookup_class_ex(
        name: *mut zend_string,
        lcname: *mut zend_string,
        flags: u32,
    ) -> *mut zend_class_entry;
    fn zend_fetch_class_by_name(
        class_name: *mut zend_string,
        lcname: *mut zend_string,
        fetch_type: u32,
    ) -> *mut zend_class_entry;
    fn add_assoc_bool_ex(arg: *mut zval, key: *const c_char, key_len: usize, b: bool);
    fn add_assoc_long_ex(
        arg: *mut zval,
        key: *const c_char,
        key_len: usize,
        n: zend_long,
    );
    fn add_assoc_zval_ex(
        arg: *mut zval,
        key: *const c_char,
        key_len: usize,
        value: *mut zval,
    );
}

// zend_class_entry raw field reads at the measured
// offsets (part A's view names only ce_flags /
// function_table), func_type/func_fn_flags style.
unsafe fn ce_type(ce: *const zend_class_entry) -> u8 {
    *((ce as *const u8).add(CE_TYPE_OFFSET))
}
unsafe fn ce_parent(ce: *const zend_class_entry) -> *mut zend_class_entry {
    *((ce as *const u8).add(CE_PARENT_OFFSET) as *const *mut zend_class_entry)
}
unsafe fn ce_num_interfaces(ce: *const zend_class_entry) -> u32 {
    *((ce as *const u8).add(CE_NUM_INTERFACES_OFFSET) as *const u32)
}
unsafe fn ce_num_traits(ce: *const zend_class_entry) -> u32 {
    *((ce as *const u8).add(CE_NUM_TRAITS_OFFSET) as *const u32)
}
unsafe fn ce_interfaces(ce: *const zend_class_entry) -> *mut *mut zend_class_entry {
    *((ce as *const u8).add(CE_INTERFACES_OFFSET) as *const *mut *mut zend_class_entry)
}
unsafe fn ce_trait_names(ce: *const zend_class_entry) -> *mut zend_class_name {
    *((ce as *const u8).add(CE_TRAIT_NAMES_OFFSET) as *const *mut zend_class_name)
}
unsafe fn ce_info_user_filename(ce: *const zend_class_entry) -> *mut zend_string {
    *((ce as *const u8).add(CE_INFO_USER_FILENAME_OFFSET) as *const *mut zend_string)
}
// op_array->fn_flags raw read (common prefix at
// FUNC_FN_FLAGS_OFFSET, same shape as part A).
unsafe fn op_array_fn_flags(op_array: *const zend_op_array) -> u32 {
    *((op_array as *const u8).add(FUNC_FN_FLAGS_OFFSET) as *const u32)
}

pub unsafe fn zend_get_known_class(
    op_array: *const zend_op_array,
    opline: *const zend_op,
    op_type: u8,
    op: znode_op,
) -> *mut zend_class_entry {
    let mut ce: *mut zend_class_entry = ::core::ptr::null_mut();

    if op_type == IS_CONST {
        // zval *zv = RT_CONSTANT(opline, op)
        // (RT_CONSTANT is opline-relative.)
        let zv = (opline as *const u8)
            .add(op.constant as i32 as isize as usize) as *mut zval;
        let class_name: *mut zend_string;

        debug_assert!(z_type_p(zv) == IS_STRING);
        class_name = (*zv).value.ptr as *mut zend_string; // Z_STR_P(zv)
        ce = zend_lookup_class_ex(
            class_name,
            ::core::ptr::null_mut(),
            ZEND_FETCH_CLASS_NO_AUTOLOAD,
        );
        if !ce.is_null()
            && (ce_type(ce) == ZEND_INTERNAL_CLASS
                || ce_info_user_filename(ce) != (*op_array).filename)
        {
            ce = ::core::ptr::null_mut();
        }
    } else {
        debug_assert!(op_type == IS_UNUSED);
        if op_array_fn_flags(op_array) & ZEND_ACC_TRAIT_CLONE != 0
            || (!op_array_scope(op_array).is_null()
                && (*op_array_scope(op_array)).ce_flags & ZEND_ACC_TRAIT != 0)
        {
            /* self and parent depend on the class using the trait */
            return ::core::ptr::null_mut();
        }
        if op.num & ZEND_FETCH_CLASS_MASK == ZEND_FETCH_CLASS_SELF {
            ce = op_array_scope(op_array);
        } else {
            debug_assert!(op.num & ZEND_FETCH_CLASS_MASK == ZEND_FETCH_CLASS_PARENT);
            ce = op_array_scope(op_array);
            if !ce.is_null() {
                if (*ce).ce_flags & ZEND_ACC_LINKED != 0 && !ce_parent(ce).is_null() {
                    ce = ce_parent(ce);
                    if ce_type(ce) == ZEND_INTERNAL_CLASS
                        || ce_info_user_filename(ce) != (*op_array).filename
                    {
                        ce = ::core::ptr::null_mut();
                    }
                } else {
                    ce = ::core::ptr::null_mut();
                }
            }
        }
    }

    ce
}

pub unsafe fn zend_jit_class_may_be_modified(
    ce: *const zend_class_entry,
    called_from: *const zend_op_array,
) -> bool {
    let mut i: u32;

    if ce_type(ce) == ZEND_INTERNAL_CLASS {
        // Non-_WIN32 branch (the _WIN32 form returns 1
        // for ASLR, not compiled on this target).
        return false;
    } else if ce_type(ce) == ZEND_USER_CLASS {
        if (*ce).ce_flags & ZEND_ACC_PRELOADED != 0 {
            return false;
        }
        if ce_info_user_filename(ce) == (*called_from).filename {
            if !ce_parent(ce).is_null()
                && ((*ce).ce_flags & ZEND_ACC_LINKED == 0
                    || zend_jit_class_may_be_modified(ce_parent(ce), called_from))
            {
                return true;
            }
            if ce_num_interfaces(ce) != 0 {
                if (*ce).ce_flags & ZEND_ACC_LINKED == 0 {
                    return true;
                }
                i = 0;
                while i < ce_num_interfaces(ce) {
                    if zend_jit_class_may_be_modified(
                        *ce_interfaces(ce).add(i as usize),
                        called_from,
                    ) {
                        return true;
                    }
                    i += 1;
                }
            }
            if ce_num_traits(ce) != 0 {
                if (*ce).ce_flags & ZEND_ACC_LINKED == 0 {
                    return true;
                }
                i = 0;
                while i < ce_num_traits(ce) {
                    let trait_: *mut zend_class_entry = zend_fetch_class_by_name(
                        (*ce_trait_names(ce).add(i as usize)).name,
                        (*ce_trait_names(ce).add(i as usize)).lc_name,
                        ZEND_FETCH_CLASS_TRAIT
                            | ZEND_FETCH_CLASS_NO_AUTOLOAD
                            | ZEND_FETCH_CLASS_SILENT,
                    );
                    if trait_.is_null()
                        || zend_jit_class_may_be_modified(trait_, called_from)
                    {
                        return true;
                    }
                    i += 1;
                }
            }
            return false;
        }
    }
    true
}

pub unsafe fn zend_jit_may_be_modified(
    func: *const zend_function,
    called_from: *const zend_op_array,
) -> bool {
    if func_type(func) == ZEND_INTERNAL_FUNCTION {
        // Non-_WIN32 branch (the _WIN32 form returns 1
        // for ASLR, not compiled on this target).
        return false;
    } else if func_type(func) == ZEND_USER_FUNCTION {
        if func_fn_flags(func) & ZEND_ACC_PRELOADED != 0 {
            return false;
        }
        if (*func).op_array.filename == (*called_from).filename
            && (func_scope(func).is_null()
                || !zend_jit_class_may_be_modified(func_scope(func), called_from))
        {
            return false;
        }
    }
    true
}

pub unsafe fn zend_jit_status(ret: *mut zval) {
    let mut stats = ::core::mem::MaybeUninit::<zval>::uninit();
    // array_init(&stats): ZVAL_ARR(&stats,
    // zend_new_array(0)); only value.ptr and
    // u1.type_info are written, as upstream.
    (*stats.as_mut_ptr()).value.ptr = _zend_new_array_0();
    (*stats.as_mut_ptr()).u1.type_info = IS_ARRAY_EX;
    // add_assoc_bool/long/zval inline wrappers with
    // literal strlen key lengths.
    add_assoc_bool_ex(stats.as_mut_ptr(), c"enabled".as_ptr(), 7, jit_globals.enabled);
    add_assoc_bool_ex(stats.as_mut_ptr(), c"on".as_ptr(), 2, jit_globals.on);
    add_assoc_long_ex(
        stats.as_mut_ptr(),
        c"kind".as_ptr(),
        4,
        jit_globals.trigger as zend_long,
    );
    add_assoc_long_ex(
        stats.as_mut_ptr(),
        c"opt_level".as_ptr(),
        9,
        jit_globals.opt_level as zend_long,
    );
    add_assoc_long_ex(
        stats.as_mut_ptr(),
        c"opt_flags".as_ptr(),
        9,
        jit_globals.opt_flags as zend_long,
    );
    if !dasm_buf.is_null() {
        add_assoc_long_ex(
            stats.as_mut_ptr(),
            c"buffer_size".as_ptr(),
            11,
            (dasm_end as *const u8).offset_from(dasm_buf as *const u8) as zend_long,
        );
        add_assoc_long_ex(
            stats.as_mut_ptr(),
            c"buffer_free".as_ptr(),
            11,
            (dasm_end as *const u8).offset_from(*dasm_ptr as *const u8) as zend_long,
        );
    } else {
        add_assoc_long_ex(stats.as_mut_ptr(), c"buffer_size".as_ptr(), 11, 0);
        add_assoc_long_ex(stats.as_mut_ptr(), c"buffer_free".as_ptr(), 11, 0);
    }
    add_assoc_zval_ex(ret, c"jit".as_ptr(), 3, stats.as_mut_ptr());
}


// ---- Round 589 (JIT zend_jit_ir chunk 9):
// ---- zend_jit_ir.c:10089-11497 translated
// ---- (zend_jit_do_fcall, zend_jit_constructor,
// ---- zend_jit_verify_arg_type, zend_jit_recv,
// ---- zend_jit_recv_init,
// ---- zend_jit_verify_return_type,
// ---- zend_jit_leave_frame, zend_jit_free_cvs,
// ---- zend_jit_free_cv, zend_jit_free_op,
// ---- zend_jit_leave_func, zend_jit_common_return,
// ---- zend_jit_return). JIT still degraded-disabled,
// ---- no fake enable. Pulled forward since the
// ---- builders call them at compile time:
// ---- skip_valid_arguments (zend_jit.c:446-468),
// ---- zend_jit_needs_arg_dtor
// ---- (zend_jit_trace.c:490-531) and the
// ---- _ssa_op1_info/_const_op_type/get_ssa_var_info
// ---- inline helpers (zend_inference.h:154-188).
// ---- Deferred loud abort stubs (bodies land with
// ---- zend_jit_helpers.c / zend_jit_vm_helpers.c;
// ---- only their addresses are taken as IR
// ---- constants): zend_jit_deprecated_helper,
// ---- zend_jit_nodiscard_helper,
// ---- zend_jit_deprecated_nodiscard_helper,
// ---- zend_jit_copy_extra_args_helper,
// ---- zend_jit_copy_extra_args_helper_no_skip_recv,
// ---- zend_jit_vm_stack_free_args_helper,
// ---- zend_jit_free_call_frame,
// ---- zend_jit_verify_arg_slow,
// ---- zend_jit_verify_return_slow,
// ---- zend_jit_leave_func_helper. Real externs:
// ---- zend_fcall_interrupt,
// ---- zend_free_extra_named_params,
// ---- zend_execute_internal, zend_get_func_info,
// ---- zend_missing_arg_error,
// ---- zval_update_constant_ex,
// ---- zend_free_compiled_variables,
// ---- zend_array_type_info.

pub const ZEND_EXT_FCALL_BEGIN: u8 = 102;
pub const ZEND_TICKS: u8 = 105;
pub const ZEND_CHECK_UNDEF_ARGS: u8 = 199;
pub const ZEND_RECV: u8 = 63;
pub const ZEND_JIT_TRACE_DO_ICALL: u8 = 5;
pub const ZEND_JIT_LEVEL_INLINE: u8 = 2;
pub const ZEND_EVAL_CODE: u8 = 4;
pub const IS_CONSTANT_AST: u8 = 11;
pub const ZEND_FCALL_MAY_HAVE_EXTRA_NAMED_PARAMS: u32 = 1;
pub const ZEND_SEND_BY_VAL: u32 = 0;
pub const ZEND_ACC_HAS_TYPE_HINTS: u32 = 1 << 8;
pub const ZEND_ACC_DEPRECATED: u32 = 1 << 11;
pub const ZEND_ACC_NODISCARD: u32 = 1 << 29;
pub const ZEND_CALL_ALLOCATED: u32 = 1 << 18;
pub const ZEND_CALL_FREE_EXTRA_ARGS: u32 = 1 << 19;
pub const ZEND_CALL_HAS_SYMBOL_TABLE: u32 = 1 << 20;
pub const ZEND_CALL_FAKE_CLOSURE: u32 = 1 << 23;
pub const ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: u32 = 1 << 27;
pub const _ZEND_TYPE_MASK: u32 = (1 << 25) - 1;
pub const _ZEND_TYPE_MAY_BE_MASK: u32 = (1 << 18) - 1;
pub const TRACE_FRAME_SHIFT_NUM_ARGS: u32 = 16;
pub const TRACE_FRAME_MASK_NESTED: u32 = 0x0000_0001;
pub const TRACE_FRAME_MASK_RETURN_VALUE_USED: u32 = 0x0000_0008;
pub const TRACE_FRAME_MASK_RETURN_VALUE_UNUSED: u32 = 0x0000_0010;
pub const TRACE_FRAME_MASK_UNKNOWN_RETURN: u32 = 0x0000_0040;
pub const TRACE_FRAME_MASK_NO_NEED_RELEASE_THIS: u32 = 0x0000_0080;
pub const TRACE_FRAME_MASK_ALWAYS_RELEASE_THIS: u32 = 0x0000_0400;
pub const EX_RETURN_VALUE_OFFSET: usize = 16;
pub const EX_EXTRA_NAMED_PARAMS_OFFSET: usize = 72;
pub const OP_ARRAY_REQUIRED_NUM_ARGS_OFFSET: usize = 36;
pub const OP_ARRAY_CACHE_SIZE_OFFSET: usize = 88;
pub const FUNC_HANDLER_OFFSET: usize = 88;
pub const SIZEOF_ZEND_OBJECT: usize = 56;

/// `zend_arg_info` view (zend_compile.h:498-502):
/// sizeof 32, name@0, type.ptr@8, type.type_mask@16,
/// default_value@24 (offsetof-probed in chunk 8).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_arg_info {
    pub _opaque: [u64; 4],
}

extern "C" {
    fn zend_fcall_interrupt(execute_data: *mut c_void);
    fn zend_free_extra_named_params(ht: *mut c_void);
    fn zend_missing_arg_error(execute_data: *const c_void);
    fn zval_update_constant_ex(
        pp: *mut zval,
        scope: *mut zend_class_entry,
    ) -> c_int;
    fn zend_free_compiled_variables(execute_data: *mut c_void);
    fn zend_array_type_info(zv: *const zval) -> u32;
    fn zend_get_func_info(
        call_info: *const zend_call_info,
        ssa: *const zend_ssa,
        ce: *mut *mut zend_class_entry,
        ce_is_instanceof: *mut bool,
    ) -> u32;
    static mut zend_execute_internal:
        Option<unsafe extern "C" fn(*mut c_void, *mut zval)>;
}

jit_deferred_abort!(zend_jit_deprecated_helper);
jit_deferred_abort!(zend_jit_nodiscard_helper);
jit_deferred_abort!(zend_jit_deprecated_nodiscard_helper);
jit_deferred_abort!(zend_jit_copy_extra_args_helper);
jit_deferred_abort!(zend_jit_copy_extra_args_helper_no_skip_recv);
jit_deferred_abort!(zend_jit_vm_stack_free_args_helper);
jit_deferred_abort!(zend_jit_free_call_frame);
jit_deferred_abort!(zend_jit_verify_arg_slow);
jit_deferred_abort!(zend_jit_verify_return_slow);
jit_deferred_abort!(zend_jit_leave_func_helper);

/// _const_op_type (zend_inference.h:154-167).
pub unsafe fn const_op_type(zv: *const zval) -> u32 {
    let type_ = (*zv).u1.type_info as u8;
    if type_ == IS_CONSTANT_AST {
        MAY_BE_RC1 | MAY_BE_RCN | MAY_BE_ANY | MAY_BE_ARRAY_KEY_ANY
            | MAY_BE_ARRAY_OF_ANY
    } else if type_ == IS_ARRAY {
        zend_array_type_info(zv)
    } else {
        let mut tmp: u32 = 1 << type_;
        // Z_REFCOUNTED_P: type_info & IS_TYPE_REFCOUNTED
        if (*zv).u1.type_info & (1 << 8) != 0 {
            tmp |= MAY_BE_RC1 | MAY_BE_RCN;
        } else if type_ == IS_STRING {
            tmp |= MAY_BE_RCN;
        }
        tmp
    }
}

// get_ssa_var_info already landed in chunk 6.

/// _ssa_op1_info (zend_inference.h:178-188,
/// DEFINE_SSA_OP_INFO(op1)); CRT_CONSTANT is the
/// opline-relative constant address.
pub unsafe fn ssa_op1_info(
    _op_array: *const zend_op_array,
    ssa: *const zend_ssa,
    opline: *const zend_op,
    ssa_op: *const zend_ssa_op,
) -> u32 {
    if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        const_op_type(zv)
    } else {
        get_ssa_var_info(
            ssa,
            if !(*ssa).var_info.is_null() {
                (*ssa_op).op1_use
            } else {
                -1
            },
        )
    }
}

/// skip_valid_arguments (zend_jit.c:446-468).
pub unsafe fn skip_valid_arguments(
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    call_info: *const zend_call_info,
) -> u32 {
    let mut num_args: u32 = 0;
    let func = (*call_info).callee_func;

    /* It's okay to handle prototypes here, because they can only increase the accepted arguments.
     * Anything legal for the parent method is also legal for the parent method. */
    while (num_args as c_int) < (*call_info).num_args {
        // func->op_array.arg_info + num_args
        let arg_info = (*((func as *const u8).add(FUNC_ARG_INFO_OFFSET)
            as *const *const u8))
            .add(num_args as usize * SIZEOF_ZEND_ARG_INFO);
        let type_mask_full =
            *(arg_info.add(ARG_INFO_TYPE_MASK_OFFSET) as *const u32);
        let type_ptr = *(arg_info.add(8) as *const *const c_void);

        if type_mask_full & _ZEND_TYPE_MASK != 0 {
            // ZEND_TYPE_IS_SET
            if type_ptr.is_null() {
                // ZEND_TYPE_IS_ONLY_MASK
                let opline =
                    (*(*call_info).arg_info.as_ptr().add(num_args as usize))
                        .opline;
                let ssa_op = if !(*ssa).ops.is_null() {
                    (*ssa).ops.add(
                        opline.offset_from((*op_array).opcodes) as usize,
                    )
                } else {
                    ::core::ptr::null_mut()
                };
                let type_mask = type_mask_full & _ZEND_TYPE_MAY_BE_MASK;
                if (ssa_op1_info(op_array, ssa, opline, ssa_op)
                    & (MAY_BE_ANY | MAY_BE_UNDEF))
                    & !type_mask
                    != 0
                {
                    break;
                }
            } else {
                break;
            }
        }
        num_args += 1;
    }
    num_args
}

/// zend_jit_needs_arg_dtor (zend_jit_trace.c:490-531).
pub unsafe fn zend_jit_needs_arg_dtor(
    func: *const zend_function,
    arg_num: u32,
    call_info: *mut zend_call_info,
) -> bool {
    if !func.is_null()
        && func_type(func) == ZEND_INTERNAL_FUNCTION
        && func_fn_flags(func) & ZEND_ACC_HAS_TYPE_HINTS != 0
        && (arg_num as c_int)
            < *((func as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET)
                as *const c_int)
    {
        // &func->internal_function.arg_info[arg_num]
        let arg_info = (*((func as *const u8).add(FUNC_ARG_INFO_OFFSET)
            as *const *const u8))
            .add(arg_num as usize * SIZEOF_ZEND_ARG_INFO);
        let type_mask_full =
            *(arg_info.add(ARG_INFO_TYPE_MASK_OFFSET) as *const u32);

        // ZEND_ARG_SEND_MODE(arg_info) == ZEND_SEND_BY_VAL
        if (type_mask_full >> 25) & 3 == ZEND_SEND_BY_VAL
            && type_mask_full & _ZEND_TYPE_MASK != 0
            && type_mask_full & MAY_BE_ANY != MAY_BE_ANY
        {
            if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
                && !jit_globals.current_frame.is_null()
                && !(*jit_globals.current_frame).call.is_null()
                && !(*(*jit_globals.current_frame).call).func.is_null()
            {
                let type_ = stack_type(
                    (*(*jit_globals.current_frame).call).stack.as_ptr(),
                    arg_num,
                );

                if type_ != IS_UNKNOWN
                    && type_ < IS_STRING
                    && type_mask_full & (1u32 << type_) != 0
                {
                    return false;
                }
            }
            if !call_info.is_null()
                && (arg_num as c_int) < (*call_info).num_args
                && !(*(*call_info).arg_info.as_ptr().add(arg_num as usize))
                    .opline
                    .is_null()
            {
                let opline =
                    (*(*call_info).arg_info.as_ptr().add(arg_num as usize))
                        .opline;

                if (*opline).opcode == ZEND_SEND_VAL
                    && (*opline).op1_type == IS_CONST
                {
                    let zv = (opline as *const u8).add(
                        (*opline).op1.constant as i32 as isize as usize,
                    ) as *const zval;

                    // !Z_REFCOUNTED_P(zv)
                    if (*zv).u1.type_info & (1 << 8) == 0 {
                        let type_ = (*zv).u1.type_info as u8;
                        // TODO: few functions (e.g. pcntl_exec) modify arrays in-place ???
                        if type_ != IS_ARRAY
                            && type_mask_full & (1u32 << type_) != 0
                        {
                            return false;
                        }
                    }
                }
            }
        }
    }

    true
}
// ---- zend_jit_ir.c:10089-10795 (R589 chunk 9 part A:
// ---- zend_jit_do_fcall). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs; nothing here
// ---- enables JIT.
//
// Faithful hand translation, x86_64 / non-ZTS /
// non-_WIN32 / non-IR_TARGET_X86 as built: the
// ZEND_WIN32 ASLR branches in the trace func
// resolution, the _WIN64 IR_SHADOW_ARGS stack-slot
// forms and the IR_TARGET_X86 ir_CAST_FC_FUNC are
// not compiled on this target, exactly as in the C
// build (kept as comments at the sites).
// ZEND_ASSERT maps to debug_assert!, ZEND_UNREACHABLE
// to unreachable!() (existing chunk convention).
// next_block is unused upstream in this function;
// kept as _next_block.
//
// Builder-macro mapping (existing module convention):
// ir_LOAD_A/U8/U32 is _ir_load with IR_ADDR/IR_U8/
// IR_U32; ir_ADD_OFFSET is jit_add_offset; ir_ADD_A /
// ir_AND_A / ir_AND_U8 / ir_AND_U32 / ir_SUB_U32 /
// ir_MUL_U32 / ir_MUL_A are binop(IR_ADD/IR_AND/
// IR_SUB/IR_MUL, IR_ADDR/IR_U8/IR_U32); ir_EQ /
// ir_GT are cmpop; ir_ZEXT_A is ir_fold1(IR_ZEXT,
// IR_ADDR); ir_CONST_ADDR is jit_const_addr;
// ir_CONST_FC_FUNC is jit_const_func with
// IR_FASTCALL_FUNC, ir_CONST_FUNC with flags 0;
// ir_CONST_U8/U32/I32 are ir_const_u8/u32/i32;
// ir_CALL/CALL_1/CALL_2, ir_IF, ir_IF_TRUE/FALSE
// {,_cold}, ir_END, ir_END_list (assigns back),
// ir_MERGE_list, ir_MERGE_WITH (= merge_with),
// ir_MERGE_WITH_EMPTY_FALSE (= merge_with_empty_
// false), ir_PHI_2, ir_PHI_SET_OP, ir_MERGE_SET_OP,
// ir_LOOP_BEGIN/END, ir_GUARD{,_NOT}, ir_STORE,
// ir_ALLOCA, ir_AFREE, ir_HARD_COPY_A (= ir_emit2
// IR_COPY/IR_ADDR with IR_COPY_HARD, as in
// zend_jit_init_method_call) are the existing _ir_*/
// merge_* equivalents; jit_CALL(rx, field) is
// jit_call(jit, rx, EX_<FIELD>_OFFSET), jit_EX(field)
// is jit_ex(jit, EX_<FIELD>_OFFSET), jit_EG(field)
// is jit_eg(jit, EG_<FIELD>_OFFSET), jit_FP/IP are
// jit_fp/jit_ip, jit_STORE_FP/IP are jit_store_fp/
// jit_store_ip, jit_LOAD_IP_ADDR is jit_load_ip_
// addr, jit_SET_EX_OPLINE is jit_set_ex_opline,
// jit_ZVAL_ADDR is jit_zval_addr, jit_OBJ_RELEASE
// is jit_obj_release, jit_ZVAL_PTR_DTOR is
// jit_zval_ptr_dtor, jit_STUB_ADDR is jit_stub_addr,
// jit_EG_exception is jit_eg_exception.
// RETURN_VALUE_USED(opline) (zend_cfg.h:113) is
// (*opline).result_type != IS_UNUSED, as in chunk 5.
// ZEND_OBSERVER_ENABLED (zend_observer.h:47) is
// (zend_observer_fcall_op_array_extension != -1),
// read inline, as in chunk 7. ZEND_FUNC_INFO is the
// existing zend_func_info_of. TRACE_FRAME_NUM_ARGS
// (zend_jit_internal.h:608-609) is
// ((*frame)._info as i32) >> 16 and TRACE_FRAME_IS_
// NESTED (zend_jit_internal.h:610-611) is
// (*frame)._info & TRACE_FRAME_MASK_NESTED != 0.
// ZEND_MAP_PTR_IS_OFFSET(ptr) is (ptr & 1) != 0 and
// ZEND_MAP_PTR(ptr) is the run_time_cache__ptr value
// itself (func_run_time_cache_ptr, chunk 5).
// EX_NUM_TO_VAR is ex_num_to_var (takes c_int).
// func->type / func->common.fn_flags /
// op_array->fn_flags are the existing func_type /
// func_fn_flags / op_array_fn_flags raw reads;
// func->op_array.last_var / opcodes are the view
// fields; func->op_array.num_args is a raw read at
// the existing OP_ARRAY_NUM_ARGS_OFFSET, as in
// zend_vm_calc_used_stack. trace->op/stop/func are
// the existing trace_op/trace_stop/trace_func;
// trace[1] is (trace as *const u8).add(TRACE_REC_
// SIZE) with trace[1].opline a raw read at
// TRACE_REC_OPLINE_OFFSET (the trace_rec view is
// opaque, 16-byte stride, as in
// zend_jit_needs_call_chain). &func->op_array is
// &raw const (*func).op_array, as in
// zend_jit_init_fcall.
//
// Evaluation order: nested builder-macro arguments
// follow the module's gcc right-to-left convention
// (right operand's const/load chain emitted before
// the left operand is combined; ir_STORE's value
// expression before its address expression;
// ir_CALL_1/2's last argument, then ir_CONST_FC_
// FUNC; ir_GUARD{,_NOT}'s address before its
// condition chain). The probe's byte comparison is
// the arbiter per site; sites where this is a guess
// beyond the send_val precedent are flagged in the
// report, not silently settled here.
//
// Needed external items (NOT defined in this part;
// integrator to add, values read from the C headers
// in php-src, offsets derived from the struct
// layouts there and to be offsetof-probe-checked
// like the other chunks'):
//   constants (u8 opcodes, Zend/zend_vm_opcodes.h):
//     ZEND_EXT_FCALL_BEGIN = 102,
//     ZEND_TICKS = 105,
//     ZEND_CHECK_UNDEF_ARGS = 199;
//     ZEND_JIT_TRACE_DO_ICALL = 5 (u8,
//     zend_jit_trace_op enum, zend_jit_internal.h:
//     364-375; VM=0/INIT_CALL=4/ENTER=6/END=8
//     already in the module);
//   constants (u32, Zend/zend_compile.h):
//     ZEND_FCALL_MAY_HAVE_EXTRA_NAMED_PARAMS = 1
//     (:1114), ZEND_ACC_HAS_TYPE_HINTS = 1 << 8
//     (:245), ZEND_ACC_DEPRECATED = 1 << 11 (:259),
//     ZEND_ACC_NODISCARD = 1 << 29 (:406),
//     ZEND_CALL_ALLOCATED = 1 << 18 (:644),
//     ZEND_CALL_HAS_EXTRA_NAMED_PARAMS = 1 << 27
//     (:653); TRACE_FRAME_MASK_NESTED =
//     0x00000001 (u32, zend_jit_internal.h:582);
//   field offsets (usize):
//     EX_RETURN_VALUE_OFFSET = 16 and
//     EX_EXTRA_NAMED_PARAMS_OFFSET = 72
//     (zend_execute_data return_value /
//     extra_named_params, zend_compile.h:625-635;
//     opline@0/call@8/func@24/This@32/
//     prev_execute_data@48/run_time_cache@64 are
//     the module's existing EX_*_OFFSETs),
//     OP_ARRAY_REQUIRED_NUM_ARGS_OFFSET = 36
//     (zend_op_array required_num_args,
//     zend_compile.h:524; num_args@32 is the
//     existing OP_ARRAY_NUM_ARGS_OFFSET),
//     OP_ARRAY_CACHE_SIZE_OFFSET = 88
//     (zend_op_array cache_size, c_int,
//     zend_compile.h:533; last_var@92 is the view
//     field), FUNC_HANDLER_OFFSET = 88
//     (zend_internal_function handler,
//     zend_compile.h:592; same numeric offset as
//     cache_size, different struct);
//   import additions from ext_opcache_jit_ir
//     (referenced fully qualified below; integrator
//     may instead add them to the module use list):
//     _ir_loop_begin, _ir_phi_set_op;
//   deferred loud abort stubs via
//     jit_deferred_abort! (bodies land with
//     zend_jit_vm_helpers.c / zend_jit_helpers.c;
//     only their addresses are taken as IR
//     constants here, never called at JIT-compile
//     time): zend_jit_deprecated_helper
//     (vm_helpers:235), zend_jit_nodiscard_helper
//     (vm_helpers:263), zend_jit_deprecated_
//     nodiscard_helper (vm_helpers:291),
//     zend_jit_copy_extra_args_helper
//     (vm_helpers:225), zend_jit_copy_extra_args_
//     helper_no_skip_recv (vm_helpers:230),
//     zend_jit_vm_stack_free_args_helper
//     (helpers:2423), zend_jit_free_call_frame
//     (helpers:1952);
//   extern "C" real Zend symbols (address taken as
//     IR constant, or read/called at JIT-compile
//     time exactly as in C):
//     zend_fcall_interrupt (zend_execute.h:627,
//     address only), zend_free_extra_named_params
//     (zend_execute.h:449, address only),
//     zend_execute_internal (zend_execute.h:35,
//     static mut Option<unsafe extern "C" fn
//     (*mut c_void, *mut zval)>, zend_interrupt_
//     function shape; tested and address taken),
//     zend_get_func_info (Optimizer/zend_func_
//     info.h:61-63, called at JIT-compile time:
//     fn(*const zend_call_info, *const zend_ssa,
//     *mut *mut zend_class_entry, *mut bool)
//     -> u32);
//   later-chunk definitions called at JIT-compile
//     time (signature stubs until their chunk
//     lands, zend_jit_trace_get_exit_point
//     pattern): skip_valid_arguments (static,
//     zend_jit.c:446: fn(*const zend_op_array,
//     *mut zend_ssa, *mut zend_call_info) -> u32),
//     zend_jit_needs_arg_dtor (static, declared
//     zend_jit.c:115, defined zend_jit_trace.c:
//     490: fn(*const zend_function, u32,
//     *mut zend_call_info) -> bool).
//
// Preserved upstream quirks: the do/while(0)
// recursive-call-through-jmp block (labeled block
// below, break = the C break); num_args declared
// twice (uint32_t in the user path, ir_ref in the
// unknown-args branch -- renamed num_args_ref here
// so the outer one stays visible for
// bb_start_ref[num_args]); rx shadowed inside the
// user-path observer block (rx2 here); ce /
// ce_is_instanceof / observer_handler uninitialised
// in C and written through pointers (started at
// null/false/IR_UNUSED here); exit_point declared
// int32_t at the timeout site upstream although
// zend_jit_trace_get_exit_point returns uint32_t
// (kept u32, as in chunks 5-8); the allocated_path
// merge is emitted even when the allocated check
// was skipped entirely (allocated_path stays
// IR_UNUSED and the merge is skipped, exactly as
// C); i is shared between the user-path undef-fill
// loop and the internal-path arg-dtor loop.

pub unsafe fn zend_jit_do_fcall(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    call_level: c_int,
    _next_block: u32, // unused upstream
    trace: *mut zend_jit_trace_rec,
) -> c_int {
    let info = zend_func_info_of(op_array); // ZEND_FUNC_INFO(op_array)
    let mut call_info: *mut zend_call_info = ::core::ptr::null_mut();
    let mut func: *mut zend_function = ::core::ptr::null_mut();
    let mut i: u32;
    let mut call_num_args: u32 = 0;
    let mut unknown_num_args = false;
    let mut exit_addr: *const c_void = ::core::ptr::null();
    let mut prev_opline: *const zend_op;
    let rx: ir_ref;
    let mut func_ref: ir_ref = IR_UNUSED;
    let mut if_user: ir_ref = IR_UNUSED;
    let mut user_path: ir_ref = IR_UNUSED;

    prev_opline = opline.sub(1);
    while (*prev_opline).opcode == ZEND_EXT_FCALL_BEGIN
        || (*prev_opline).opcode == ZEND_TICKS
    {
        prev_opline = prev_opline.sub(1);
    }
    if (*prev_opline).opcode == ZEND_SEND_UNPACK
        || (*prev_opline).opcode == ZEND_SEND_ARRAY
        || (*prev_opline).opcode == ZEND_CHECK_UNDEF_ARGS
    {
        unknown_num_args = true;
    }

    if !info.is_null() {
        call_info = (*info).callee_info;
        while !call_info.is_null()
            && (*call_info).caller_call_opline != opline as *mut zend_op
        {
            call_info = (*call_info).next_callee;
        }
        if !call_info.is_null()
            && !(*call_info).callee_func.is_null()
            && !(*call_info).is_prototype
        {
            func = (*call_info).callee_func;
        }
        if op_array_fn_flags(op_array) & ZEND_ACC_TRAIT_CLONE != 0
            && (jit_globals.current_frame.is_null()
                || (*jit_globals.current_frame).call.is_null()
                || (*(*jit_globals.current_frame).call).func.is_null())
        {
            call_info = ::core::ptr::null_mut();
            func = ::core::ptr::null_mut(); /* megamorphic call from trait */
        }
    }
    if func.is_null() {
        /* resolve function at run time */
    } else if func_type(func) == ZEND_USER_FUNCTION {
        debug_assert!((*opline).opcode != ZEND_DO_ICALL);
        call_num_args = (*call_info).num_args as u32;
    } else if func_type(func) == ZEND_INTERNAL_FUNCTION {
        debug_assert!((*opline).opcode != ZEND_DO_UCALL);
        call_num_args = (*call_info).num_args as u32;
    } else {
        unreachable!() // ZEND_UNREACHABLE()
    }

    if !trace.is_null() && func.is_null() {
        if trace_op(trace) == ZEND_JIT_TRACE_DO_ICALL {
            debug_assert!(
                trace_func(trace).is_null()
                    || func_type(trace_func(trace)) == ZEND_INTERNAL_FUNCTION
            );
            // #ifndef ZEND_WIN32 (the ZEND_WIN32 form
            // is compiled out on this target).
            // TODO: ASLR may cause different addresses in different workers ???
            func = trace_func(trace) as *mut zend_function;
            if !jit_globals.current_frame.is_null()
                && !(*jit_globals.current_frame).call.is_null()
                // TRACE_FRAME_NUM_ARGS(JIT_G(current_frame)->call) >= 0
                && ((*(*jit_globals.current_frame).call)._info as i32) >> 16 >= 0
            {
                // TRACE_FRAME_NUM_ARGS(JIT_G(current_frame)->call)
                call_num_args =
                    (((*(*jit_globals.current_frame).call)._info as i32) >> 16) as u32;
            } else {
                unknown_num_args = true;
            }
        } else if trace_op(trace) == ZEND_JIT_TRACE_ENTER {
            debug_assert!(func_type(trace_func(trace)) == ZEND_USER_FUNCTION);
            if zend_accel_in_shm(
                (*trace_func(trace)).op_array.opcodes as *mut c_void,
            ) {
                func = trace_func(trace) as *mut zend_function;
                if !jit_globals.current_frame.is_null()
                    && !(*jit_globals.current_frame).call.is_null()
                    // TRACE_FRAME_NUM_ARGS(JIT_G(current_frame)->call) >= 0
                    && ((*(*jit_globals.current_frame).call)._info as i32) >> 16 >= 0
                {
                    // TRACE_FRAME_NUM_ARGS(JIT_G(current_frame)->call)
                    call_num_args = (((*(*jit_globals.current_frame).call)._info
                        as i32)
                        >> 16) as u32;
                } else {
                    unknown_num_args = true;
                }
            }
        }
    }

    let may_have_extra_named_params = (*opline).extended_value
        == ZEND_FCALL_MAY_HAVE_EXTRA_NAMED_PARAMS
        && (func.is_null() || func_fn_flags(func) & ZEND_ACC_VARIADIC != 0);

    if !(*jit).reuse_ip {
        zend_jit_start_reuse_ip(jit);
        // JIT: call = EX(call);
        // jit_STORE_IP(jit, ir_LOAD_A(jit_EX(call)))
        let a = jit_ex(jit, EX_CALL_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        jit_store_ip(jit, val);
    }
    rx = jit_ip(jit);
    zend_jit_stop_reuse_ip(jit);

    jit_set_ex_opline(jit, opline);

    if (*opline).opcode == ZEND_DO_FCALL
        || (*opline).opcode == ZEND_DO_FCALL_BY_NAME
    {
        if func.is_null() {
            if !trace.is_null() {
                let exit_point =
                    zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);

                exit_addr = zend_jit_trace_get_exit_addr(exit_point);
                if exit_addr.is_null() {
                    return 0;
                }

                // func_ref = ir_LOAD_A(jit_CALL(rx, func))
                let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                func_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                // ir_GUARD_NOT(ir_AND_U32(ir_LOAD_U32(
                //   ir_ADD_OFFSET(func_ref,
                //     offsetof(zend_op_array, fn_flags))),
                //   ir_CONST_U32(ZEND_ACC_DEPRECATED |
                //     ZEND_ACC_NODISCARD)),
                //   ir_CONST_ADDR(exit_addr))
                // right-to-left.
                let exit_ref = jit_const_addr(jit, exit_addr as usize);
                let c = ir_const_u32(
                    jctx(jit),
                    ZEND_ACC_DEPRECATED | ZEND_ACC_NODISCARD,
                );
                let a = jit_add_offset(jit, func_ref, FUNC_FN_FLAGS_OFFSET);
                let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
                let cond = binop(jit, IR_AND, IR_U32, flags, c);
                _ir_guard_not(jctx(jit), cond, exit_ref);
            }
        }
    }

    if (*jit).delayed_call_level == 0 {
        // JIT: EX(call) = call->prev_execute_data;
        // ir_STORE(jit_EX(call), (call_level == 1) ?
        //   IR_NULL : ir_LOAD_A(jit_CALL(rx,
        //     prev_execute_data))) right-to-left:
        // value expression before address expression.
        let val = if call_level == 1 {
            IR_NULL
        } else {
            let a = jit_call(jit, rx, EX_PREV_EXECUTE_DATA_OFFSET);
            _ir_load(jctx(jit), IR_ADDR as ir_type, a)
        };
        let a = jit_ex(jit, EX_CALL_OFFSET);
        _ir_store(jctx(jit), a, val);
    }
    delayed_call_chain = false;
    (*jit).delayed_call_level = 0;

    // JIT: call->prev_execute_data = execute_data;
    // ir_STORE(jit_CALL(rx, prev_execute_data),
    //   jit_FP(jit)) right-to-left.
    let fp = jit_fp(jit);
    let a = jit_call(jit, rx, EX_PREV_EXECUTE_DATA_OFFSET);
    _ir_store(jctx(jit), a, fp);

    if func.is_null() {
        if func_ref == 0 {
            // func_ref = ir_LOAD_A(jit_CALL(rx, func))
            let a = jit_call(jit, rx, EX_FUNC_OFFSET);
            func_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        }
    }

    if (*opline).opcode == ZEND_DO_FCALL
        || (*opline).opcode == ZEND_DO_FCALL_BY_NAME
    {
        if func.is_null() {
            if trace.is_null() {
                let if_deprecated_nodiscard: ir_ref;
                let ret: ir_ref;

                // RETURN_VALUE_USED(opline)
                let no_discard: u32 = if (*opline).result_type != IS_UNUSED {
                    0
                } else {
                    ZEND_ACC_NODISCARD
                };

                // ir_IF(ir_AND_U32(ir_LOAD_U32(
                //   ir_ADD_OFFSET(func_ref,
                //     offsetof(zend_op_array, fn_flags))),
                //   ir_CONST_U32(ZEND_ACC_DEPRECATED |
                //     no_discard))) right-to-left.
                let c = ir_const_u32(jctx(jit), ZEND_ACC_DEPRECATED | no_discard);
                let a = jit_add_offset(jit, func_ref, FUNC_FN_FLAGS_OFFSET);
                let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
                let cond = binop(jit, IR_AND, IR_U32, flags, c);
                if_deprecated_nodiscard = _ir_if(jctx(jit), cond);
                _ir_if_true_cold(jctx(jit), if_deprecated_nodiscard);

                // ir_CONST_FC_FUNC(no_discard ?
                //   zend_jit_deprecated_nodiscard_helper :
                //   zend_jit_deprecated_helper)
                let helper = jit_const_func(
                    jit,
                    if no_discard != 0 {
                        zend_jit_deprecated_nodiscard_helper as usize
                    } else {
                        zend_jit_deprecated_helper as usize
                    },
                    IR_FASTCALL_FUNC,
                );
                if GCC_GLOBAL_REGS != 0 {
                    ret = _ir_call(jctx(jit), IR_BOOL as ir_type, helper);
                } else {
                    ret = _ir_call_1(jctx(jit), IR_BOOL as ir_type, helper, rx);
                }
                // ir_GUARD(ret, jit_STUB_ADDR(jit,
                //   jit_stub_exception_handler))
                // right-to-left.
                let stub =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
                _ir_guard(jctx(jit), ret, stub);
                merge_with_empty_false(jit, if_deprecated_nodiscard);
            }
        } else {
            if func_fn_flags(func) & ZEND_ACC_DEPRECATED != 0 {
                let ret: ir_ref;

                if GCC_GLOBAL_REGS != 0 {
                    // ir_CALL(IR_BOOL, ir_CONST_FC_FUNC(
                    //   zend_jit_deprecated_helper))
                    let f = jit_const_func(
                        jit,
                        zend_jit_deprecated_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ret = _ir_call(jctx(jit), IR_BOOL as ir_type, f);
                } else {
                    // ir_CALL_1(IR_BOOL, ir_CONST_FC_FUNC(
                    //   zend_jit_deprecated_helper), rx)
                    let f = jit_const_func(
                        jit,
                        zend_jit_deprecated_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ret = _ir_call_1(jctx(jit), IR_BOOL as ir_type, f, rx);
                }
                // ir_GUARD(ret, jit_STUB_ADDR(jit,
                //   jit_stub_exception_handler))
                // right-to-left.
                let stub =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
                _ir_guard(jctx(jit), ret, stub);
            }

            // RETURN_VALUE_USED(opline)
            if func_fn_flags(func) & ZEND_ACC_NODISCARD != 0
                && (*opline).result_type == IS_UNUSED
            {
                let ret: ir_ref;

                if GCC_GLOBAL_REGS != 0 {
                    // ir_CALL(IR_BOOL, ir_CONST_FC_FUNC(
                    //   zend_jit_nodiscard_helper))
                    let f = jit_const_func(
                        jit,
                        zend_jit_nodiscard_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ret = _ir_call(jctx(jit), IR_BOOL as ir_type, f);
                } else {
                    // ir_CALL_1(IR_BOOL, ir_CONST_FC_FUNC(
                    //   zend_jit_nodiscard_helper), rx)
                    let f = jit_const_func(
                        jit,
                        zend_jit_nodiscard_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ret = _ir_call_1(jctx(jit), IR_BOOL as ir_type, f, rx);
                }
                // ir_GUARD(ret, jit_STUB_ADDR(jit,
                //   jit_stub_exception_handler))
                // right-to-left.
                let stub =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
                _ir_guard(jctx(jit), ret, stub);
            }
        }
    }

    if func.is_null()
        && (*opline).opcode != ZEND_DO_UCALL
        && (*opline).opcode != ZEND_DO_ICALL
    {
        // ir_LOAD_U8(ir_ADD_OFFSET(func_ref,
        //   offsetof(zend_function, type)))
        let a = jit_add_offset(jit, func_ref, FUNC_TYPE_OFFSET);
        let type_ref = _ir_load(jctx(jit), IR_U8 as ir_type, a);
        // ir_IF(ir_EQ(type_ref,
        //   ir_CONST_U8(ZEND_USER_FUNCTION)))
        // right-to-left.
        let c = ir_const_u8(jctx(jit), ZEND_USER_FUNCTION);
        let eq = cmpop(jit, IR_EQ, type_ref, c);
        if_user = _ir_if(jctx(jit), eq);
        _ir_if_true(jctx(jit), if_user);
    }

    if (func.is_null() || func_type(func) == ZEND_USER_FUNCTION)
        && (*opline).opcode != ZEND_DO_ICALL
    {
        let mut recursive_call_through_jmp = false;
        let mut num_args: u32 = 0;

        // JIT: EX(call) = NULL;
        // ir_STORE(jit_CALL(rx, call), IR_NULL)
        let a = jit_call(jit, rx, EX_CALL_OFFSET);
        _ir_store(jctx(jit), a, IR_NULL);

        // JIT: EX(return_value) = RETURN_VALUE_USED(opline) ? EX_VAR(opline->result.var) : 0;
        // ir_STORE(jit_CALL(rx, return_value),
        //   RETURN_VALUE_USED(opline) ?
        //     jit_ZVAL_ADDR(jit, ZEND_ADDR_MEM_ZVAL(
        //       ZREG_FP, opline->result.var)) :
        //     IR_NULL) right-to-left: value
        // expression before address expression.
        let val = if (*opline).result_type != IS_UNUSED {
            jit_zval_addr(
                jit,
                zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize),
            )
        } else {
            IR_NULL
        };
        let a = jit_call(jit, rx, EX_RETURN_VALUE_OFFSET);
        _ir_store(jctx(jit), a, val);

        // JIT: EX_LOAD_RUN_TIME_CACHE(op_array);
        // func->op_array.cache_size (raw read)
        if func.is_null()
            || *((func as *const u8).add(OP_ARRAY_CACHE_SIZE_OFFSET) as *const c_int)
                != 0
        {
            let mut run_time_cache: ir_ref;

            if !func.is_null() && op_array == &raw const (*func).op_array {
                /* recursive call */
                // ir_LOAD_A(jit_EX(run_time_cache))
                let a = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
                run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            } else if !func.is_null()
                && func_fn_flags(func) & ZEND_ACC_CLOSURE == 0
                // ZEND_MAP_PTR_IS_OFFSET(func->op_array.run_time_cache)
                && func_run_time_cache_ptr(func) & 1 != 0
            {
                // ir_LOAD_A(ir_ADD_OFFSET(
                //   ir_LOAD_A(jit_CG(map_ptr_base)),
                //   (uintptr_t)ZEND_MAP_PTR(
                //     func->op_array.run_time_cache)))
                let cg = jit_cg(jit, CG_MAP_PTR_BASE_OFFSET);
                let base = _ir_load(jctx(jit), IR_ADDR as ir_type, cg);
                let a =
                    jit_add_offset(jit, base, func_run_time_cache_ptr(func));
                run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            } else if !func.is_null()
                && func_fn_flags(func) & ZEND_ACC_CLOSURE != 0
            {
                /* Closures always use direct pointers */
                // func_ref ? func_ref :
                //   ir_LOAD_A(jit_CALL(rx, func))
                let local_func_ref = if func_ref != 0 {
                    func_ref
                } else {
                    let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                    _ir_load(jctx(jit), IR_ADDR as ir_type, a)
                };

                // ir_LOAD_A(ir_ADD_OFFSET(local_func_ref,
                //   offsetof(zend_op_array,
                //     run_time_cache__ptr)))
                let a = jit_add_offset(
                    jit,
                    local_func_ref,
                    OP_ARRAY_RUN_TIME_CACHE_OFFSET,
                );
                run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            } else {
                let if_odd: ir_ref;
                let run_time_cache2: ir_ref;
                // func_ref ? func_ref :
                //   ir_LOAD_A(jit_CALL(rx, func))
                let local_func_ref = if func_ref != 0 {
                    func_ref
                } else {
                    let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                    _ir_load(jctx(jit), IR_ADDR as ir_type, a)
                };

                // ir_LOAD_A(ir_ADD_OFFSET(local_func_ref,
                //   offsetof(zend_op_array,
                //     run_time_cache__ptr)))
                let a = jit_add_offset(
                    jit,
                    local_func_ref,
                    OP_ARRAY_RUN_TIME_CACHE_OFFSET,
                );
                run_time_cache = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                // ir_IF(ir_AND_A(run_time_cache,
                //   ir_CONST_ADDR(1))) right-to-left.
                let c = jit_const_addr(jit, 1);
                let and = binop(jit, IR_AND, IR_ADDR, run_time_cache, c);
                if_odd = _ir_if(jctx(jit), and);
                _ir_if_true(jctx(jit), if_odd);

                // ir_LOAD_A(ir_ADD_A(run_time_cache,
                //   ir_LOAD_A(jit_CG(map_ptr_base))))
                // right-to-left: the map_ptr_base load
                // chain first.
                let cg = jit_cg(jit, CG_MAP_PTR_BASE_OFFSET);
                let base = _ir_load(jctx(jit), IR_ADDR as ir_type, cg);
                let sum = binop(jit, IR_ADD, IR_ADDR, run_time_cache, base);
                run_time_cache2 = _ir_load(jctx(jit), IR_ADDR as ir_type, sum);

                merge_with_empty_false(jit, if_odd);
                run_time_cache = _ir_phi_2(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    run_time_cache2,
                    run_time_cache,
                );
            }

            // ir_STORE(jit_CALL(rx, run_time_cache),
            //   run_time_cache)
            let a = jit_call(jit, rx, EX_RUN_TIME_CACHE_OFFSET);
            _ir_store(jctx(jit), a, run_time_cache);
        }

        // JIT: EG(current_execute_data) = execute_data = call;
        // ir_STORE(jit_EG(current_execute_data), rx)
        let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
        _ir_store(jctx(jit), eg, rx);
        jit_store_fp(jit, rx);

        // JIT: opline = op_array->opcodes;
        if !func.is_null() && !unknown_num_args {
            i = call_num_args;
            while i < (*func).op_array.last_var as u32 {
                let n = ex_num_to_var(i as c_int); // EX_NUM_TO_VAR(i)
                let var_addr =
                    zend_addr_mem_zval(ZREG_FP as i32, n as usize);

                // ir_CONST_U32(IS_UNDEF) argument
                // evaluates before the call.
                let c = ir_const_u32(jctx(jit), IS_UNDEF as u32);
                jit_set_z_type_info_ex(jit, var_addr, c);
                i += 1;
            }

            // func->op_array.num_args (raw read)
            if call_num_args
                <= *((func as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET)
                    as *const u32)
            {
                if trace.is_null()
                    || (trace_op(trace) == ZEND_JIT_TRACE_END
                        && trace_stop(trace)
                            >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER
                                as u8)
                {
                    if func_fn_flags(func) & ZEND_ACC_HAS_TYPE_HINTS != 0 {
                        if !trace.is_null() {
                            num_args = 0;
                        } else if !call_info.is_null() {
                            num_args =
                                skip_valid_arguments(op_array, ssa, call_info);
                        } else {
                            num_args = call_num_args;
                        }
                    } else {
                        num_args = call_num_args;
                    }
                    if zend_accel_in_shm(
                        (*func).op_array.opcodes as *mut c_void,
                    ) {
                        jit_load_ip_addr(
                            jit,
                            (*func).op_array.opcodes.add(num_args as usize),
                        );
                    } else {
                        if func_ref == 0 {
                            // ir_LOAD_A(jit_CALL(rx, func))
                            let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                            func_ref =
                                _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                        }
                        // ir_LOAD_A(ir_ADD_OFFSET(func_ref,
                        //   offsetof(zend_op_array, opcodes)))
                        let a = jit_add_offset(
                            jit,
                            func_ref,
                            OP_ARRAY_OPCODES_OFFSET,
                        );
                        let mut ip =
                            _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                        if num_args != 0 {
                            ip = jit_add_offset(
                                jit,
                                ip,
                                num_args as usize
                                    * ::core::mem::size_of::<zend_op>(),
                            );
                        }
                        jit_store_ip(jit, ip);
                    }

                    if trace.is_null()
                        && op_array == &raw const (*func).op_array
                        // func->op_array.required_num_args
                        // (raw read)
                        && call_num_args
                            >= *((func as *const u8)
                                .add(OP_ARRAY_REQUIRED_NUM_ARGS_OFFSET)
                                as *const u32)
                    {
                        /* recursive call */
                        recursive_call_through_jmp = true;
                    }
                }
            } else {
                let helper: ir_ref;
                if trace.is_null()
                    || (trace_op(trace) == ZEND_JIT_TRACE_END
                        && trace_stop(trace)
                            >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER
                                as u8)
                {
                    let ip: ir_ref;

                    if zend_accel_in_shm(
                        (*func).op_array.opcodes as *mut c_void,
                    ) {
                        ip = jit_const_addr(
                            jit,
                            (*func).op_array.opcodes as usize,
                        );
                    } else {
                        if func_ref == 0 {
                            // ir_LOAD_A(jit_CALL(rx, func))
                            let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                            func_ref =
                                _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                        }
                        // ir_LOAD_A(ir_ADD_OFFSET(func_ref,
                        //   offsetof(zend_op_array, opcodes)))
                        let a = jit_add_offset(
                            jit,
                            func_ref,
                            OP_ARRAY_OPCODES_OFFSET,
                        );
                        ip = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                    }
                    jit_store_ip(jit, ip);
                    helper = jit_const_func(
                        jit,
                        zend_jit_copy_extra_args_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                } else {
                    helper = jit_const_func(
                        jit,
                        zend_jit_copy_extra_args_helper_no_skip_recv as usize,
                        IR_FASTCALL_FUNC,
                    );
                }
                if GCC_GLOBAL_REGS != 0 {
                    _ir_call(jctx(jit), IR_VOID as ir_type, helper);
                } else if ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
                    // ir_CALL_2(IR_ADDR, helper,
                    //   jit_FP(jit), jit_IP(jit))
                    // right-to-left.
                    let ip = jit_ip(jit);
                    let fp = jit_fp(jit);
                    _ir_call_2(jctx(jit), IR_ADDR as ir_type, helper, fp, ip);
                } else {
                    // ir_CALL_2(IR_ADDR, helper,
                    //   jit_FP(jit), jit_IP(jit))
                    // right-to-left.
                    let ip = jit_ip(jit);
                    let fp = jit_fp(jit);
                    let ref_ =
                        _ir_call_2(jctx(jit), IR_ADDR as ir_type, helper, fp, ip);
                    jit_store_ip(jit, ref_);
                }
            }
        } else {
            let ip: ir_ref;
            let mut merge_inputs: ir_ref = IR_UNUSED;

            // JIT: opline = op_array->opcodes
            if !func.is_null()
                && zend_accel_in_shm((*func).op_array.opcodes as *mut c_void)
            {
                ip = jit_const_addr(jit, (*func).op_array.opcodes as usize);
            } else {
                if func_ref == 0 {
                    // ir_LOAD_A(jit_CALL(rx, func))
                    let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                    func_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                }
                // ir_LOAD_A(ir_ADD_OFFSET(func_ref,
                //   offsetof(zend_op_array, opcodes)))
                let a = jit_add_offset(jit, func_ref, OP_ARRAY_OPCODES_OFFSET);
                ip = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            }
            jit_store_ip(jit, ip);

            // JIT: num_args = EX_NUM_ARGS();
            // (C declares ir_ref num_args here,
            // shadowing the uint32_t above.)
            let mut num_args_ref: ir_ref;
            let first_extra_arg: ir_ref;

            // ir_LOAD_U32(jit_EX(This.u2.num_args))
            let a = jit_ex(jit, EX_THIS_NUM_ARGS_OFFSET);
            num_args_ref = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            if !func.is_null() {
                // func->op_array.num_args (raw read)
                first_extra_arg = ir_const_u32(
                    jctx(jit),
                    *((func as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET)
                        as *const u32),
                );
            } else {
                // JIT: first_extra_arg = op_array->num_args;
                debug_assert!(func_ref != 0);
                // ir_LOAD_U32(ir_ADD_OFFSET(func_ref,
                //   offsetof(zend_op_array, num_args)))
                let a = jit_add_offset(jit, func_ref, OP_ARRAY_NUM_ARGS_OFFSET);
                first_extra_arg = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            }

            // JIT: if (UNEXPECTED(num_args > first_extra_arg))
            let gt = cmpop(jit, IR_GT, num_args_ref, first_extra_arg);
            let if_extra_args = _ir_if(jctx(jit), gt);
            _ir_if_true_cold(jctx(jit), if_extra_args);
            if GCC_GLOBAL_REGS != 0 {
                // ir_CALL(IR_VOID, ir_CONST_FC_FUNC(
                //   zend_jit_copy_extra_args_helper))
                let f = jit_const_func(
                    jit,
                    zend_jit_copy_extra_args_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call(jctx(jit), IR_VOID as ir_type, f);
            } else {
                // ir_CALL_2(IR_ADDR, ir_CONST_FC_FUNC(
                //   zend_jit_copy_extra_args_helper),
                //   jit_FP(jit), jit_IP(jit))
                // right-to-left.
                let ip = jit_ip(jit);
                let fp = jit_fp(jit);
                let f = jit_const_func(
                    jit,
                    zend_jit_copy_extra_args_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                let ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, f, fp, ip);
                jit_store_ip(jit, ref_);
            }
            merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
            _ir_if_false(jctx(jit), if_extra_args);
            if func.is_null()
                || func_fn_flags(func) & ZEND_ACC_HAS_TYPE_HINTS == 0
            {
                if func.is_null() {
                    // JIT: if (EXPECTED((op_array->fn_flags & ZEND_ACC_HAS_TYPE_HINTS) == 0))
                    // ir_IF(ir_AND_U32(ir_LOAD_U32(
                    //   ir_ADD_OFFSET(func_ref,
                    //     offsetof(zend_op_array,
                    //       fn_flags))),
                    //   ir_CONST_U32(
                    //     ZEND_ACC_HAS_TYPE_HINTS)))
                    // right-to-left.
                    let c = ir_const_u32(jctx(jit), ZEND_ACC_HAS_TYPE_HINTS);
                    let a = jit_add_offset(jit, func_ref, FUNC_FN_FLAGS_OFFSET);
                    let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
                    let cond = binop(jit, IR_AND, IR_U32, flags, c);
                    let if_has_type_hints = _ir_if(jctx(jit), cond);
                    _ir_if_true(jctx(jit), if_has_type_hints);
                    merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
                    _ir_if_false(jctx(jit), if_has_type_hints);
                }
                // JIT: opline += num_args;

                // ir_MUL_U32(num_args,
                //   ir_CONST_U32(sizeof(zend_op)))
                // right-to-left.
                let c = ir_const_u32(
                    jctx(jit),
                    ::core::mem::size_of::<zend_op>() as u32,
                );
                let mut ref_ = binop(jit, IR_MUL, IR_U32, num_args_ref, c);

                if ::core::mem::size_of::<*mut c_void>() == 8 {
                    // ir_ZEXT_A(ref)
                    ref_ = ir_fold1(
                        jctx(jit),
                        ir_opt(IR_ZEXT as u32, IR_ADDR as u32),
                        ref_,
                    );
                }

                // jit_STORE_IP(jit,
                //   ir_ADD_A(jit_IP(jit), ref))
                // right-to-left.
                let ip = jit_ip(jit);
                let sum = binop(jit, IR_ADD, IR_ADDR, ip, ref_);
                jit_store_ip(jit, sum);
            }

            merge_inputs = _ir_end_list(jctx(jit), merge_inputs);
            _ir_merge_list(jctx(jit), merge_inputs);

            // JIT: if (EXPECTED((int)num_args < op_array->last_var)) {
            let last_var: ir_ref;

            if !func.is_null() {
                last_var =
                    ir_const_u32(jctx(jit), (*func).op_array.last_var as u32);
            } else {
                debug_assert!(func_ref != 0);
                // ir_LOAD_U32(ir_ADD_OFFSET(func_ref,
                //   offsetof(zend_op_array, last_var)))
                let a =
                    jit_add_offset(jit, func_ref, OP_ARRAY_LAST_VAR_OFFSET);
                last_var = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            }

            let mut idx = binop(jit, IR_SUB, IR_U32, last_var, num_args_ref);
            // ir_IF(ir_GT(idx, ir_CONST_U32(0)))
            // right-to-left.
            let c = ir_const_u32(jctx(jit), 0);
            let gt = cmpop(jit, IR_GT, idx, c);
            let if_need = _ir_if(jctx(jit), gt);
            _ir_if_true(jctx(jit), if_need);

            // JIT: zval *var = EX_VAR_NUM(num_args);
            if ::core::mem::size_of::<*mut c_void>() == 8 {
                // ir_ZEXT_A(num_args)
                num_args_ref = ir_fold1(
                    jctx(jit),
                    ir_opt(IR_ZEXT as u32, IR_ADDR as u32),
                    num_args_ref,
                );
            }
            // ir_ADD_OFFSET(ir_ADD_A(jit_FP(jit),
            //   ir_MUL_A(num_args,
            //     ir_CONST_ADDR(sizeof(zval)))),
            //   (ZEND_CALL_FRAME_SLOT * sizeof(zval)) +
            //     offsetof(zval, u1.type_info))
            // right-to-left: the MUL chain, then
            // jit_FP, then the ADDs.
            let c = jit_const_addr(jit, ::core::mem::size_of::<zval>());
            let mul = binop(jit, IR_MUL, IR_ADDR, num_args_ref, c);
            let fp = jit_fp(jit);
            let sum = binop(jit, IR_ADD, IR_ADDR, fp, mul);
            let mut var_ref = jit_add_offset(
                jit,
                sum,
                (ZEND_CALL_FRAME_SLOT as usize
                    * ::core::mem::size_of::<zval>())
                    + 8, // offsetof(zval, u1.type_info)
            );

            // ir_LOOP_BEGIN(ir_END())
            let end = _ir_end(jctx(jit));
            let loop_ref = crate::ext_opcache_jit_ir::_ir_loop_begin(
                jctx(jit),
                end,
            );
            var_ref = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, var_ref, IR_UNUSED);
            idx = _ir_phi_2(jctx(jit), IR_U32 as ir_type, idx, IR_UNUSED);
            // ir_STORE(var_ref, ir_CONST_I32(IS_UNDEF))
            // right-to-left.
            let c = ir_const_i32(jctx(jit), IS_UNDEF as i32);
            _ir_store(jctx(jit), var_ref, c);
            // ir_PHI_SET_OP(var_ref, 2,
            //   ir_ADD_OFFSET(var_ref, sizeof(zval)))
            // right-to-left.
            let a = jit_add_offset(jit, var_ref, ::core::mem::size_of::<zval>());
            crate::ext_opcache_jit_ir::_ir_phi_set_op(jctx(jit), var_ref, 2, a);
            // ir_SUB_U32(idx, ir_CONST_U32(1))
            // right-to-left.
            let c = ir_const_u32(jctx(jit), 1);
            let idx2 = binop(jit, IR_SUB, IR_U32, idx, c);
            crate::ext_opcache_jit_ir::_ir_phi_set_op(jctx(jit), idx, 2, idx2);
            let if_not_zero = _ir_if(jctx(jit), idx2);
            _ir_if_true(jctx(jit), if_not_zero);
            // ir_MERGE_SET_OP(loop, 2, ir_LOOP_END())
            // right-to-left.
            let end = _ir_loop_end(jctx(jit));
            _ir_merge_set_op(jctx(jit), loop_ref, 2, end);
            _ir_if_false(jctx(jit), if_not_zero);
            merge_with_empty_false(jit, if_need);
        }

        // ZEND_OBSERVER_ENABLED is
        // (zend_observer_fcall_op_array_extension != -1).
        if zend_observer_fcall_op_array_extension != -1
            && (func.is_null()
                || func_fn_flags(func)
                    & (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_GENERATOR)
                    == 0)
        {
            let mut observer_handler: ir_ref = IR_UNUSED;
            // C shadows rx here.
            let rx2 = jit_fp(jit);
            let mut observer_opline: *const zend_op = ::core::ptr::null();
            let mut unobserved_data = jit_observer_fcall_is_unobserved_start(
                jit,
                func,
                &raw mut observer_handler,
                rx2,
                func_ref,
            );
            if !trace.is_null()
                && (trace_op(trace) != ZEND_JIT_TRACE_END
                    || trace_stop(trace)
                        < zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER
                            as u8)
            {
                // trace[1] (16-byte stride)
                let trace1 = (trace as *const u8).add(TRACE_REC_SIZE)
                    as *const zend_jit_trace_rec;
                debug_assert!(
                    trace_op(trace1) == ZEND_JIT_TRACE_VM
                        || trace_op(trace1) == ZEND_JIT_TRACE_END
                );
                // trace[1].opline (raw read)
                observer_opline = *((trace1 as *const u8)
                    .add(TRACE_REC_OPLINE_OFFSET)
                    as *const *const zend_op);
                jit_set_ex_opline(jit, observer_opline);
            } else {
                // EX(opline) = opline
                // ir_STORE(jit_EX(opline), jit_IP(jit))
                // right-to-left.
                let ip = jit_ip(jit);
                let a = jit_ex(jit, EX_OPLINE_OFFSET);
                _ir_store(jctx(jit), a, ip);
            }
            jit_observer_fcall_begin(jit, rx2, observer_handler);

            zend_jit_check_timeout(jit, observer_opline, ::core::ptr::null());

            jit_observer_fcall_is_unobserved_end(
                jit,
                &raw mut unobserved_data,
            );
        }

        if !trace.is_null() {
            if func.is_null() && (*opline).opcode != ZEND_DO_UCALL {
                user_path = _ir_end(jctx(jit));
            }
        } else {
            // do { ... } while (0); break leaves the
            // block, skipping the fallback.
            'fallback: {
                if recursive_call_through_jmp {
                    let begin: ir_ref;
                    let end: ir_ref;

                    /* attempt to convert direct recursive call into loop */
                    begin = *(*jit).bb_start_ref.add(num_args as usize);
                    debug_assert!(begin != IR_UNUSED);
                    let insn = (*jit).ctx.ir_base.add(begin as usize);
                    if (*insn).op == IR_BEGIN {
                        end = _ir_loop_end(jctx(jit));
                        let insn = (*jit).ctx.ir_base.add(begin as usize);
                        (*insn).op = IR_LOOP_BEGIN;
                        (*insn).inputs_count = 2;
                        (*insn).op2 = end;
                        break 'fallback;
                    } else if ((*insn).op == IR_MERGE
                        || (*insn).op == IR_LOOP_BEGIN)
                        && (*insn).inputs_count == 2
                    {
                        end = _ir_loop_end(jctx(jit));
                        let insn = (*jit).ctx.ir_base.add(begin as usize);
                        (*insn).op = IR_LOOP_BEGIN;
                        (*insn).inputs_count = 3;
                        (*insn).op3 = end;
                        break 'fallback;
                    }
                }
                /* fallback to indirect JMP or RETURN */
                if GCC_GLOBAL_REGS != 0
                    || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL
                {
                    // zend_jit_tailcall_handler(jit,
                    //   ir_LOAD_A(jit_IP(jit)))
                    let ip = jit_ip(jit);
                    let handler = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
                    zend_jit_tailcall_handler(jit, handler);
                } else {
                    // zend_jit_vm_enter(jit, jit_IP(jit))
                    let ip = jit_ip(jit);
                    zend_jit_vm_enter(jit, ip);
                }
            }

            let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);
            if (*bb).successors_count > 0 {
                let succ: c_int;
                let mut ref_: ir_ref;

                debug_assert!((*bb).successors_count == 1);
                succ = *(*bb).successors.add(0);
                /* Add a fake control edge from UNREACHABLE/RETURN to the following ENTRY */
                ref_ = (*jit).ctx.insns_count - 1;
                debug_assert!(
                    (*(*jit).ctx.ir_base.add(ref_ as usize)).op
                        == IR_UNREACHABLE
                        || (*(*jit).ctx.ir_base.add(ref_ as usize)).op
                            == IR_RETURN
                        || (*(*jit).ctx.ir_base.add(ref_ as usize)).op
                            == IR_LOOP_END
                );
                debug_assert!(
                    (*(*(*jit).ssa).cfg.blocks.add(succ as usize)).flags
                        & ZEND_BB_ENTRY
                        != 0
                );
                ref_ = zend_jit_continue_entry(
                    jit,
                    ref_,
                    (*(*(*jit).ssa).cfg.blocks.add(succ as usize)).start
                        as u32,
                );
                if !func.is_null() || (*opline).opcode == ZEND_DO_UCALL {
                    _zend_jit_add_predecessor_ref(jit, succ, (*jit).b, ref_);
                    (*jit).b = -1;
                } else {
                    user_path = ref_;
                }
            }
        }
    }

    if (func.is_null() || func_type(func) == ZEND_INTERNAL_FUNCTION)
        && (*opline).opcode != ZEND_DO_UCALL
    {
        if func.is_null() && (*opline).opcode != ZEND_DO_ICALL {
            _ir_if_false(jctx(jit), if_user);
        }

        // JIT: EG(current_execute_data) = execute_data;
        // ir_STORE(jit_EG(current_execute_data), rx)
        let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
        _ir_store(jctx(jit), eg, rx);

        // ZEND_OBSERVER_ENABLED is
        // (zend_observer_fcall_op_array_extension != -1).
        let may_have_observer = zend_observer_fcall_op_array_extension != -1
            && (func.is_null()
                || func_fn_flags(func)
                    & (ZEND_ACC_CALL_VIA_TRAMPOLINE | ZEND_ACC_GENERATOR)
                    == 0);
        if may_have_observer {
            let mut observer_handler: ir_ref = IR_UNUSED;
            // func_ref ? func_ref :
            //   ir_LOAD_A(jit_CALL(rx, func));
            // last argument evaluates first
            // (right-to-left).
            let func_arg = if func_ref != 0 {
                func_ref
            } else {
                let a = jit_call(jit, rx, EX_FUNC_OFFSET);
                _ir_load(jctx(jit), IR_ADDR as ir_type, a)
            };
            let mut unobserved_data = jit_observer_fcall_is_unobserved_start(
                jit,
                func,
                &raw mut observer_handler,
                rx,
                func_arg,
            );
            jit_observer_fcall_begin(jit, rx, observer_handler);
            jit_observer_fcall_is_unobserved_end(
                jit,
                &raw mut unobserved_data,
            );
        }

        // JIT: ZVAL_NULL(EX_VAR(opline->result.var));
        let mut res_addr: zend_jit_addr = IR_UNUSED as zend_jit_addr;
        let func_ptr: ir_ref;

        // RETURN_VALUE_USED(opline)
        if (*opline).result_type != IS_UNUSED {
            res_addr =
                zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize);
        } else {
            /* CPU stack allocated temporary zval */
            let ptr: ir_ref;

            if (*jit).ctx.fixed_call_stack_size == 0 {
                // JIT: alloca(sizeof(void*));
                // ir_ALLOCA(ir_CONST_ADDR(sizeof(zval)))
                let size = jit_const_addr(jit, ::core::mem::size_of::<zval>());
                ptr = _ir_alloca(jctx(jit), size);
            } else {
                // Non-_WIN64 branch (the _WIN64 form
                // adds IR_SHADOW_ARGS, not compiled on
                // this target).
                // ir_HARD_COPY_A(ir_RLOAD_A(IR_REG_SP))
                let sp =
                    _ir_rload(jctx(jit), IR_ADDR as ir_type, IR_REG_SP as ir_ref);
                ptr = ir_emit2(
                    jctx(jit),
                    ir_opt(IR_COPY as u32, IR_ADDR as u32),
                    sp,
                    IR_COPY_HARD,
                );
            }
            res_addr = zend_addr_ref_zval(ptr);
        }

        jit_set_z_type_info(jit, res_addr, IS_NULL as u32);

        zend_jit_reset_last_valid_opline(jit);

        // JIT: (zend_execute_internal ? zend_execute_internal : fbc->internal_function.handler)(call, ret);
        let res_ref = jit_zval_addr(jit, res_addr);
        if zend_execute_internal.is_some() {
            // ir_CALL_2(IR_VOID,
            //   ir_CONST_FUNC(zend_execute_internal),
            //   rx, res_ref) right-to-left.
            let f = jit_const_func(
                jit,
                zend_execute_internal.map(|f| f as usize).unwrap_or(0),
                0,
            );
            _ir_call_2(jctx(jit), IR_VOID as ir_type, f, rx, res_ref);
        } else {
            if !func.is_null() {
                // ir_CONST_FC_FUNC(
                //   func->internal_function.handler)
                // (handler raw read)
                func_ptr = jit_const_func(
                    jit,
                    *((func as *const u8).add(FUNC_HANDLER_OFFSET)
                        as *const usize),
                    IR_FASTCALL_FUNC,
                );
            } else {
                // ir_LOAD_A(ir_ADD_OFFSET(func_ref,
                //   offsetof(zend_internal_function,
                //     handler)))
                let a = jit_add_offset(jit, func_ref, FUNC_HANDLER_OFFSET);
                func_ptr = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                // #if defined(IR_TARGET_X86)
                // func_ptr = ir_CAST_FC_FUNC(func_ptr);
                // (not compiled on x86_64)
            }
            _ir_call_2(jctx(jit), IR_VOID as ir_type, func_ptr, rx, res_ref);
        }

        if may_have_observer {
            jit_observer_fcall_end(jit, rx, res_ref);
        }

        /* When zend_interrupt_function is set, it gets called while
		 * the frame is still on top. This is less efficient than
		 * doing it later once it's popped off. There is code further
		 * down that handles when there isn't an interrupt function.
		 */
        if zend_interrupt_function.is_some() {
            // JIT: if (EG(vm_interrupt)) zend_fcall_interrupt(execute_data);
            // ir_IF(ir_LOAD_U8(jit_EG(vm_interrupt)))
            let eg = jit_eg(jit, EG_VM_INTERRUPT_OFFSET);
            let val = _ir_load(jctx(jit), IR_U8 as ir_type, eg);
            let if_interrupt = _ir_if(jctx(jit), val);
            _ir_if_true_cold(jctx(jit), if_interrupt);
            // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
            //   zend_fcall_interrupt), rx)
            let f = jit_const_func(
                jit,
                zend_fcall_interrupt as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, rx);
            merge_with_empty_false(jit, if_interrupt);
        }

        // JIT: EG(current_execute_data) = execute_data;
        // ir_STORE(jit_EG(current_execute_data),
        //   jit_FP(jit)) right-to-left.
        let fp = jit_fp(jit);
        let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
        _ir_store(jctx(jit), eg, fp);

        // JIT: zend_vm_stack_free_args(call);
        if !func.is_null() && !unknown_num_args {
            i = 0;
            while i < call_num_args {
                if zend_jit_needs_arg_dtor(func, i, call_info) {
                    let offset = ex_num_to_var(i as c_int); // EX_NUM_TO_VAR(i)
                    let var_addr =
                        zend_addr_mem_zval(ZREG_RX as i32, offset as usize);

                    jit_zval_ptr_dtor(
                        jit,
                        var_addr,
                        MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN,
                        false,
                        opline,
                    );
                }
                i += 1;
            }
        } else {
            // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
            //   zend_jit_vm_stack_free_args_helper),
            //   rx)
            let f = jit_const_func(
                jit,
                zend_jit_vm_stack_free_args_helper as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, rx);
        }

        if may_have_extra_named_params {
            // JIT: if (UNEXPECTED(ZEND_CALL_INFO(call) & ZEND_CALL_HAS_EXTRA_NAMED_PARAMS))
            // ir_IF(ir_AND_U8(ir_LOAD_U8(
            //   ir_ADD_OFFSET(rx,
            //     offsetof(zend_execute_data,
            //       This.u1.type_info) + 3)),
            //   ir_CONST_U8(
            //     ZEND_CALL_HAS_EXTRA_NAMED_PARAMS
            //       >> 24))) right-to-left.
            let c = ir_const_u8(
                jctx(jit),
                (ZEND_CALL_HAS_EXTRA_NAMED_PARAMS >> 24) as u8,
            );
            let a = jit_add_offset(jit, rx, EX_THIS_TYPE_INFO_OFFSET + 3);
            let b = _ir_load(jctx(jit), IR_U8 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U8, b, c);
            let if_has_named = _ir_if(jctx(jit), cond);
            _ir_if_true_cold(jctx(jit), if_has_named);

            // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
            //   zend_free_extra_named_params),
            //   ir_LOAD_A(jit_CALL(rx,
            //     extra_named_params)))
            // right-to-left: the load chain before
            // ir_CONST_FC_FUNC.
            let a = jit_call(jit, rx, EX_EXTRA_NAMED_PARAMS_OFFSET);
            let arg = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            let f = jit_const_func(
                jit,
                zend_free_extra_named_params as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, arg);

            merge_with_empty_false(jit, if_has_named);
        }

        if (*opline).opcode == ZEND_DO_FCALL {
            // TODO: optimize ???
            // JIT: if (UNEXPECTED(ZEND_CALL_INFO(call) & ZEND_CALL_RELEASE_THIS))
            // ir_IF(ir_AND_U8(ir_LOAD_U8(
            //   ir_ADD_OFFSET(rx,
            //     offsetof(zend_execute_data,
            //       This.u1.type_info) + 2)),
            //   ir_CONST_U8(ZEND_CALL_RELEASE_THIS
            //     >> 16))) right-to-left.
            let c = ir_const_u8(jctx(jit), (ZEND_CALL_RELEASE_THIS >> 16) as u8);
            let a = jit_add_offset(jit, rx, EX_THIS_TYPE_INFO_OFFSET + 2);
            let b = _ir_load(jctx(jit), IR_U8 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U8, b, c);
            let if_release_this = _ir_if(jctx(jit), cond);
            _ir_if_true_cold(jctx(jit), if_release_this);

            // JIT: OBJ_RELEASE(Z_OBJ(RX->This));
            // jit_OBJ_RELEASE(jit, ir_LOAD_A(
            //   jit_CALL(rx, This.value.obj)))
            let a = jit_call(jit, rx, EX_THIS_OFFSET);
            let obj = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
            jit_obj_release(jit, obj);

            merge_with_empty_false(jit, if_release_this);
        }

        let mut allocated_path: ir_ref = IR_UNUSED;

        if jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
            || jit_globals.current_frame.is_null()
            || (*jit_globals.current_frame).call.is_null()
            // !TRACE_FRAME_IS_NESTED(JIT_G(current_frame)->call)
            || (*(*jit_globals.current_frame).call)._info
                & TRACE_FRAME_MASK_NESTED
                == 0
            || (*prev_opline).opcode == ZEND_SEND_UNPACK
            || (*prev_opline).opcode == ZEND_SEND_ARRAY
            || (*prev_opline).opcode == ZEND_CHECK_UNDEF_ARGS
        {
            // JIT: zend_vm_stack_free_call_frame(call);
            // JIT: if (UNEXPECTED(ZEND_CALL_INFO(call) & ZEND_CALL_ALLOCATED))
            // ir_IF(ir_AND_U8(ir_LOAD_U8(
            //   ir_ADD_OFFSET(rx,
            //     offsetof(zend_execute_data,
            //       This.u1.type_info) + 2)),
            //   ir_CONST_U8(ZEND_CALL_ALLOCATED
            //     >> 16))) right-to-left.
            let c = ir_const_u8(jctx(jit), (ZEND_CALL_ALLOCATED >> 16) as u8);
            let a = jit_add_offset(jit, rx, EX_THIS_TYPE_INFO_OFFSET + 2);
            let b = _ir_load(jctx(jit), IR_U8 as ir_type, a);
            let cond = binop(jit, IR_AND, IR_U8, b, c);
            let if_allocated = _ir_if(jctx(jit), cond);
            _ir_if_true_cold(jctx(jit), if_allocated);

            // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
            //   zend_jit_free_call_frame), rx)
            let f = jit_const_func(
                jit,
                zend_jit_free_call_frame as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, f, rx);

            allocated_path = _ir_end(jctx(jit));
            _ir_if_false(jctx(jit), if_allocated);
        }

        // ir_STORE(jit_EG(vm_stack_top), rx)
        let eg = jit_eg(jit, EG_VM_STACK_TOP_OFFSET);
        _ir_store(jctx(jit), eg, rx);

        if allocated_path != 0 {
            merge_with(jit, allocated_path); // ir_MERGE_WITH(allocated_path)
        }

        // RETURN_VALUE_USED(opline)
        if (*opline).result_type == IS_UNUSED {
            let mut ce: *mut zend_class_entry = ::core::ptr::null_mut();
            let mut ce_is_instanceof = false;
            let mut func_info: u32 = if !call_info.is_null() {
                zend_get_func_info(
                    call_info,
                    ssa,
                    &raw mut ce,
                    &raw mut ce_is_instanceof,
                )
            } else {
                MAY_BE_ANY | MAY_BE_REF | MAY_BE_RC1 | MAY_BE_RCN
            };

            /* If an exception is thrown, the return_value may stay at the
			 * original value of null. */
            func_info |= MAY_BE_NULL;

            if func_info
                & (MAY_BE_STRING
                    | MAY_BE_ARRAY
                    | MAY_BE_OBJECT
                    | MAY_BE_RESOURCE
                    | MAY_BE_REF)
                != 0
            {
                let sp: ir_ref;
                if (*jit).ctx.fixed_call_stack_size == 0 {
                    // ir_RLOAD_A(IR_REG_SP)
                    sp = _ir_rload(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        IR_REG_SP as ir_ref,
                    );
                } else {
                    // Non-_WIN64 branch (the _WIN64
                    // form adds IR_SHADOW_ARGS, not
                    // compiled on this target).
                    // ir_RLOAD_A(IR_REG_SP)
                    sp = _ir_rload(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        IR_REG_SP as ir_ref,
                    );
                }
                res_addr = zend_addr_ref_zval(sp);
                jit_zval_ptr_dtor(jit, res_addr, func_info, true, opline);
            }
            if (*jit).ctx.fixed_call_stack_size == 0 {
                // JIT: revert alloca
                // ir_AFREE(ir_CONST_ADDR(sizeof(zval)))
                let size = jit_const_addr(jit, ::core::mem::size_of::<zval>());
                _ir_afree(jctx(jit), size);
            }
        }

        // JIT: if (UNEXPECTED(EG(exception) != NULL)) {
        // ir_GUARD_NOT(ir_LOAD_A(jit_EG_exception(jit)),
        //   jit_STUB_ADDR(jit, jit_stub_icall_throw))
        // right-to-left.
        let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_icall_throw);
        let eg = jit_eg_exception(jit);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
        _ir_guard_not(jctx(jit), val, stub);

        /* If there isn't a zend_interrupt_function, the timeout is
		 * handled here because it's more efficient.
		 */
        if zend_interrupt_function.is_none() {
            // TODO: Can we avoid checking for interrupts after each call ???
            if !trace.is_null() && (*jit).last_valid_opline != opline {
                // (int32_t upstream; the getter returns
                // uint32_t, kept u32 as in chunks 5-8)
                let exit_point = zend_jit_trace_get_exit_point(
                    opline.add(1),
                    ZEND_JIT_EXIT_TO_VM,
                );

                exit_addr = zend_jit_trace_get_exit_addr(exit_point);
                if exit_addr.is_null() {
                    return 0;
                }
            } else {
                exit_addr = ::core::ptr::null();
            }

            zend_jit_check_timeout(jit, opline.add(1), exit_addr);
        }

        if (trace.is_null() || func.is_null())
            && (*opline).opcode != ZEND_DO_ICALL
        {
            jit_load_ip_addr(jit, opline.add(1));
        } else if !trace.is_null()
            && trace_op(trace) == ZEND_JIT_TRACE_END
            && trace_stop(trace)
                >= zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_INTERPRETER as u8
        {
            jit_load_ip_addr(jit, opline.add(1));
        }
    }

    if user_path != 0 {
        merge_with(jit, user_path); // ir_MERGE_WITH(user_path)
    }

    1
}
// ---- zend_jit_ir.c:10796-11064 (R589 chunk 9 part B:
// ---- zend_jit_constructor, zend_jit_verify_arg_type,
// ---- zend_jit_recv, zend_jit_recv_init,
// ---- zend_jit_verify_return_type). Splice into
// ---- src/ext_opcache_jit_zend_jit_ir.rs at end of
// ---- module; nothing here enables JIT.
//
// Needed external items (not in tmp/r589/fns.txt or
// consts.txt; referenced by naming convention below,
// NOT defined here -- integrator to add):
//   - type zend_arg_info (zend_compile.h:498-502):
//     sizeof 32, name@0, type@8 (zend_type ptr@8,
//     type_mask@16), default_value@24. Only the
//     pointer, +-index arithmetic (arg_info[-1] is
//     the return info) and raw type_mask reads at
//     the existing ARG_INFO_TYPE_MASK_OFFSET are
//     used, so an opaque 32-byte view suffices;
//     add()/offset() arithmetic needs the real
//     sizeof 32 (existing SIZEOF_ZEND_ARG_INFO /
//     ZEND_ARG_INFO_SIZE).
//   - const ZEND_JIT_LEVEL_INLINE: u8 = 2
//     (zend_jit.h:34; compared against the u8
//     jit_globals.opt_level).
//   - const ZEND_ACC_HAS_TYPE_HINTS: u32 = 1 << 8
//     (zend_compile.h:245, fn_flags bit).
//   - const ZEND_RECV: u8 = 63
//     (zend_vm_opcodes.h:187; module opcode
//     constants are u8, ZEND_RECV_INIT=64 exists).
//   - const IS_CONSTANT_AST: u8 = 11
//     (zend_types.h:644; Z_CONSTANT_P(zv) is
//     Z_TYPE_P(zv) == IS_CONSTANT_AST).
//   - const _ZEND_TYPE_MASK: u32 = (1 << 25) - 1
//     and _ZEND_TYPE_MAY_BE_MASK: u32 = (1 << 18) - 1
//     (zend_types.h:146,163; ZEND_TYPE_IS_SET(t) is
//     (t.type_mask & _ZEND_TYPE_MASK) != 0,
//     ZEND_TYPE_PURE_MASK(t) is
//     t.type_mask & _ZEND_TYPE_MAY_BE_MASK).
//   - const TRACE_FRAME_SHIFT_NUM_ARGS: u32 = 16
//     (zend_jit_internal.h:578;
//     TRACE_FRAME_NUM_ARGS(frame) is
//     ((int)(frame)->_info) >> 16, arithmetic
//     shift of the existing _info field).
//   - fn zend_jit_do_fcall (zend_jit_ir.c:10089,
//     chunk 9 part A) assumed signature:
//     (jit: *mut zend_jit_ctx, opline: *const
//     zend_op, op_array: *const zend_op_array,
//     ssa: *mut zend_ssa, call_level: c_int,
//     next_block: u32, trace: *mut
//     zend_jit_trace_rec) -> c_int. C next_block
//     here is int and do_fcall's is unsigned int;
//     passed as `next_block as u32` -- adjust if
//     part A lands it as c_int.
//   - Deferred helpers, address taken only (never
//     called at JIT-compile time; integrator adds
//     jit_deferred_abort! or extern declarations):
//     zend_jit_verify_arg_slow
//     (zend_jit_helpers.c:2009, static bool
//     ZEND_FASTCALL (zval *arg,
//     zend_arg_info *arg_info)),
//     zend_jit_verify_return_slow
//     (zend_jit_helpers.c:2022, static void
//     ZEND_FASTCALL (zval *arg,
//     const zend_op_array *op_array,
//     zend_arg_info *arg_info)),
//     zend_missing_arg_error (real Zend symbol,
//     zend_execute.h:64, void ZEND_FASTCALL
//     (const zend_execute_data *execute_data)),
//     zval_update_constant_ex (real Zend symbol,
//     zend_execute.h:286, zend_result
//     ZEND_FASTCALL (zval *pp,
//     zend_class_entry *scope)).
// Import additions needed: none (ctx_control,
// _ir_if/_true/_false/_true_cold/_false_cold,
// _ir_end, _ir_merge_2, _ir_guard, _ir_ijmp,
// _ir_load, _ir_call_1/2/3, ir_const_u8/u32 and
// IR_AND/IR_SHL/IR_GE/IR_NE/IR_U32/IR_BOOL/IR_I32/
// IR_ADDR/IR_UNUSED are already imported).
// Existing helpers relied on: jctx, binop, cmpop,
// merge_with, merge_with_empty_true, jit_if_ex,
// jit_cmp_ip, jit_const_addr, jit_const_func
// (+IR_FASTCALL_FUNC), jit_add_offset, jit_ex,
// jit_fp, jit_set_ex_opline, jit_zval_addr,
// jit_z_type, jit_z_type_ref, jit_if_z_type,
// jit_if_z_type_ref, jit_z_ptr_ref,
// jit_zval_deref_ref, jit_zval_copy_const,
// jit_zval_ptr_dtor, jit_stub_addr
// (jit_stub_exception_handler),
// zend_jit_tail_handler, zend_jit_check_exception,
// zend_jit_zval_check_undef,
// zend_jit_trace_get_exit_point (existing loud
// abort stub; the hot-trace recv exit path cannot
// run until the trace chunk lands),
// zend_jit_trace_get_exit_addr, op_array_fn_flags,
// stack_type, ex_var_to_num, is_power_of_two,
// concrete_type, z_type_p, zend_addr_mem_zval,
// zend_addr_const_zval, jit_globals
// trigger/opt_level/current_frame (prev/_info/
// stack fields), (*jit).ssa/b/bb_predecessors/
// bb_edges, zend_op fields opcode/op1/op2/result/
// op1_type, MAY_BE_*/IS_* constants, ZREG_FP,
// ZEND_JIT_ON_HOT_TRACE, ZEND_JIT_EXIT_TO_VM,
// ZEND_ACC_VARIADIC, ZEND_RECV_INIT,
// _ZEND_SEND_MODE_SHIFT, EX_FUNC_OFFSET,
// EX_THIS_NUM_ARGS_OFFSET, OP_ARRAY_NUM_ARGS_OFFSET,
// OP_ARRAY_SCOPE_OFFSET, FUNC_ARG_INFO_OFFSET,
// ARG_INFO_TYPE_MASK_OFFSET,
// ZEND_REFERENCE_VAL_OFFSET.
// Field access: the zend_op_array view has no
// fn_flags/num_args/arg_info members, so those go
// through the existing offset constants + raw
// reads (op_array_fn_flags / func_type style):
// common.fn_flags@4, common.num_args@32,
// common.arg_info@40, arg_info.type.type_mask@16
// (all measured in earlier chunks). OP1_ADDR() in
// zend_jit_verify_return_type is inlined
// (non-abs RT_CONSTANT is opline-relative, same
// shape as chunk 5-8 OP1_ADDR/RES_ADDR inlining);
// RT_CONSTANT in zend_jit_recv_init likewise.
// ZEND_ADDR_MEM_ZVAL(ZREG_FP, var) is
// zend_addr_mem_zval(ZREG_FP as i32, var as usize).
// ZEND_ARG_SEND_MODE(arg_info) is
// (type.type_mask >> _ZEND_SEND_MODE_SHIFT) & 3.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention, as in
// chunks 3-8. In particular
// ir_AND_U32(ir_SHL_U32(ir_CONST_U32(1),
// jit_Z_TYPE{,_ref}(..)), ir_CONST_U32(type_mask))
// materialises type_mask, then the type load, then
// the 1; ir_GUARD(ir_GE(ir_LOAD_U32(jit_EX(..)),
// ir_CONST_U32(arg_num)), ir_CONST_ADDR(exit_addr))
// materialises exit_addr, then arg_num, then the
// load chain; ir_CALL_1 materialises jit_FP before
// ir_CONST_FC_FUNC; ir_CALL_2/3 materialise the
// last argument first and ir_CONST_FC_FUNC last;
// ir_GUARD(ref, jit_STUB_ADDR(..)) materialises
// the stub address first; ir_MERGE_2(edge,
// ir_END()) emits ir_END before the plain edge
// load. jit_if_Z_TYPE_ref's ir_CONST_U8 argument
// materialises before the call, exactly as in C.
// Open points / preserved upstream quirks:
//   - zend_jit_constructor's else branch (control
//     present) sets jit->b = -1, the !control
//     branch does not; preserved verbatim. The
//     bb_edges slot is cached once here; C
//     re-reads bb_predecessors[next_block] at each
//     use, but nothing between the reads writes
//     it, so emission is identical.
//   - zend_jit_verify_arg_type emits
//     jit_ZVAL_ADDR before the hot-trace recorded-
//     type early return, so the address chain is
//     emitted even when the check is then skipped
//     entirely; preserved. The recorded type test
//     is (type_mask & (1u << type)) with type a
//     uint8_t already known != IS_UNKNOWN.
//   - zend_jit_recv compares arg_num (uint32_t)
//     against TRACE_FRAME_NUM_ARGS (int); the
//     preceding < 0 test short-circuits, so the
//     cast to u32 here is only reached for
//     non-negative counts, as in C. The C
//     int32_t exit_point is the existing stub's
//     u32 return passed straight to
//     zend_jit_trace_get_exit_addr, as elsewhere
//     in the module.
//   - zend_jit_recv_init's is_last parameter is
//     unused upstream; kept as _is_last. Its
//     do { ... } while (0) is a labeled block so
//     the two break paths stay verbatim. The
//     hot-trace branch copies the default only
//     when the arg is known missing and emits no
//     runtime check at all otherwise; preserved.
//   - zend_jit_verify_return_type always returns
//     1 (bool true) and dereferences
//     op_array->arg_info[-1] unconditionally;
//     preserved. needs_slow_check stays set when
//     type_mask == 0 or the recorded op1_info is
//     disjoint from type_mask (the /* pass */
//     arm), so the slow call is still emitted.
//   - ZEND_ASSERT is debug_assert! throughout;
//     EXPECTED/UNEXPECTED are plain conditions.

pub unsafe fn zend_jit_constructor(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    ssa: *mut zend_ssa,
    call_level: c_int,
    next_block: c_int,
) -> c_int {
    // jit_IF_ex(jit, jit_CMP_IP(jit, IR_NE, opline),
    //   next_block)
    let if_skip_constructor =
        jit_if_ex(jit, jit_cmp_ip(jit, IR_NE, opline), next_block);

    _ir_if_false(jctx(jit), if_skip_constructor);

    if jit_globals.opt_level < ZEND_JIT_LEVEL_INLINE {
        if zend_jit_tail_handler(jit, opline) == 0 {
            return 0;
        }
    } else {
        if zend_jit_do_fcall(
            jit,
            opline,
            op_array,
            ssa,
            call_level,
            next_block as u32,
            ::core::ptr::null_mut(),
        ) == 0
        {
            return 0;
        }
    }

    /* override predecessors of the next block */
    debug_assert!(
        (*(*(*jit).ssa).cfg.blocks.add(next_block as usize)).predecessors_count == 1
    );
    // jit->bb_edges[jit->bb_predecessors[next_block]]
    let pred = *(*jit).bb_predecessors.add(next_block as usize);
    let edge_slot = (*jit).bb_edges.add(pred as usize);
    if ctx_control(jctx(jit)) == 0 {
        debug_assert!(*edge_slot != 0);
        _ir_if_true(jctx(jit), if_skip_constructor);
        // ir_MERGE_2(jit->bb_edges[..], ir_END())
        // right-to-left.
        let end = _ir_end(jctx(jit));
        _ir_merge_2(jctx(jit), *edge_slot, end);
        *edge_slot = _ir_end(jctx(jit));
    } else {
        debug_assert!(*edge_slot == 0);
        /* merge current control path with the true branch of constructor skip condition */
        // ir_MERGE_WITH_EMPTY_TRUE(if_skip_constructor)
        merge_with_empty_true(jit, if_skip_constructor);
        *edge_slot = _ir_end(jctx(jit));

        (*jit).b = -1;
    }

    1
}

pub unsafe fn zend_jit_verify_arg_type(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    arg_info: *mut zend_arg_info,
    check_exception: bool,
) -> c_int {
    // ZEND_ADDR_MEM_ZVAL(ZREG_FP, opline->result.var)
    let res_addr =
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize);
    // arg_info->type.type_mask (raw read, see header)
    let arg_type_mask =
        *((arg_info as *const u8).add(ARG_INFO_TYPE_MASK_OFFSET) as *const u32);
    // ZEND_TYPE_PURE_MASK(arg_info->type) & MAY_BE_ANY
    let type_mask: u32 = (arg_type_mask & _ZEND_TYPE_MAY_BE_MASK) & MAY_BE_ANY;
    let mut ref_: ir_ref;
    let mut fast_path: ir_ref = IR_UNUSED;

    ref_ = jit_zval_addr(jit, res_addr);
    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
        && !jit_globals.current_frame.is_null()
        && !(*jit_globals.current_frame).prev.is_null()
    {
        let stack = &raw mut (*jit_globals.current_frame).stack
            as *mut zend_jit_trace_stack;
        // STACK_TYPE(stack, EX_VAR_TO_NUM(opline->result.var))
        let type_: u8 = stack_type(stack, ex_var_to_num((*opline).result.var));

        if type_ != IS_UNKNOWN && type_mask & (1u32 << type_) != 0 {
            return 1;
        }
    }

    // ZEND_ARG_SEND_MODE(arg_info)
    if (arg_type_mask >> _ZEND_SEND_MODE_SHIFT) & 3 != 0 {
        if (*opline).opcode == ZEND_RECV_INIT {
            ref_ = jit_zval_deref_ref(jit, ref_);
        } else {
            ref_ = jit_z_ptr_ref(jit, ref_);
            // ir_ADD_OFFSET(ref,
            //   offsetof(zend_reference, val))
            ref_ = jit_add_offset(jit, ref_, ZEND_REFERENCE_VAL_OFFSET);
        }
    }

    if type_mask != 0 {
        if is_power_of_two(type_mask) {
            let type_code: u32 = concrete_type(type_mask);
            // jit_if_Z_TYPE_ref(jit, ref,
            //   ir_CONST_U8(type_code))
            let c = ir_const_u8(jctx(jit), type_code as u8);
            let if_ok = jit_if_z_type_ref(jit, ref_, c);
            _ir_if_true(jctx(jit), if_ok);
            fast_path = _ir_end(jctx(jit));
            _ir_if_false_cold(jctx(jit), if_ok);
        } else {
            // ir_IF(ir_AND_U32(ir_SHL_U32(
            //   ir_CONST_U32(1), jit_Z_TYPE_ref(jit, ref)),
            //   ir_CONST_U32(type_mask))) right-to-left.
            let c_mask = ir_const_u32(jctx(jit), type_mask);
            let t = jit_z_type_ref(jit, ref_);
            let c1 = ir_const_u32(jctx(jit), 1);
            let shl = binop(jit, IR_SHL, IR_U32, c1, t);
            let cond = binop(jit, IR_AND, IR_U32, shl, c_mask);
            let if_ok = _ir_if(jctx(jit), cond);
            _ir_if_true(jctx(jit), if_ok);
            fast_path = _ir_end(jctx(jit));
            _ir_if_false_cold(jctx(jit), if_ok);
        }
    }

    jit_set_ex_opline(jit, opline);
    // ir_CALL_2(IR_BOOL,
    //   ir_CONST_FC_FUNC(zend_jit_verify_arg_slow),
    //   ref, ir_CONST_ADDR(arg_info)) right-to-left.
    let arg_info_ref = jit_const_addr(jit, arg_info as usize);
    let func = jit_const_func(
        jit,
        zend_jit_verify_arg_slow as usize,
        IR_FASTCALL_FUNC,
    );
    ref_ = _ir_call_2(jctx(jit), IR_BOOL as ir_type, func, ref_, arg_info_ref);

    if check_exception {
        // ir_GUARD(ref, jit_STUB_ADDR(jit,
        //   jit_stub_exception_handler)) right-to-left.
        let addr =
            jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
        _ir_guard(jctx(jit), ref_, addr);
    }

    if fast_path != 0 {
        // ir_MERGE_WITH(fast_path)
        merge_with(jit, fast_path);
    }

    1
}

pub unsafe fn zend_jit_recv(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
) -> c_int {
    let arg_num: u32 = (*opline).op1.num;
    let mut arg_info: *mut zend_arg_info = ::core::ptr::null_mut();

    if op_array_fn_flags(op_array) & ZEND_ACC_HAS_TYPE_HINTS != 0 {
        // op_array->num_args / op_array->arg_info
        // (raw reads, see header)
        let num_args =
            *((op_array as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32);
        let arg_info_base = *((op_array as *const u8).add(FUNC_ARG_INFO_OFFSET)
            as *const *mut zend_arg_info);
        // EXPECTED(arg_num <= op_array->num_args)
        if arg_num <= num_args {
            arg_info = arg_info_base.offset(arg_num as isize - 1);
        // UNEXPECTED(op_array->fn_flags & ZEND_ACC_VARIADIC)
        } else if op_array_fn_flags(op_array) & ZEND_ACC_VARIADIC != 0 {
            arg_info = arg_info_base.add(num_args as usize);
        }
        // !ZEND_TYPE_IS_SET(arg_info->type)
        if !arg_info.is_null()
            && *((arg_info as *const u8).add(ARG_INFO_TYPE_MASK_OFFSET)
                as *const u32)
                & _ZEND_TYPE_MASK
                == 0
        {
            arg_info = ::core::ptr::null_mut();
        }
    }

    if !arg_info.is_null() || (*opline.add(1)).opcode != ZEND_RECV {
        if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
            // TRACE_FRAME_NUM_ARGS(JIT_G(current_frame))
            let frame_num_args: i32 = if jit_globals.current_frame.is_null() {
                0
            } else {
                ((*jit_globals.current_frame)._info as i32)
                    >> TRACE_FRAME_SHIFT_NUM_ARGS
            };
            if jit_globals.current_frame.is_null()
                || frame_num_args < 0
                || arg_num > frame_num_args as u32
            {
                let exit_point = zend_jit_trace_get_exit_point(
                    opline,
                    ZEND_JIT_EXIT_TO_VM,
                );
                let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

                if exit_addr.is_null() {
                    return 0;
                }
                // ir_GUARD(ir_GE(ir_LOAD_U32(
                //   jit_EX(This.u2.num_args)),
                //   ir_CONST_U32(arg_num)),
                //   ir_CONST_ADDR(exit_addr))
                // right-to-left.
                let exit_ref = jit_const_addr(jit, exit_addr as usize);
                let c = ir_const_u32(jctx(jit), arg_num);
                let a = jit_ex(jit, EX_THIS_NUM_ARGS_OFFSET);
                let loaded = _ir_load(jctx(jit), IR_U32 as ir_type, a);
                let cond = cmpop(jit, IR_GE, loaded, c);
                _ir_guard(jctx(jit), cond, exit_ref);
            }
        } else {
            // ir_IF(ir_GE(ir_LOAD_U32(
            //   jit_EX(This.u2.num_args)),
            //   ir_CONST_U32(arg_num))) right-to-left.
            let c = ir_const_u32(jctx(jit), arg_num);
            let a = jit_ex(jit, EX_THIS_NUM_ARGS_OFFSET);
            let loaded = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let cond = cmpop(jit, IR_GE, loaded, c);
            let if_ok = _ir_if(jctx(jit), cond);
            _ir_if_false_cold(jctx(jit), if_ok);

            jit_set_ex_opline(jit, opline);
            // ir_CALL_1(IR_VOID,
            //   ir_CONST_FC_FUNC(zend_missing_arg_error),
            //   jit_FP(jit)) right-to-left.
            let fp = jit_fp(jit);
            let func = jit_const_func(
                jit,
                zend_missing_arg_error as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, fp);
            // ir_IJMP(jit_STUB_ADDR(jit,
            //   jit_stub_exception_handler))
            let addr =
                jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
            _ir_ijmp(jctx(jit), addr);
            _ir_if_true(jctx(jit), if_ok);
        }
    }

    if !arg_info.is_null() {
        if zend_jit_verify_arg_type(jit, opline, arg_info, true) == 0 {
            return 0;
        }
    }

    1
}

pub unsafe fn zend_jit_recv_init(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    _is_last: bool,
    may_throw: c_int,
) -> c_int {
    let arg_num: u32 = (*opline).op1.num;
    // RT_CONSTANT(opline, opline->op2):
    // opline-relative (ZEND_USE_ABS_CONST_ADDR==0).
    let zv = (opline as *const u8)
        .add((*opline).op2.constant as i32 as isize as usize)
        as *mut zval;
    // ZEND_ADDR_MEM_ZVAL(ZREG_FP, opline->result.var)
    let res_addr =
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize);
    let mut ref_: ir_ref;
    let if_fail: ir_ref;
    let mut skip_path: ir_ref = IR_UNUSED;

    // TRACE_FRAME_NUM_ARGS(JIT_G(current_frame))
    let frame_num_args: i32 = if jit_globals.current_frame.is_null() {
        0
    } else {
        ((*jit_globals.current_frame)._info as i32)
            >> TRACE_FRAME_SHIFT_NUM_ARGS
    };
    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
        && !jit_globals.current_frame.is_null()
        && frame_num_args >= 0
    {
        if arg_num > frame_num_args as u32 {
            jit_zval_copy_const(
                jit,
                res_addr,
                -1i32 as u32,
                -1i32 as u32,
                zv,
                true,
            );
        }
    } else {
        if jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
            || op_array_fn_flags(op_array) & ZEND_ACC_HAS_TYPE_HINTS != 0
        {
            // ir_IF(ir_GE(ir_LOAD_U32(
            //   jit_EX(This.u2.num_args)),
            //   ir_CONST_U32(arg_num))) right-to-left.
            let c = ir_const_u32(jctx(jit), arg_num);
            let a = jit_ex(jit, EX_THIS_NUM_ARGS_OFFSET);
            let loaded = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            let cond = cmpop(jit, IR_GE, loaded, c);
            let if_skip = _ir_if(jctx(jit), cond);
            _ir_if_true(jctx(jit), if_skip);
            skip_path = _ir_end(jctx(jit));
            _ir_if_false(jctx(jit), if_skip);
        }
        jit_zval_copy_const(jit, res_addr, -1i32 as u32, -1i32 as u32, zv, true);
    }

    // Z_CONSTANT_P(zv)
    if z_type_p(zv) == IS_CONSTANT_AST {
        jit_set_ex_opline(jit, opline);
        // ir_CALL_2(IR_I32,
        //   ir_CONST_FC_FUNC(zval_update_constant_ex),
        //   jit_ZVAL_ADDR(jit, res_addr),
        //   ir_LOAD_A(ir_ADD_OFFSET(ir_LOAD_A(
        //     jit_EX(func)),
        //     offsetof(zend_op_array, scope))))
        // right-to-left.
        let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
        let func_loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
        let a = jit_add_offset(jit, func_loaded, OP_ARRAY_SCOPE_OFFSET);
        let scope = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
        let res_ref = jit_zval_addr(jit, res_addr);
        let func = jit_const_func(
            jit,
            zval_update_constant_ex as usize,
            IR_FASTCALL_FUNC,
        );
        ref_ = _ir_call_2(jctx(jit), IR_I32 as ir_type, func, res_ref, scope);

        if_fail = _ir_if(jctx(jit), ref_);
        _ir_if_true_cold(jctx(jit), if_fail);
        jit_zval_ptr_dtor(
            jit,
            res_addr,
            MAY_BE_ANY | MAY_BE_RC1 | MAY_BE_RCN,
            true,
            opline,
        );
        // ir_IJMP(jit_STUB_ADDR(jit,
        //   jit_stub_exception_handler))
        let addr =
            jit_stub_addr(jit, jit_stub_id::jit_stub_exception_handler);
        _ir_ijmp(jctx(jit), addr);
        _ir_if_false(jctx(jit), if_fail);
    }

    if skip_path != 0 {
        // ir_MERGE_WITH(skip_path)
        merge_with(jit, skip_path);
    }

    if op_array_fn_flags(op_array) & ZEND_ACC_HAS_TYPE_HINTS != 0 {
        // do { ... } while (0)
        'arg_info_check: {
            let arg_info: *mut zend_arg_info;
            // op_array->num_args / op_array->arg_info
            // (raw reads, see header)
            let num_args = *((op_array as *const u8)
                .add(OP_ARRAY_NUM_ARGS_OFFSET)
                as *const u32);
            let arg_info_base = *((op_array as *const u8)
                .add(FUNC_ARG_INFO_OFFSET)
                as *const *mut zend_arg_info);

            if arg_num <= num_args {
                arg_info = arg_info_base.offset(arg_num as isize - 1);
            } else if op_array_fn_flags(op_array) & ZEND_ACC_VARIADIC != 0 {
                arg_info = arg_info_base.add(num_args as usize);
            } else {
                break 'arg_info_check;
            }
            // !ZEND_TYPE_IS_SET(arg_info->type)
            if *((arg_info as *const u8).add(ARG_INFO_TYPE_MASK_OFFSET)
                as *const u32)
                & _ZEND_TYPE_MASK
                == 0
            {
                break 'arg_info_check;
            }
            if zend_jit_verify_arg_type(
                jit,
                opline,
                arg_info,
                may_throw != 0,
            ) == 0
            {
                return 0;
            }
        }
    }

    1
}

pub unsafe fn zend_jit_verify_return_type(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    op1_info: u32,
) -> bool {
    // &op_array->arg_info[-1] (raw read, see header)
    let arg_info_base = *((op_array as *const u8).add(FUNC_ARG_INFO_OFFSET)
        as *const *mut zend_arg_info);
    let arg_info: *mut zend_arg_info = arg_info_base.offset(-1);
    // arg_info->type.type_mask (raw read, see header)
    let arg_type_mask =
        *((arg_info as *const u8).add(ARG_INFO_TYPE_MASK_OFFSET) as *const u32);
    // ZEND_TYPE_IS_SET(arg_info->type)
    debug_assert!(arg_type_mask & _ZEND_TYPE_MASK != 0);
    // OP1_ADDR(): OP_ADDR(opline, op1_type, op1).
    let op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };
    let mut needs_slow_check = true;
    // ZEND_TYPE_PURE_MASK(arg_info->type) & MAY_BE_ANY
    let type_mask: u32 = (arg_type_mask & _ZEND_TYPE_MAY_BE_MASK) & MAY_BE_ANY;
    let mut fast_path: ir_ref = IR_UNUSED;

    if type_mask != 0 {
        if (op1_info & MAY_BE_ANY) & type_mask == 0 {
            /* pass */
        } else if (op1_info & MAY_BE_ANY) | type_mask == type_mask {
            needs_slow_check = false;
        } else if is_power_of_two(type_mask) {
            let type_code: u32 = concrete_type(type_mask);
            let if_ok = jit_if_z_type(jit, op1_addr, type_code as u8);

            _ir_if_true(jctx(jit), if_ok);
            fast_path = _ir_end(jctx(jit));
            _ir_if_false_cold(jctx(jit), if_ok);
        } else {
            // ir_IF(ir_AND_U32(ir_SHL_U32(
            //   ir_CONST_U32(1), jit_Z_TYPE(jit, op1_addr)),
            //   ir_CONST_U32(type_mask))) right-to-left.
            let c_mask = ir_const_u32(jctx(jit), type_mask);
            let t = jit_z_type(jit, op1_addr);
            let c1 = ir_const_u32(jctx(jit), 1);
            let shl = binop(jit, IR_SHL, IR_U32, c1, t);
            let cond = binop(jit, IR_AND, IR_U32, shl, c_mask);
            let if_ok = _ir_if(jctx(jit), cond);

            _ir_if_true(jctx(jit), if_ok);
            fast_path = _ir_end(jctx(jit));
            _ir_if_false_cold(jctx(jit), if_ok);
        }
    }
    if needs_slow_check {
        let mut ref_: ir_ref;

        jit_set_ex_opline(jit, opline);
        ref_ = jit_zval_addr(jit, op1_addr);
        if op1_info & MAY_BE_UNDEF != 0 {
            ref_ = zend_jit_zval_check_undef(
                jit,
                ref_,
                (*opline).op1.var,
                ::core::ptr::null(),
                true,
            );
        }

        // ir_CALL_3(IR_VOID,
        //   ir_CONST_FC_FUNC(zend_jit_verify_return_slow),
        //   ref, ir_LOAD_A(jit_EX(func)),
        //   ir_CONST_ADDR(arg_info)) right-to-left.
        let arg_info_ref = jit_const_addr(jit, arg_info as usize);
        let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
        let func_loaded = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
        let func = jit_const_func(
            jit,
            zend_jit_verify_return_slow as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_call_3(
            jctx(jit),
            IR_VOID as ir_type,
            func,
            ref_,
            func_loaded,
            arg_info_ref,
        );

        zend_jit_check_exception(jit);

        if fast_path != 0 {
            // ir_MERGE_WITH(fast_path)
            merge_with(jit, fast_path);
        }
    }

    true
}
// ---- zend_jit_ir.c:11065-11497 (chunk 9 part C:
// zend_jit_leave_frame, zend_jit_free_cvs,
// zend_jit_free_cv, zend_jit_free_op,
// zend_jit_leave_func, zend_jit_common_return,
// zend_jit_return) ----
//
// NEEDS EXTERNAL ITEMS (not in tmp/r589/fns.txt /
// consts.txt; referenced below by the module's naming
// convention, definitions to be supplied by the
// integrator -- nothing is defined in this part):
// Constants:
//   ZEND_CALL_HAS_SYMBOL_TABLE: u32 = 1 << 20
//     (zend_compile.h:646; leave_func call_info mask)
//   ZEND_CALL_FREE_EXTRA_ARGS: u32 = 1 << 19
//     (zend_compile.h:645; same mask)
//   ZEND_CALL_ALLOCATED: u32 = 1 << 18
//     (zend_compile.h:644; same mask)
//   ZEND_CALL_HAS_EXTRA_NAMED_PARAMS: u32 = 1 << 27
//     (zend_compile.h:653; same mask)
//   ZEND_CALL_FAKE_CLOSURE: u32 = 1 << 23
//     (zend_compile.h:649; same mask; == ZEND_ACC_FAKE_
//     CLOSURE value but a distinct call_info flag)
//   ZEND_EVAL_CODE: u8 = 4 (zend_compile.h:1068;
//     op_array->type assert in zend_jit_return; u8
//     because the type field is uint8_t)
//   ZEND_JIT_TRACE_STOP_RECURSIVE_RET: u8 = 2
//     (zend_jit_trace_stop enum order LOOP=0,
//     RECURSIVE_CALL=1, RECURSIVE_RET=2,
//     zend_jit_internal.h:261-264; u8 because
//     zend_jit_trace_rec.stop is uint8_t)
//   TRACE_FRAME_SHIFT_NUM_ARGS: u32 = 16
//     (zend_jit_internal.h:578;
//     TRACE_FRAME_NUM_ARGS(frame) is
//     ((int)(frame)->_info >> 16), :608-609)
//   TRACE_FRAME_MASK_NESTED: u32 = 0x0000_0001
//     (zend_jit_internal.h:582)
//   TRACE_FRAME_MASK_RETURN_VALUE_USED: u32 =
//     0x0000_0008 (zend_jit_internal.h:585)
//   TRACE_FRAME_MASK_RETURN_VALUE_UNUSED: u32 =
//     0x0000_0010 (zend_jit_internal.h:586)
//   TRACE_FRAME_MASK_UNKNOWN_RETURN: u32 =
//     0x0000_0040 (zend_jit_internal.h:588)
//   TRACE_FRAME_MASK_NO_NEED_RELEASE_THIS: u32 =
//     0x0000_0080 (zend_jit_internal.h:589)
//   TRACE_FRAME_MASK_ALWAYS_RELEASE_THIS: u32 =
//     0x0000_0400 (zend_jit_internal.h:592)
//     (the TRACE_FRAME_IS_*/NO_NEED_*/ALWAYS_* macros
//     at zend_jit_internal.h:610-631 are all
//     ((frame)->_info & MASK); inlined as such, the
//     same shape as the existing TRACE_FRAME_MASK_
//     LAST_SEND_BY_REF/VAL constants)
//   EX_RETURN_VALUE_OFFSET: usize = 16
//     (offsetof(zend_execute_data, return_value);
//     zend_compile.h:625-628: opline@0, call@8,
//     return_value@16, func@24 (existing
//     EX_FUNC_OFFSET), This@32 (existing
//     EX_THIS_OFFSET), prev_execute_data@48 (existing
//     EX_PREV_EXECUTE_DATA_OFFSET))
//   SIZEOF_ZEND_OBJECT: usize = 56
//     (sizeof(zend_object), zend_types.h:589-597;
//     already measured in the chunk-8 header note;
//     used as -sizeof(zend_object) for
//     ZEND_CLOSURE_OBJECT(EX(func)))
// Deferred helpers (only their addresses are taken
// as IR constants, never called at JIT-compile time
// here; loud abort stubs via jit_deferred_abort! or
// the real symbol, integrator's choice):
//   zend_free_compiled_variables
//     (zend_execute.h:508, ZEND_API real symbol;
//     ir_CALL_1 target in zend_jit_free_cvs)
//   zend_jit_leave_func_helper
//     (zend_jit_internal.h:233; zend_jit_helpers.c
//     body lands with the helpers chunk; ir_CALL /
//     ir_CALL_2 target in zend_jit_leave_func)
// No other externs. Import additions needed: none
// (_ir_if/_true/_false/_true_cold/_false_cold,
// _ir_end, _ir_end_list, _ir_merge_list,
// _ir_merge_set_op, _ir_guard, _ir_guard_not,
// _ir_ijmp is NOT used -- see the red-zone note
// below, _ir_load, _ir_store, _ir_call, _ir_call_1,
// _ir_call_2, _ir_tailcall, ir_const_u32 and
// IR_AND/IR_NE/IR_EQ/IR_U32/IR_ADDR/IR_VOID/
// IR_UNUSED/IR_FASTCALL_FUNC are already imported;
// ir_AND_U32 is binop(jit, IR_AND, IR_U32, ..),
// ir_NE/ir_EQ are cmpop, ir_LOAD_A/U32 is
// _ir_load(IR_ADDR/IR_U32), ir_STORE is _ir_store,
// ir_ADD_OFFSET is jit_add_offset, ir_CONST_ADDR is
// jit_const_addr (the deduping jit_CONST_ADDR
// redefinition at zend_jit_ir.c:94, per chunk 8
// convention), ir_CONST_FC_FUNC is jit_const_func
// with IR_FASTCALL_FUNC, ir_CONST_U32 is
// ir_const_u32, ir_IF/ir_IF_TRUE{,_cold}/
// ir_IF_FALSE{,_cold}/ir_END/ir_END_list (assigns
// back)/ir_MERGE_list/ir_MERGE_SET_OP/
// ir_MERGE_WITH/ir_GUARD/ir_GUARD_NOT/ir_CALL/
// ir_CALL_1/ir_CALL_2/ir_TAILCALL are the _ir_*/
// merge_with equivalents, jit_EG(field) is
// jit_eg(jit, EG_<FIELD>_OFFSET), jit_EX(field) is
// jit_ex(jit, EX_<FIELD>_OFFSET), jit_FP/IP are
// jit_fp/jit_ip, jit_STORE_FP/IP are
// jit_store_fp/jit_store_ip, jit_STUB_ADDR is
// jit_stub_addr, jit_CMP_IP is jit_cmp_ip,
// jit_ZVAL_PTR_DTOR/jit_OBJ_RELEASE/jit_Z_PTR/
// jit_GC_DELREF/jit_GC_ADDREF/jit_ZVAL_DTOR/
// jit_ZVAL_COPY/jit_ZVAL_COPY_CONST/jit_ZVAL_ADDR/
// jit_ZVAL_DEREF_ref/jit_if_Z_TYPE/
// jit_if_REFCOUNTED/jit_set_Z_TYPE_INFO/jit_EFREE
// are the module's jit_zval_ptr_dtor/
// jit_obj_release/jit_z_ptr/jit_gc_delref/
// jit_gc_addref/jit_zval_dtor/jit_zval_copy/
// jit_zval_copy_const/jit_zval_addr/
// jit_zval_deref_ref/jit_if_z_type/
// jit_if_refcounted/jit_set_z_type_info/jit_efree,
// ZEND_ADDR_MEM_ZVAL/ZEND_ADDR_REF_ZVAL are
// zend_addr_mem_zval/zend_addr_ref_zval,
// EX_NUM_TO_VAR is ex_num_to_var, RC_MAY_BE_1/N are
// rc_may_be_1/rc_may_be_n).
// View gaps (no field invented; raw offset reads,
// func_type/func_fn_flags style): the
// zend_op_array view has no type/function_name/
// num_args/scope members, so op_array->type is read
// at FUNC_TYPE_OFFSET (u8), ->function_name at
// FUNC_FUNCTION_NAME_OFFSET, ->num_args at
// OP_ARRAY_NUM_ARGS_OFFSET, ->fn_flags via the
// existing op_array_fn_flags accessor and ->scope
// via the existing op_array_scope accessor; the
// zend_jit_trace_rec view is opaque [u64; 4] (32
// bytes, twice the real sizeof 16), so trace->op /
// trace->stop go through the existing trace_op /
// trace_stop accessors, trace->opline is read raw
// at TRACE_REC_OPLINE_OFFSET, and trace++ is a
// 16-byte stride on a byte pointer
// (TRACE_REC_SIZE), never trace.add(1), exactly as
// in zend_jit_needs_call_chain.
// ZEND_OBSERVER_ENABLED (zend_observer.h:47) is
// (zend_observer_fcall_op_array_extension != -1),
// read inline; that extern static already exists in
// the module (chunk 5). RT_CONSTANT(opline,
// opline->op1) is inlined opline-relative
// (non-abs const addr, same shape as chunks 5-8).
// sizeof(zend_op) is size_of::<zend_op>() (32,
// measured view), sizeof(zend_reference) is the
// existing SIZEOF_ZEND_REFERENCE and
// offsetof(zend_reference, val) the existing
// ZEND_REFERENCE_VAL_OFFSET.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention
// (const/func/stub arguments materialised before
// the left-hand load/lval argument, ir_CALL_2
// materialises IP then FP then the func constant,
// ir_STORE materialises its value before its
// destination address), as in chunks 3-8.
// Open points / preserved upstream quirks:
//   - zend_jit_leave_func's three exception guards
//     use jit_EG(exception) (plain ir_CONST_ADDR of
//     &EG(exception), i.e. jit_eg + EG_EXCEPTION_
//     OFFSET through the addr_hash dedup), NOT
//     jit_EG_exception (the ir_unique_const_addr
//     cached form used by zend_jit_check_exception
//     and friends). Preserved verbatim; the two
//     forms yield different ir_refs for the same
//     address upstream too.
//   - ZEND_VM_KIND == ZEND_VM_KIND_HYBRID and
//     GCC_GLOBAL_REGS == 1 in this build, so the
//     may_be_top_frame guard block emits nothing
//     (the hybrid #if 0 form) and the final leave
//     is zend_jit_tailcall_handler; the non-hybrid /
//     non-global-regs / vm_leave alternatives are
//     kept as runtime branches on the constants,
//     exactly as in zend_jit_tailcall_handler.
//   - ZEND_VM_HYBRID_JIT_RED_ZONE_SIZE is defined
//     (48, zend_vm_opcodes.h:53) in this build, so
//     the recursive-ret escape is
//     ir_TAILCALL(IR_VOID, ir_LOAD_A(jit_IP(jit)));
//     the #else ir_IJMP(jit_stub_trace_escape) form
//     is kept as a comment only.
//   - next_opline is initialised from trace->opline
//     before the INIT_CALL skip loop and then
//     unconditionally overwritten from the advanced
//     trace; the dead first assignment is preserved
//     verbatim (unused_assignments warning).
//   - The comment above the $this release reads
//     "OBJ_RELEASE(execute_data->This))" with a
//     stray closing paren upstream; preserved.
//   - zend_jit_return's refcounted-mask test is
//     written with mask arithmetic
//     ((MAY_BE_UNDEF|MAY_BE_ANY|MAY_BE_REF) -
//     (MAY_BE_OBJECT|MAY_BE_RESOURCE)) upstream;
//     kept as arithmetic, not rewritten to a mask
//     literal.
//   - zend_jit_return's final else branch (IS_VAR)
//     has no explicit op1_type test upstream; any
//     non-CONST/TMP_VAR/CV type falls into it.
//     Preserved.

pub unsafe fn zend_jit_leave_frame(jit: *mut zend_jit_ctx) -> c_int {
    // JIT: EG(current_execute_data) = EX(prev_execute_data);
    // ir_STORE(jit_EG(..), ir_LOAD_A(jit_EX(..)))
    // right-to-left.
    let ex_prev = jit_ex(jit, EX_PREV_EXECUTE_DATA_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_prev);
    let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
    _ir_store(jctx(jit), eg, val);
    1
}

pub unsafe fn zend_jit_free_cvs(jit: *mut zend_jit_ctx) -> c_int {
    // JIT: EG(current_execute_data) = EX(prev_execute_data);
    // ir_STORE(jit_EG(..), ir_LOAD_A(jit_EX(..)))
    // right-to-left.
    let ex_prev = jit_ex(jit, EX_PREV_EXECUTE_DATA_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_prev);
    let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
    _ir_store(jctx(jit), eg, val);

    // JIT: zend_free_compiled_variables(execute_data);
    // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(..),
    //   jit_FP(jit)) right-to-left.
    let fp = jit_fp(jit);
    let func = jit_const_func(
        jit,
        zend_free_compiled_variables as usize,
        IR_FASTCALL_FUNC,
    );
    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, fp);
    1
}

pub unsafe fn zend_jit_free_cv(
    jit: *mut zend_jit_ctx,
    info: u32,
    var: u32,
) -> c_int {
    if info
        & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
        != 0
    {
        let var_addr = zend_addr_mem_zval(
            ZREG_FP as i32,
            ex_num_to_var(var as c_int) as usize,
        );

        jit_zval_ptr_dtor(jit, var_addr, info, true, ::core::ptr::null());
    }
    1
}

pub unsafe fn zend_jit_free_op(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    info: u32,
    var_offset: u32,
) -> c_int {
    if info
        & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
        != 0
    {
        jit_zval_ptr_dtor(
            jit,
            zend_addr_mem_zval(ZREG_FP as i32, var_offset as usize),
            info,
            false,
            opline,
        );
    }
    1
}

pub unsafe fn zend_jit_leave_func(
    jit: *mut zend_jit_ctx,
    op_array: *const zend_op_array,
    opline: *const zend_op,
    op1_info: u32,
    mut left_frame: bool,
    mut trace: *mut zend_jit_trace_rec,
    trace_info: *mut zend_jit_trace_info,
    indirect_var_access: c_int,
    mut may_throw: c_int,
) -> c_int {
    // op_array->fn_flags / ->function_name /
    // ->num_args / ->scope raw reads at the measured
    // offsets (the view has no such members).
    let fn_flags = op_array_fn_flags(op_array);
    let function_name = *((op_array as *const u8).add(FUNC_FUNCTION_NAME_OFFSET)
        as *const *const c_void);
    let num_args =
        *((op_array as *const u8).add(OP_ARRAY_NUM_ARGS_OFFSET) as *const u32);
    // TRACE_FRAME_IS_NESTED(JIT_G(current_frame)) is
    // (current_frame->_info & TRACE_FRAME_MASK_NESTED).
    let may_be_top_frame = jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
        || jit_globals.current_frame.is_null()
        || (*jit_globals.current_frame)._info & TRACE_FRAME_MASK_NESTED == 0;
    // TRACE_FRAME_NUM_ARGS(frame) is
    // ((int)(frame)->_info >> TRACE_FRAME_SHIFT_NUM_ARGS).
    let may_need_call_helper = indirect_var_access != 0 || /* may have symbol table */
        function_name.is_null() || /* may have symbol table */
        may_be_top_frame ||
        fn_flags & ZEND_ACC_VARIADIC != 0 || /* may have extra named args */
        jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE ||
        jit_globals.current_frame.is_null() ||
        ((*jit_globals.current_frame)._info as c_int) >> TRACE_FRAME_SHIFT_NUM_ARGS == -1 || /* unknown number of args */
        (((*jit_globals.current_frame)._info as c_int) >> TRACE_FRAME_SHIFT_NUM_ARGS) as u32 > num_args; /* extra args */
    // TRACE_FRAME_NO_NEED_RELEASE_THIS(frame) is
    // (frame->_info & TRACE_FRAME_MASK_NO_NEED_RELEASE_THIS).
    let may_need_release_this = fn_flags & ZEND_ACC_CLOSURE == 0
        && !op_array_scope(op_array).is_null()
        && fn_flags & ZEND_ACC_STATIC == 0
        && (jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
            || jit_globals.current_frame.is_null()
            || (*jit_globals.current_frame)._info
                & TRACE_FRAME_MASK_NO_NEED_RELEASE_THIS
                == 0);
    let mut call_info: ir_ref = IR_UNUSED;
    let mut ref_: ir_ref = IR_UNUSED;
    let mut cold_path: ir_ref = IR_UNUSED;

    if may_need_call_helper {
        if !left_frame {
            left_frame = true;
            if zend_jit_leave_frame(jit) == 0 {
                return 0;
            }
        }
        /* ZEND_CALL_FAKE_CLOSURE handled on slow path to eliminate check for ZEND_CALL_CLOSURE on fast path */
        // call_info = ir_LOAD_U32(jit_EX(This.u1.type_info));
        let ex_this_type_info = jit_ex(jit, EX_THIS_TYPE_INFO_OFFSET);
        call_info = _ir_load(jctx(jit), IR_U32 as ir_type, ex_this_type_info);
        // ref = ir_AND_U32(call_info, ir_CONST_U32(..))
        // right-to-left.
        let c = ir_const_u32(
            jctx(jit),
            ZEND_CALL_TOP
                | ZEND_CALL_HAS_SYMBOL_TABLE
                | ZEND_CALL_FREE_EXTRA_ARGS
                | ZEND_CALL_ALLOCATED
                | ZEND_CALL_HAS_EXTRA_NAMED_PARAMS
                | ZEND_CALL_FAKE_CLOSURE,
        );
        ref_ = binop(jit, IR_AND, IR_U32, call_info, c);
        if !trace.is_null() && trace_op(trace) != ZEND_JIT_TRACE_END {
            let if_slow = _ir_if(jctx(jit), ref_);

            _ir_if_true_cold(jctx(jit), if_slow);
            if GCC_GLOBAL_REGS == 0 {
                // ref = ir_CALL_2(IR_ADDR,
                //   ir_CONST_FC_FUNC(zend_jit_leave_func_helper),
                //   jit_FP(jit), jit_IP(jit)) right-to-left.
                let ip = jit_ip(jit);
                let fp = jit_fp(jit);
                let func = jit_const_func(
                    jit,
                    zend_jit_leave_func_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, fp, ip);
            } else {
                // ir_CALL(IR_VOID,
                //   ir_CONST_FC_FUNC(zend_jit_leave_func_helper))
                let func = jit_const_func(
                    jit,
                    zend_jit_leave_func_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call(jctx(jit), IR_VOID as ir_type, func);
            }

            if may_be_top_frame {
                // TODO: try to avoid this check ???
                if ZEND_VM_KIND == ZEND_VM_KIND_HYBRID {
                    // #if 0
                    /* this check should be handled by the following OPLINE guard */
                    // |        cmp IP, zend_jit_halt_op
                    // |        je ->trace_halt
                    // #endif
                } else if GCC_GLOBAL_REGS != 0 {
                    // ir_GUARD(jit_IP(jit),
                    //   jit_STUB_ADDR(jit, jit_stub_trace_halt))
                    // right-to-left.
                    let stub =
                        jit_stub_addr(jit, jit_stub_id::jit_stub_trace_halt);
                    let ip = jit_ip(jit);
                    _ir_guard(jctx(jit), ip, stub);
                } else {
                    // ir_GUARD(ir_NE(ref,
                    //   ir_CONST_ADDR(ZEND_VM_ENTER_BIT)),
                    //   jit_STUB_ADDR(jit, jit_stub_trace_halt))
                    // right-to-left.
                    let stub =
                        jit_stub_addr(jit, jit_stub_id::jit_stub_trace_halt);
                    let bit = jit_const_addr(jit, ZEND_VM_ENTER_BIT);
                    let cond = cmpop(jit, IR_NE, ref_, bit);
                    _ir_guard(jctx(jit), cond, stub);
                    jit_store_ip(jit, ref_);
                }
            }

            if GCC_GLOBAL_REGS == 0 {
                // execute_data = EG(current_execute_data)
                // jit_STORE_FP(jit,
                //   ir_LOAD_A(jit_EG(current_execute_data)))
                let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
                jit_store_fp(jit, val);
            }
            cold_path = _ir_end(jctx(jit));
            _ir_if_false(jctx(jit), if_slow);
        } else {
            // ir_GUARD_NOT(ref, jit_STUB_ADDR(jit,
            //   jit_stub_leave_function_handler))
            // right-to-left.
            let stub =
                jit_stub_addr(jit, jit_stub_id::jit_stub_leave_function_handler);
            _ir_guard_not(jctx(jit), ref_, stub);
        }
    }

    if fn_flags & (ZEND_ACC_CLOSURE | ZEND_ACC_FAKE_CLOSURE) == ZEND_ACC_CLOSURE {
        if !left_frame {
            left_frame = true;
            if zend_jit_leave_frame(jit) == 0 {
                return 0;
            }
        }
        // JIT: OBJ_RELEASE(ZEND_CLOSURE_OBJECT(EX(func)));
        // jit_OBJ_RELEASE(jit, ir_ADD_OFFSET(
        //   ir_LOAD_A(jit_EX(func)),
        //   -sizeof(zend_object)))
        let ex_func = jit_ex(jit, EX_FUNC_OFFSET);
        let func = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_func);
        let obj = jit_add_offset(jit, func, 0usize.wrapping_sub(SIZEOF_ZEND_OBJECT));
        jit_obj_release(jit, obj);
    } else if may_need_release_this {
        let mut fast_path: ir_ref = IR_UNUSED;

        if !left_frame {
            left_frame = true;
            if zend_jit_leave_frame(jit) == 0 {
                return 0;
            }
        }
        // TRACE_FRAME_ALWAYS_RELEASE_THIS(frame) is
        // (frame->_info & TRACE_FRAME_MASK_ALWAYS_RELEASE_THIS).
        if jit_globals.current_frame.is_null()
            || (*jit_globals.current_frame)._info
                & TRACE_FRAME_MASK_ALWAYS_RELEASE_THIS
                == 0
        {
            // JIT: if (call_info & ZEND_CALL_RELEASE_THIS)
            if call_info == IR_UNUSED {
                // call_info =
                //   ir_LOAD_U32(jit_EX(This.u1.type_info));
                let ex_this_type_info = jit_ex(jit, EX_THIS_TYPE_INFO_OFFSET);
                call_info =
                    _ir_load(jctx(jit), IR_U32 as ir_type, ex_this_type_info);
            }
            // if_release = ir_IF(ir_AND_U32(call_info,
            //   ir_CONST_U32(ZEND_CALL_RELEASE_THIS)))
            // right-to-left.
            let c = ir_const_u32(jctx(jit), ZEND_CALL_RELEASE_THIS);
            let cond = binop(jit, IR_AND, IR_U32, call_info, c);
            let if_release = _ir_if(jctx(jit), cond);
            _ir_if_false(jctx(jit), if_release);
            fast_path = _ir_end(jctx(jit));
            _ir_if_true(jctx(jit), if_release);
        }
        // JIT: OBJ_RELEASE(execute_data->This))
        // jit_OBJ_RELEASE(jit,
        //   ir_LOAD_A(jit_EX(This.value.obj)))
        let ex_this = jit_ex(jit, EX_THIS_OFFSET);
        let obj = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_this);
        jit_obj_release(jit, obj);
        if fast_path != IR_UNUSED {
            // ir_MERGE_WITH(fast_path)
            merge_with(jit, fast_path);
        }
        // TODO: avoid EG(excption) check for $this->foo() calls
        may_throw = 1;
    }

    // JIT: EG(vm_stack_top) = (zval*)execute_data
    // ir_STORE(jit_EG(vm_stack_top), jit_FP(jit))
    // right-to-left.
    let fp = jit_fp(jit);
    let eg = jit_eg(jit, EG_VM_STACK_TOP_OFFSET);
    _ir_store(jctx(jit), eg, fp);

    // JITL execute_data = EX(prev_execute_data)
    // jit_STORE_FP(jit,
    //   ir_LOAD_A(jit_EX(prev_execute_data)))
    let ex_prev = jit_ex(jit, EX_PREV_EXECUTE_DATA_OFFSET);
    let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_prev);
    jit_store_fp(jit, val);

    if !left_frame {
        // JIT: EG(current_execute_data) = execute_data
        // ir_STORE(jit_EG(current_execute_data),
        //   jit_FP(jit)) right-to-left.
        let fp = jit_fp(jit);
        let eg = jit_eg(jit, EG_CURRENT_EXECUTE_DATA_OFFSET);
        _ir_store(jctx(jit), eg, fp);
    }

    if !trace.is_null() {
        // TRACE_FRAME_IS_UNKNOWN_RETURN(frame) is
        // (frame->_info & TRACE_FRAME_MASK_UNKNOWN_RETURN).
        if trace_op(trace) != ZEND_JIT_TRACE_END
            && !jit_globals.current_frame.is_null()
            && (*jit_globals.current_frame)._info
                & TRACE_FRAME_MASK_UNKNOWN_RETURN
                == 0
        {
            zend_jit_reset_last_valid_opline(jit);
        } else {
            /* We add extra RLOAD and RSTORE to make fusion for persistent register
             *     mov (%FP), %IP
             *     add $0x1c, %IP
             * The naive (commented) code leads to extra register allocation and move.
             *     mov (%FP), %tmp
             *     add $0x1c, %tmp
             *     mov %tmp, %FP
             */
            // #if 0
            // jit_STORE_IP(jit, ir_ADD_OFFSET(
            //   ir_LOAD_A(jit_EX(opline)),
            //   sizeof(zend_op)));
            // #else
            // jit_STORE_IP(jit,
            //   ir_LOAD_A(jit_EX(opline)));
            let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
            let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
            jit_store_ip(jit, val);
            // jit_STORE_IP(jit, ir_ADD_OFFSET(
            //   jit_IP(jit), sizeof(zend_op)));
            let ip = jit_ip(jit);
            let val = jit_add_offset(jit, ip, ::core::mem::size_of::<zend_op>());
            jit_store_ip(jit, val);
            // #endif
        }

        if cold_path != IR_UNUSED {
            // ir_MERGE_WITH(cold_path)
            merge_with(jit, cold_path);
        }

        if trace_op(trace) == ZEND_JIT_TRACE_BACK
            && (jit_globals.current_frame.is_null()
                || (*jit_globals.current_frame)._info
                    & TRACE_FRAME_MASK_UNKNOWN_RETURN
                    != 0)
        {
            // const zend_op *next_opline = trace->opline;
            let mut next_opline: *const zend_op =
                *((trace as *const u8).add(TRACE_REC_OPLINE_OFFSET)
                    as *const *const zend_op);

            if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                && op1_info & MAY_BE_RC1 != 0
                && op1_info
                    & (MAY_BE_OBJECT
                        | MAY_BE_RESOURCE
                        | MAY_BE_ARRAY_OF_OBJECT
                        | MAY_BE_ARRAY_OF_RESOURCE
                        | MAY_BE_ARRAY_OF_ARRAY)
                    != 0
            {
                /* exception might be thrown during destruction of unused return value */
                // JIT: if (EG(exception))
                // ir_GUARD_NOT(ir_LOAD_A(jit_EG(exception)),
                //   jit_STUB_ADDR(jit, jit_stub_leave_throw))
                // right-to-left. NOTE: jit_EG(exception),
                // not jit_EG_exception (see header).
                let stub =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_leave_throw);
                let eg = jit_eg(jit, EG_EXCEPTION_OFFSET);
                let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
                _ir_guard_not(jctx(jit), val, stub);
            }
            // do { trace++; } while
            //   (trace->op == ZEND_JIT_TRACE_INIT_CALL);
            // (16-byte stride, see header.)
            loop {
                trace = (trace as *mut u8).add(TRACE_REC_SIZE)
                    as *mut zend_jit_trace_rec;
                if trace_op(trace) != ZEND_JIT_TRACE_INIT_CALL {
                    break;
                }
            }
            debug_assert!(
                trace_op(trace) == ZEND_JIT_TRACE_VM
                    || trace_op(trace) == ZEND_JIT_TRACE_END
            );
            next_opline = *((trace as *const u8).add(TRACE_REC_OPLINE_OFFSET)
                as *const *const zend_op);
            debug_assert!(!next_opline.is_null());

            if trace_op(trace) == ZEND_JIT_TRACE_END
                && trace_stop(trace)
                    == zend_jit_trace_stop::ZEND_JIT_TRACE_STOP_RECURSIVE_RET as u8
            {
                (*trace_info).flags |= ZEND_JIT_TRACE_LOOP;

                // ir_ref if_eq = ir_IF(jit_CMP_IP(jit,
                //   IR_EQ, next_opline));
                let cond = jit_cmp_ip(jit, IR_EQ, next_opline);
                let if_eq = _ir_if(jctx(jit), cond);

                _ir_if_true(jctx(jit), if_eq);
                debug_assert!((*jit).trace_loop_ref != IR_UNUSED);
                debug_assert!(
                    (*(*jit).ctx.ir_base.add((*jit).trace_loop_ref as usize)).op2
                        == IR_UNUSED
                );
                // ir_MERGE_SET_OP(jit->trace_loop_ref, 2,
                //   ir_END()) right-to-left.
                let end = _ir_end(jctx(jit));
                _ir_merge_set_op(jctx(jit), (*jit).trace_loop_ref, 2, end);
                _ir_if_false(jctx(jit), if_eq);

                // #ifdef ZEND_VM_HYBRID_JIT_RED_ZONE_SIZE
                // (defined in this build, see header)
                // ir_TAILCALL(IR_VOID,
                //   ir_LOAD_A(jit_IP(jit)));
                let ip = jit_ip(jit);
                let target = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
                _ir_tailcall(jctx(jit), IR_VOID as ir_type, target);
                // #else
                // ir_IJMP(jit_STUB_ADDR(jit,
                //   jit_stub_trace_escape));
                // #endif
            } else {
                // ir_GUARD(jit_CMP_IP(jit, IR_EQ,
                //   next_opline), jit_STUB_ADDR(jit,
                //   jit_stub_trace_escape)) right-to-left.
                let stub =
                    jit_stub_addr(jit, jit_stub_id::jit_stub_trace_escape);
                let cond = jit_cmp_ip(jit, IR_EQ, next_opline);
                _ir_guard(jctx(jit), cond, stub);
            }

            // zend_jit_set_last_valid_opline(jit,
            //   trace->opline);
            let trace_opline = *((trace as *const u8)
                .add(TRACE_REC_OPLINE_OFFSET)
                as *const *const zend_op);
            zend_jit_set_last_valid_opline(jit, trace_opline);

            return 1;
        } else if may_throw != 0
            || (((*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                && op1_info & MAY_BE_RC1 != 0
                && op1_info
                    & (MAY_BE_OBJECT
                        | MAY_BE_RESOURCE
                        | MAY_BE_ARRAY_OF_OBJECT
                        | MAY_BE_ARRAY_OF_RESOURCE
                        | MAY_BE_ARRAY_OF_ARRAY)
                    != 0)
                // TRACE_FRAME_IS_RETURN_VALUE_UNUSED(frame)
                // is (frame->_info &
                // TRACE_FRAME_MASK_RETURN_VALUE_UNUSED).
                && (jit_globals.current_frame.is_null()
                    || (*jit_globals.current_frame)._info
                        & TRACE_FRAME_MASK_RETURN_VALUE_UNUSED
                        != 0))
        {
            // JIT: if (EG(exception))
            // ir_GUARD_NOT(ir_LOAD_A(jit_EG(exception)),
            //   jit_STUB_ADDR(jit, jit_stub_leave_throw))
            // right-to-left. NOTE: jit_EG(exception),
            // not jit_EG_exception (see header).
            let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_leave_throw);
            let eg = jit_eg(jit, EG_EXCEPTION_OFFSET);
            let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
            _ir_guard_not(jctx(jit), val, stub);
        }

        return 1;
    } else {
        // JIT: if (EG(exception))
        // ir_GUARD_NOT(ir_LOAD_A(jit_EG(exception)),
        //   jit_STUB_ADDR(jit, jit_stub_leave_throw))
        // right-to-left. NOTE: jit_EG(exception),
        // not jit_EG_exception (see header).
        let stub = jit_stub_addr(jit, jit_stub_id::jit_stub_leave_throw);
        let eg = jit_eg(jit, EG_EXCEPTION_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, eg);
        _ir_guard_not(jctx(jit), val, stub);
        // JIT: opline = EX(opline) + 1
        // jit_STORE_IP(jit,
        //   ir_LOAD_A(jit_EX(opline)));
        let ex_opline = jit_ex(jit, EX_OPLINE_OFFSET);
        let val = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_opline);
        jit_store_ip(jit, val);
        // jit_STORE_IP(jit, ir_ADD_OFFSET(
        //   jit_IP(jit), sizeof(zend_op)));
        let ip = jit_ip(jit);
        let val = jit_add_offset(jit, ip, ::core::mem::size_of::<zend_op>());
        jit_store_ip(jit, val);
    }

    if GCC_GLOBAL_REGS != 0 || ZEND_VM_KIND == ZEND_VM_KIND_TAILCALL {
        // zend_jit_tailcall_handler(jit,
        //   ir_LOAD_A(jit_IP(jit)))
        let ip = jit_ip(jit);
        let handler = _ir_load(jctx(jit), IR_ADDR as ir_type, ip);
        zend_jit_tailcall_handler(jit, handler);
    } else {
        zend_jit_vm_leave(jit, jit_ip(jit));
    }

    (*jit).b = -1;

    1
}

pub unsafe fn zend_jit_common_return(jit: *mut zend_jit_ctx) {
    debug_assert!((*jit).return_inputs != IR_UNUSED);
    // ir_MERGE_list(jit->return_inputs);
    _ir_merge_list(jctx(jit), (*jit).return_inputs);
}

pub unsafe fn zend_jit_return(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op_array: *const zend_op_array,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
) -> c_int {
    let ret_addr: zend_jit_addr;
    let mut return_value_used: i8 = -1;
    let mut return_value: ir_ref = IR_UNUSED;
    let mut ref_: ir_ref = IR_UNUSED;
    let mut refcount: ir_ref = IR_UNUSED;
    let mut if_return_value_used: ir_ref = IR_UNUSED;

    // op_array->type / ->function_name raw reads at
    // the measured offsets (the view has no such
    // members).
    debug_assert!(
        *((op_array as *const u8).add(FUNC_TYPE_OFFSET)) != ZEND_EVAL_CODE
            && !(*((op_array as *const u8).add(FUNC_FUNCTION_NAME_OFFSET)
                as *const *const c_void))
                .is_null()
    );
    debug_assert!(op1_info & MAY_BE_UNDEF == 0);

    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
        (*jit).return_inputs = IR_UNUSED;
        if !jit_globals.current_frame.is_null() {
            // TRACE_FRAME_IS_RETURN_VALUE_USED/UNUSED(frame)
            // are (frame->_info & TRACE_FRAME_MASK_
            // RETURN_VALUE_USED/UNUSED).
            if (*jit_globals.current_frame)._info
                & TRACE_FRAME_MASK_RETURN_VALUE_USED
                != 0
            {
                return_value_used = 1;
            } else if (*jit_globals.current_frame)._info
                & TRACE_FRAME_MASK_RETURN_VALUE_UNUSED
                != 0
            {
                return_value_used = 0;
            } else {
                return_value_used = -1;
            }
        }
    }

    // ZEND_OBSERVER_ENABLED is
    // (zend_observer_fcall_op_array_extension != -1).
    if zend_observer_fcall_op_array_extension != -1 {
        if z_mode(op1_addr) == IS_REG {
            let dst = zend_addr_mem_zval(
                ZREG_FP as i32,
                (*opline).op1.var as usize,
            );

            if zend_jit_spill_store_inv(jit, op1_addr, dst, op1_info) == 0 {
                return 0;
            }
            op1_addr = dst;
        }
        // jit_observer_fcall_end(jit, jit_FP(jit),
        //   jit_ZVAL_ADDR(jit, op1_addr))
        // right-to-left.
        let res_ref = jit_zval_addr(jit, op1_addr);
        let fp = jit_fp(jit);
        jit_observer_fcall_end(jit, fp, res_ref);
    }

    // JIT: if (!EX(return_value))
    // return_value = ir_LOAD_A(jit_EX(return_value));
    let ex_return_value = jit_ex(jit, EX_RETURN_VALUE_OFFSET);
    return_value = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_return_value);
    ret_addr = zend_addr_ref_zval(return_value);
    if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
        && op1_info
            & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
            != 0
    {
        if return_value_used == -1 {
            if_return_value_used = _ir_if(jctx(jit), return_value);
            _ir_if_false_cold(jctx(jit), if_return_value_used);
        }
        if return_value_used != 1 {
            if op1_info
                & ((MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF)
                    - (MAY_BE_OBJECT | MAY_BE_RESOURCE))
                != 0
            {
                let if_refcounted = jit_if_refcounted(jit, op1_addr);
                _ir_if_false(jctx(jit), if_refcounted);
                // ir_END_list(jit->return_inputs);
                (*jit).return_inputs =
                    _ir_end_list(jctx(jit), (*jit).return_inputs);
                _ir_if_true(jctx(jit), if_refcounted);
            }
            ref_ = jit_z_ptr(jit, op1_addr);
            refcount = jit_gc_delref(jit, ref_);

            // RC_MAY_BE_1(op1_info) / RC_MAY_BE_N(op1_info)
            if rc_may_be_1(op1_info) {
                if rc_may_be_n(op1_info) {
                    let if_non_zero = _ir_if(jctx(jit), refcount);
                    _ir_if_true(jctx(jit), if_non_zero);
                    // ir_END_list(jit->return_inputs);
                    (*jit).return_inputs =
                        _ir_end_list(jctx(jit), (*jit).return_inputs);
                    _ir_if_false(jctx(jit), if_non_zero);
                }
                jit_zval_dtor(jit, ref_, op1_info, opline);
            }
            if return_value_used == -1 {
                // ir_END_list(jit->return_inputs);
                (*jit).return_inputs =
                    _ir_end_list(jctx(jit), (*jit).return_inputs);
            }
        }
    } else if return_value_used == -1 {
        if_return_value_used = _ir_if(jctx(jit), return_value);
        _ir_if_false_cold(jctx(jit), if_return_value_used);
        // ir_END_list(jit->return_inputs);
        (*jit).return_inputs = _ir_end_list(jctx(jit), (*jit).return_inputs);
    }

    if if_return_value_used != IR_UNUSED {
        _ir_if_true(jctx(jit), if_return_value_used);
    }

    if return_value_used == 0 {
        if (*jit).return_inputs != IR_UNUSED {
            debug_assert!(jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE);
            // ir_END_list(jit->return_inputs);
            (*jit).return_inputs =
                _ir_end_list(jctx(jit), (*jit).return_inputs);
            // ir_MERGE_list(jit->return_inputs);
            _ir_merge_list(jctx(jit), (*jit).return_inputs);
            (*jit).return_inputs = IR_UNUSED;
        }
        return 1;
    }

    if (*opline).op1_type == IS_CONST {
        // zval *zv = RT_CONSTANT(opline, opline->op1);
        // (RT_CONSTANT is opline-relative.)
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *mut zval;

        jit_zval_copy_const(jit, ret_addr, MAY_BE_ANY, MAY_BE_ANY, zv, true);
    } else if (*opline).op1_type == IS_TMP_VAR {
        jit_zval_copy(jit, ret_addr, MAY_BE_ANY, op1_addr, op1_info, false);
    } else if (*opline).op1_type == IS_CV {
        if op1_info & MAY_BE_REF != 0 {
            ref_ = jit_zval_addr(jit, op1_addr);
            ref_ = jit_zval_deref_ref(jit, ref_);
            op1_addr = zend_addr_ref_zval(ref_);
        }

        if op1_info
            & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
            != 0
        {
            // op_array->function_name raw read (see
            // header).
            if jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE
                || op1_info & (MAY_BE_REF | MAY_BE_OBJECT) != 0
                || (*((op_array as *const u8).add(FUNC_FUNCTION_NAME_OFFSET)
                    as *const *const c_void))
                    .is_null()
            {
                jit_zval_copy(
                    jit, ret_addr, MAY_BE_ANY, op1_addr, op1_info, true,
                );
            } else if return_value_used != 1 {
                jit_zval_copy(
                    jit, ret_addr, MAY_BE_ANY, op1_addr, op1_info, false,
                );
                // JIT: if (EXPECTED(!(EX_CALL_INFO() & ZEND_CALL_CODE))) ZVAL_NULL(retval_ptr);
                jit_set_z_type_info(jit, op1_addr, IS_NULL as u32);
            } else {
                jit_zval_copy(
                    jit, ret_addr, MAY_BE_ANY, op1_addr, op1_info, false,
                );
            }
        } else {
            jit_zval_copy(jit, ret_addr, MAY_BE_ANY, op1_addr, op1_info, false);
        }
    } else {
        if op1_info & MAY_BE_REF != 0 {
            let mut ref2: ir_ref;
            let ref_addr: zend_jit_addr;

            let if_ref = jit_if_z_type(jit, op1_addr, IS_REFERENCE);
            _ir_if_true_cold(jctx(jit), if_ref);

            // JIT: zend_refcounted *ref = Z_COUNTED_P(retval_ptr)
            ref_ = jit_z_ptr(jit, op1_addr);

            // JIT: ZVAL_COPY_VALUE(return_value, &ref->value)
            // ref2 = ir_ADD_OFFSET(ref,
            //   offsetof(zend_reference, val));
            ref2 = jit_add_offset(jit, ref_, ZEND_REFERENCE_VAL_OFFSET);
            ref_addr = zend_addr_ref_zval(ref2);
            jit_zval_copy(jit, ret_addr, MAY_BE_ANY, ref_addr, op1_info, false);
            ref2 = jit_gc_delref(jit, ref_);
            let if_non_zero = _ir_if(jctx(jit), ref2);
            _ir_if_true(jctx(jit), if_non_zero);

            // JIT: if (IS_REFCOUNTED())
            let if_refcounted = jit_if_refcounted(jit, ret_addr);
            _ir_if_false(jctx(jit), if_refcounted);
            // ir_END_list(jit->return_inputs);
            (*jit).return_inputs =
                _ir_end_list(jctx(jit), (*jit).return_inputs);
            _ir_if_true(jctx(jit), if_refcounted);

            // JIT: ADDREF
            ref2 = jit_z_ptr(jit, ret_addr);
            jit_gc_addref(jit, ref2);
            // ir_END_list(jit->return_inputs);
            (*jit).return_inputs =
                _ir_end_list(jctx(jit), (*jit).return_inputs);

            _ir_if_false(jctx(jit), if_non_zero);

            // jit_EFREE(jit, ref, sizeof(zend_reference),
            //   op_array, opline);
            let _ = jit_efree(jit, ref_, SIZEOF_ZEND_REFERENCE, op_array, opline);
            // ir_END_list(jit->return_inputs);
            (*jit).return_inputs =
                _ir_end_list(jctx(jit), (*jit).return_inputs);

            _ir_if_false(jctx(jit), if_ref);
        }
        jit_zval_copy(jit, ret_addr, MAY_BE_ANY, op1_addr, op1_info, false);
    }

    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE {
        if (*jit).return_inputs != IR_UNUSED {
            // ir_END_list(jit->return_inputs);
            (*jit).return_inputs =
                _ir_end_list(jctx(jit), (*jit).return_inputs);
            // ir_MERGE_list(jit->return_inputs);
            _ir_merge_list(jctx(jit), (*jit).return_inputs);
            (*jit).return_inputs = IR_UNUSED;
        }
    } else {
        // ir_END_list(jit->return_inputs);
        (*jit).return_inputs = _ir_end_list(jctx(jit), (*jit).return_inputs);
        (*jit).b = -1;
    }

    1
}


// ---- Round 590 (JIT zend_jit_ir chunk 10):
// ---- zend_jit_ir.c:11498-12581 translated
// ---- (zend_jit_bind_global, zend_jit_free,
// ---- zend_jit_echo, zend_jit_strlen,
// ---- zend_jit_count, zend_jit_in_array,
// ---- zend_jit_rope, zend_jit_zval_copy_deref_reg,
// ---- zend_jit_zval_copy_deref,
// ---- zend_jit_fetch_dimension_address_inner).
// ---- JIT still degraded-disabled, no fake enable.
// ---- Deferred loud abort stubs (bodies land with
// ---- zend_jit_helpers.c / zend_jit_vm_helpers.c;
// ---- only their addresses are taken as IR
// ---- constants): zend_jit_fetch_global_helper,
// ---- zend_jit_rope_end,
// ---- zend_jit_undefined_long_key_ex,
// ---- zend_jit_hash_index_lookup_rw,
// ---- zend_jit_hash_index_lookup_rw_no_packed,
// ---- zend_jit_symtable_find,
// ---- zend_jit_symtable_lookup_rw,
// ---- zend_jit_symtable_lookup_w,
// ---- zend_jit_hash_lookup_rw,
// ---- zend_jit_fetch_dim_r_helper,
// ---- zend_jit_fetch_dim_isset_helper,
// ---- zend_jit_fetch_dim_is_helper,
// ---- zend_jit_fetch_dim_rw_helper,
// ---- zend_jit_fetch_dim_w_helper,
// ---- zend_jit_assign_dim_fetch_w_helper.
// ---- Real externs: zend_write (function-pointer
// ---- variable, zend.h:343; ir_CONST_FUNC bakes in
// ---- its current value), zend_hash_find (already
// ---- declared in chunk 8), zend_hash_find_known_hash,
// ---- zend_hash_lookup, zend_hash_index_find,
// ---- _zend_hash_index_find,
// ---- zend_hash_iterator_del. zend_hash_num_elements
// ---- is a static inline upstream (zend_hash.h:
// ---- 336-338, ht->nNumOfElements), defined locally
// ---- below the same way. BP_JIT_IS changes type
// ---- c_int -> u32 (no other uses; the inner `type`
// ---- parameter is u32 and is matched on).

pub const BP_VAR_R: u32 = 0;
pub const BP_VAR_W: u32 = 1;
pub const BP_VAR_RW: u32 = 2;
pub const BP_VAR_IS: u32 = 3;
pub const BP_VAR_UNSET: u32 = 5;
pub const MAY_BE_ARRAY_PACKED: u32 = 1 << 21;
pub const MAY_BE_ARRAY_NUMERIC_HASH: u32 = 1 << 22;
pub const MAY_BE_ARRAY_KEY_LONG: u32 =
    MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH;
pub const MAY_BE_PACKED_GUARD: u32 = 1 << 27;
pub const HT_MAX_SIZE: i64 = 0x4000_0000;
pub const Z_TYPE_FLAGS_MASK: u32 = 65280;
pub const IS_STRING_EX: u32 = 262;
pub const ZEND_FE_FREE: u8 = 127;
pub const ZEND_ROPE_INIT: u8 = 54;
pub const ZEND_ROPE_END: u8 = 56;
pub const EG_SYMBOL_TABLE_OFFSET: usize = 304;
pub const EG_SYMBOL_TABLE_AR_DATA_OFFSET: usize = 320;
pub const EG_SYMBOL_TABLE_N_NUM_USED_OFFSET: usize = 328;
pub const SIZEOF_BUCKET: usize = 32;
pub const BUCKET_KEY_OFFSET: usize = 24;
pub const HASH_TABLE_U_FLAGS_OFFSET: usize = 8;
pub const HASH_TABLE_AR_DATA_OFFSET: usize = 16;
pub const HASH_TABLE_AR_PACKED_OFFSET: usize = 16;
pub const HASH_TABLE_N_NUM_USED_OFFSET: usize = 24;
pub const ZEND_STRING_LEN_OFFSET: usize = 16;
pub const ZEND_STRING_VAL_OFFSET: usize = 24;
pub const ZVAL_U2_FE_ITER_IDX_OFFSET: usize = 12;

extern "C" {
    static mut zend_write:
        Option<unsafe extern "C" fn(*const c_char, usize) -> usize>;
    fn zend_hash_find_known_hash(
        ht: *const HashTable,
        key: *const zend_string,
    ) -> *mut zval;
    fn zend_hash_lookup(
        ht: *mut HashTable,
        key: *mut zend_string,
    ) -> *mut zval;
    fn zend_hash_index_find(
        ht: *mut HashTable,
        h: zend_ulong,
    ) -> *mut zval;
    fn _zend_hash_index_find(
        ht: *mut HashTable,
        h: zend_ulong,
    ) -> *mut zval;
    fn zend_hash_iterator_del(idx: u32);
}

/// zend_hash_num_elements (zend_hash.h:336-338):
/// static inline upstream, ht->nNumOfElements@28.
pub unsafe fn zend_hash_num_elements(ht: *const HashTable) -> u32 {
    *((ht as *const u8).add(HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET)
        as *const u32)
}

jit_deferred_abort!(zend_jit_fetch_global_helper);
jit_deferred_abort!(zend_jit_rope_end);
jit_deferred_abort!(zend_jit_undefined_long_key_ex);
jit_deferred_abort!(zend_jit_hash_index_lookup_rw);
jit_deferred_abort!(zend_jit_hash_index_lookup_rw_no_packed);
jit_deferred_abort!(zend_jit_symtable_find);
jit_deferred_abort!(zend_jit_symtable_lookup_rw);
jit_deferred_abort!(zend_jit_symtable_lookup_w);
jit_deferred_abort!(zend_jit_hash_lookup_rw);
jit_deferred_abort!(zend_jit_fetch_dim_r_helper);
jit_deferred_abort!(zend_jit_fetch_dim_isset_helper);
jit_deferred_abort!(zend_jit_fetch_dim_is_helper);
jit_deferred_abort!(zend_jit_fetch_dim_rw_helper);
jit_deferred_abort!(zend_jit_fetch_dim_w_helper);
jit_deferred_abort!(zend_jit_assign_dim_fetch_w_helper);
// ---- zend_jit_ir.c:11498-11869 (chunk 10 part A:
// zend_jit_bind_global, zend_jit_free, zend_jit_echo,
// zend_jit_strlen, zend_jit_count, zend_jit_in_array,
// zend_jit_rope) ----
//
// NEEDS EXTERNAL ITEMS (referenced below by the
// module's naming convention, definitions to be
// supplied by the integrator -- nothing is defined
// in this part):
// New constants (measured):
//   EG_SYMBOL_TABLE_OFFSET: usize = 304
//     (offsetof(executor_globals, symbol_table);
//     symbol_table.arData@+16, .nNumUsed@+24, so
//     the code uses the two derived constants)
//   EG_SYMBOL_TABLE_AR_DATA_OFFSET: usize = 320
//     (304 + 16)
//   EG_SYMBOL_TABLE_N_NUM_USED_OFFSET: usize = 328
//     (304 + 24)
//   SIZEOF_BUCKET: usize = 32
//   BUCKET_KEY_OFFSET: usize = 24
//     (offsetof(Bucket, key); Bucket.val@0, so the
//     bucket ref itself is the zval address)
//   ZEND_STRING_LEN_OFFSET: usize = 16
//     (offsetof(zend_string, len))
//   ZEND_STRING_VAL_OFFSET: usize = 24
//     (offsetof(zend_string, val); the module's
//     zend_string view already has val@24)
//   ZVAL_U2_FE_ITER_IDX_OFFSET: usize = 12
//     (offsetof(zval, u2.fe_iter_idx))
//   IS_STRING_EX: u32 = 262
//     (IS_STRING | IS_TYPE_REFCOUNTED << 8)
//   ZEND_FE_FREE: u8 = 127
//   ZEND_ROPE_INIT: u8 = 54
//   ZEND_ROPE_END: u8 = 56
// Import addition in the module's
// crate::ext_opcache_jit_ir use list: IR_ULT
// (IR_EQ/IR_NE/IR_ADD/IR_SUB/IR_MUL/IR_ZEXT/IR_ADDR/
// IR_U32/IR_VOID/IR_NULL/IR_UNUSED and _ir_if/_true/
// _false/_true_cold/_false_cold/_end/_end_list/
// _merge_list/_guard/_guard_not/_load/_store/
// _call_1/_call_2/_phi_2, ir_const_u8/u32/i64,
// ir_fold1, ir_opt are already imported; IR_LONG is
// the module constant; ir_LOAD_A/U32/L is
// _ir_load(IR_ADDR/IR_U32/IR_LONG), ir_ADD_A/SUB_A is
// binop(IR_ADD/IR_SUB, IR_ADDR), ir_ADD_U32/MUL_U32
// is binop(IR_ADD/IR_MUL, IR_U32), ir_EQ/NE/ULT is
// cmpop, ir_ZEXT_A/L/U32 is
// ir_fold1(IR_OPT(IR_ZEXT, IR_ADDR/IR_LONG/IR_U32)),
// ir_CONST_ADDR is jit_const_addr, ir_CONST_FC_FUNC
// is jit_const_func with IR_FASTCALL_FUNC,
// ir_CONST_FUNC is jit_const_func with flags 0,
// ir_CONST_U8/U32 is ir_const_u8/u32, ir_CONST_LONG
// is ir_const_i64, ir_ADD_OFFSET is jit_add_offset,
// ir_CALL_1/2 is _ir_call_1/2, ir_IF/IF_TRUE/
// IF_FALSE/IF_TRUE_cold/IF_FALSE_cold/END/GUARD/
// GUARD_NOT/STORE is _ir_if/_if_true/_if_false/
// _if_true_cold/_if_false_cold/_end/_guard/
// _guard_not/_store, ir_END_list assigns back,
// ir_MERGE_list is _ir_merge_list, ir_MERGE_WITH is
// merge_with, ir_PHI_2 is _ir_phi_2(ctx, type, src1,
// src2), jit_EG(field) is jit_eg(jit,
// EG_<FIELD>_OFFSET), jit_EX(field) is jit_ex(jit,
// EX_<FIELD>_OFFSET), jit_FP is jit_fp, and the
// jit_* helpers are the module's jit_z_ptr/
// jit_z_ptr_ref/jit_set_z_ptr/jit_set_z_type_info/
// jit_set_z_type_info_ex/jit_gc_addref/
// jit_gc_delref/jit_zval_dtor/jit_zval_ptr_dtor/
// jit_free_op/jit_if_z_type/jit_if_z_type_ref
// (takes the type as an ir_ref, hence the
// ir_CONST_U8 materialised first)/jit_if_refcounted/
// jit_if_gc_may_not_leak/jit_set_z_lval/
// jit_set_ex_opline/jit_if_ex).
// New extern "C" (real Zend symbols, address taken
// as IR constant unless noted; signatures from the
// php-src headers):
//   static mut zend_write:
//     Option<unsafe extern "C" fn(*const c_char,
//       usize) -> usize>
//     (zend.h:343: zend_write is a function-pointer
//     variable, zend_write_func_t, not a function;
//     ir_CONST_FUNC(zend_write) bakes in its current
//     value, read below via the module's
//     zend_interrupt_function pattern
//     .map(|f| f as usize).unwrap_or(0))
//   fn zend_hash_find(ht: *const HashTable,
//     key: *mut zend_string) -> *mut zval
//     (zend_hash.h:196)
//   fn zend_hash_find_known_hash(
//     ht: *const HashTable, key: *const zend_string)
//     -> *mut zval (zend_hash.h:202)
//   fn zend_hash_iterator_del(idx: u32)
//     (zend_hash.h:394)
//   fn zend_hash_num_elements(ht: *const HashTable)
//     -> u32 (zend_hash.h:336-338; NOTE: upstream
//     this is a static inline returning
//     ht->nNumOfElements, not an exported symbol --
//     called at JIT-compile time here, so the
//     integrator must either declare it against a
//     #[no_mangle] definition elsewhere in the crate
//     (compact_literals.rs/dfa_pass.rs have one) or
//     inline the read at
//     HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET)
//   gc_possible_root already has an extern
//     declaration in the module (chunk 2); no new
//     declaration needed.
// Deferred helpers (only their addresses are taken
// as IR constants, never called at JIT-compile time
// here; loud abort stubs via jit_deferred_abort!
// until the zend_jit_helpers.c chunk):
//   zend_jit_fetch_global_helper
//     (zend_jit_helpers.c:1957, static there)
//   zend_jit_rope_end
//     (zend_jit_helpers.c:3477, static there)
// OP1_ADDR()/OP2_ADDR()/RES_ADDR() are inlined as in
// chunks 5-9 (IS_CONST: opline-relative
// zend_addr_const_zval, else
// zend_addr_mem_zval(ZREG_FP, var)); RT_CONSTANT is
// inlined opline-relative likewise. Z_STR_P(zv) is
// (*zv).value.ptr as *mut zend_string (the module
// has a zend_string view), Z_ARRVAL_P(zv) is
// (*zv).value.ptr as *mut HashTable, Z_STRLEN_P/
// Z_STRVAL_P go through ZEND_STRING_LEN/VAL_OFFSET.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention (const/
// func arguments materialised before the left-hand
// load/lval argument; ir_CALL_2 materialises arg2,
// then arg1, then the func constant; ir_STORE
// materialises its value before its destination
// address), as in chunks 3-9.
// Open points / preserved upstream quirks:
//   - sizeof(void*) == 8 in this build, so only the
//     64-bit paths of zend_jit_bind_global
//     (ir_ZEXT_A) and zend_jit_count (LOAD_U32 +
//     ir_ZEXT_L) are kept; the 32-bit else branches
//     are noted in comments.
//   - zend_jit_bind_global emits the ZVAL_REF store
//     twice when both the refcounted-mask block and
//     the trailing mask block run (once before the
//     GC_DELREF, once after); preserved verbatim.
//   - zend_jit_free names the fe_iter_idx == -1
//     test if_exists even though -1 means there is
//     no iterator to delete; preserved.
//   - zend_jit_in_array's comment says
//     zend_hash_find_ex(ht, Z_STR_P(op1),
//     OP1_TYPE == IS_CONST) but the code calls
//     zend_hash_find / zend_hash_find_known_hash;
//     comment preserved verbatim.
//   - zend_jit_count runs the may_throw exception
//     check even on the IS_CONST path, where nothing
//     was emitted that could throw; preserved.

pub unsafe fn zend_jit_bind_global(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
) -> c_int {
    // OP1_ADDR(): OP_ADDR(opline, op1_type, op1).
    let op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };
    // zend_string *varname =
    // Z_STR_P(RT_CONSTANT(opline, opline->op2));
    let varname = (*((opline as *const u8)
        .add((*opline).op2.constant as i32 as isize as usize)
        as *const zval))
        .value
        .ptr as *mut zend_string;
    let mut slow_inputs: ir_ref = IR_UNUSED;
    let mut end_inputs: ir_ref = IR_UNUSED;

    // JIT: idx = (uintptr_t)CACHED_PTR(opline->extended_value) - 1;
    // cache_slot_ref = ir_ADD_OFFSET(
    //   ir_LOAD_A(jit_EX(run_time_cache)),
    //   opline->extended_value);
    let ex_rtc = jit_ex(jit, EX_RUN_TIME_CACHE_OFFSET);
    let rtc = _ir_load(jctx(jit), IR_ADDR as ir_type, ex_rtc);
    let cache_slot_ref = jit_add_offset(jit, rtc, (*opline).extended_value as usize);
    // idx_ref = ir_SUB_A(ir_LOAD_A(cache_slot_ref),
    //   ir_CONST_ADDR(1)) right-to-left.
    let one = jit_const_addr(jit, 1);
    let cached = _ir_load(jctx(jit), IR_ADDR as ir_type, cache_slot_ref);
    let idx_ref = binop(jit, IR_SUB, IR_ADDR, cached, one);

    // JIT: if (EXPECTED(idx < EG(symbol_table).nNumUsed * sizeof(Bucket)))
    // num_used_ref = ir_MUL_U32(
    //   ir_LOAD_U32(jit_EG(symbol_table.nNumUsed)),
    //   ir_CONST_U32(sizeof(Bucket))) right-to-left.
    let bucket_size = ir_const_u32(jctx(jit), SIZEOF_BUCKET as u32);
    let eg_n_num_used = jit_eg(jit, EG_SYMBOL_TABLE_N_NUM_USED_OFFSET);
    let n_num_used = _ir_load(jctx(jit), IR_U32 as ir_type, eg_n_num_used);
    let mut num_used_ref = binop(jit, IR_MUL, IR_U32, n_num_used, bucket_size);
    // sizeof(void*) == 8 in this build.
    num_used_ref = ir_fold1(
        jctx(jit),
        ir_opt(IR_ZEXT as u32, IR_ADDR as u32),
        num_used_ref,
    );
    let cond = cmpop(jit, IR_ULT, idx_ref, num_used_ref);
    let if_fit = _ir_if(jctx(jit), cond);
    _ir_if_false_cold(jctx(jit), if_fit);
    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
    _ir_if_true(jctx(jit), if_fit);

    // JIT: Bucket *p = (Bucket*)((char*)EG(symbol_table).arData + idx);
    // bucket_ref = ir_ADD_A(
    //   ir_LOAD_A(jit_EG(symbol_table.arData)), idx_ref)
    let eg_ar_data = jit_eg(jit, EG_SYMBOL_TABLE_AR_DATA_OFFSET);
    let ar_data = _ir_load(jctx(jit), IR_ADDR as ir_type, eg_ar_data);
    let bucket_ref = binop(jit, IR_ADD, IR_ADDR, ar_data, idx_ref);
    // if_reference = jit_if_Z_TYPE_ref(jit, bucket_ref,
    //   ir_CONST_U8(IS_REFERENCE)) right-to-left.
    let c = ir_const_u8(jctx(jit), IS_REFERENCE);
    let if_reference = jit_if_z_type_ref(jit, bucket_ref, c);
    _ir_if_false_cold(jctx(jit), if_reference);
    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
    _ir_if_true(jctx(jit), if_reference);

    // JIT: (EXPECTED(p->key == varname))
    // if_same_key = ir_IF(ir_EQ(
    //   ir_LOAD_A(ir_ADD_OFFSET(bucket_ref,
    //     offsetof(Bucket, key))),
    //   ir_CONST_ADDR(varname))) right-to-left.
    let varname_ref = jit_const_addr(jit, varname as usize);
    let key_addr = jit_add_offset(jit, bucket_ref, BUCKET_KEY_OFFSET);
    let key = _ir_load(jctx(jit), IR_ADDR as ir_type, key_addr);
    let cond = cmpop(jit, IR_EQ, key, varname_ref);
    let if_same_key = _ir_if(jctx(jit), cond);
    _ir_if_false_cold(jctx(jit), if_same_key);
    slow_inputs = _ir_end_list(jctx(jit), slow_inputs);
    _ir_if_true(jctx(jit), if_same_key);

    // JIT: GC_ADDREF(Z_PTR(p->val))
    let mut ref_ = jit_z_ptr_ref(jit, bucket_ref);
    jit_gc_addref(jit, ref_);

    let fast_path = _ir_end(jctx(jit));
    _ir_merge_list(jctx(jit), slow_inputs);

    // ref2 = ir_CALL_2(IR_ADDR,
    //   ir_CONST_FC_FUNC(zend_jit_fetch_global_helper),
    //   ir_CONST_ADDR(varname), cache_slot_ref)
    // right-to-left.
    let varname_ref = jit_const_addr(jit, varname as usize);
    let func = jit_const_func(
        jit,
        zend_jit_fetch_global_helper as usize,
        IR_FASTCALL_FUNC,
    );
    let mut ref2 = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, varname_ref, cache_slot_ref);

    merge_with(jit, fast_path);
    ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);

    if op1_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
        != 0
    {
        let mut if_refcounted: ir_ref = IR_UNUSED;

        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
            // JIT: if (UNEXPECTED(Z_REFCOUNTED_P(variable_ptr)))
            if_refcounted = jit_if_refcounted(jit, op1_addr);
            _ir_if_true_cold(jctx(jit), if_refcounted);
        }

        // JIT:zend_refcounted *garbage = Z_COUNTED_P(variable_ptr);
        ref2 = jit_z_ptr(jit, op1_addr);

        // JIT: ZVAL_REF(variable_ptr, ref)
        jit_set_z_ptr(jit, op1_addr, ref_);
        jit_set_z_type_info(jit, op1_addr, IS_REFERENCE_EX);

        // JIT: if (GC_DELREF(garbage) == 0)
        let refcount = jit_gc_delref(jit, ref2);
        let if_non_zero = _ir_if(jctx(jit), refcount);
        if op1_info & (MAY_BE_REF | MAY_BE_ARRAY | MAY_BE_OBJECT) == 0 {
            _ir_if_true(jctx(jit), if_non_zero);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
        _ir_if_false(jctx(jit), if_non_zero);

        jit_zval_dtor(jit, ref2, op1_info, opline);
        if op1_info & (MAY_BE_REF | MAY_BE_ARRAY | MAY_BE_OBJECT) != 0 {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_true(jctx(jit), if_non_zero);

            // JIT: GC_ZVAL_CHECK_POSSIBLE_ROOT(variable_ptr)
            let if_may_not_leak = jit_if_gc_may_not_leak(jit, ref2);
            _ir_if_true(jctx(jit), if_may_not_leak);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_may_not_leak);
            if !opline.is_null() {
                jit_set_ex_opline(jit, opline);
            }
            // ir_CALL_1(IR_VOID,
            //   ir_CONST_FC_FUNC(gc_possible_root), ref2)
            let func = jit_const_func(jit, gc_possible_root as usize, IR_FASTCALL_FUNC);
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref2);
        }
        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_refcounted);
        }
    }

    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_OBJECT | MAY_BE_RESOURCE)) != 0 {
        // JIT: ZVAL_REF(variable_ptr, ref)
        jit_set_z_ptr(jit, op1_addr, ref_);
        jit_set_z_type_info(jit, op1_addr, IS_REFERENCE_EX);
    }

    if end_inputs != IR_UNUSED {
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
        _ir_merge_list(jctx(jit), end_inputs);
    }

    1
}

pub unsafe fn zend_jit_free(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    may_throw: c_int,
) -> c_int {
    // OP1_ADDR(): OP_ADDR(opline, op1_type, op1).
    let op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };

    if op1_info & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE | MAY_BE_REF)
        != 0
    {
        if may_throw != 0 {
            jit_set_ex_opline(jit, opline);
        }
        if (*opline).opcode == ZEND_FE_FREE && op1_info & (MAY_BE_OBJECT | MAY_BE_REF) != 0 {
            let mut end_inputs: ir_ref = IR_UNUSED;

            if op1_info & MAY_BE_ARRAY != 0 {
                let if_array = jit_if_z_type(jit, op1_addr, IS_ARRAY);
                _ir_if_true(jctx(jit), if_array);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
                _ir_if_false(jctx(jit), if_array);
            }
            // ref = ir_LOAD_U32(ir_ADD_OFFSET(jit_FP(jit),
            //   opline->op1.var +
            //   offsetof(zval, u2.fe_iter_idx)));
            let fp = jit_fp(jit);
            let idx_addr = jit_add_offset(
                jit,
                fp,
                (*opline).op1.var as usize + ZVAL_U2_FE_ITER_IDX_OFFSET,
            );
            let ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, idx_addr);
            // if_exists = ir_IF(ir_EQ(ref,
            //   ir_CONST_U32(-1))) right-to-left.
            let c = ir_const_u32(jctx(jit), -1i32 as u32);
            let cond = cmpop(jit, IR_EQ, ref_, c);
            let if_exists = _ir_if(jctx(jit), cond);
            _ir_if_true(jctx(jit), if_exists);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_if_false(jctx(jit), if_exists);

            // ir_CALL_1(IR_VOID,
            //   ir_CONST_FC_FUNC(zend_hash_iterator_del),
            //   ref)
            let func = jit_const_func(
                jit,
                zend_hash_iterator_del as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
            _ir_merge_list(jctx(jit), end_inputs);
        }

        jit_zval_ptr_dtor(jit, op1_addr, op1_info, false, opline);

        if may_throw != 0 {
            zend_jit_check_exception(jit);
        }
    }

    1
}

pub unsafe fn zend_jit_echo(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
) -> c_int {
    if (*opline).op1_type == IS_CONST {
        // zv = RT_CONSTANT(opline, opline->op1);
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *mut zval;
        debug_assert!(z_type_p(zv) == IS_STRING);
        // len = Z_STRLEN_P(zv);
        let len = *(((*zv).value.ptr as *const u8).add(ZEND_STRING_LEN_OFFSET) as *const usize);

        if len > 0 {
            // const char *str = Z_STRVAL_P(zv);
            let str_ = ((*zv).value.ptr as *const u8).add(ZEND_STRING_VAL_OFFSET) as *const c_char;

            jit_set_ex_opline(jit, opline);
            // ir_CALL_2(IR_VOID, ir_CONST_FUNC(zend_write),
            //   ir_CONST_ADDR(str), ir_CONST_ADDR(len))
            // right-to-left.
            let len_ref = jit_const_addr(jit, len);
            let str_ref = jit_const_addr(jit, str_ as usize);
            let func = jit_const_func(
                jit,
                zend_write.map(|f| f as usize).unwrap_or(0),
                0,
            );
            _ir_call_2(jctx(jit), IR_VOID as ir_type, func, str_ref, len_ref);

            zend_jit_check_exception(jit);
        }
    } else {
        // OP1_ADDR(): OP_ADDR(opline, op1_type, op1).
        let op1_addr = if (*opline).op1_type == IS_CONST {
            let zv = (opline as *const u8)
                .add((*opline).op1.constant as i32 as isize as usize)
                as *const zval;
            zend_addr_const_zval(zv)
        } else {
            zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
        };

        debug_assert!(
            op1_info & (MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) == MAY_BE_STRING
        );

        jit_set_ex_opline(jit, opline);

        let ref_ = jit_z_ptr(jit, op1_addr);
        // ir_CALL_2(IR_VOID, ir_CONST_FUNC(zend_write),
        //   ir_ADD_OFFSET(ref, offsetof(zend_string, val)),
        //   ir_LOAD_A(ir_ADD_OFFSET(ref,
        //     offsetof(zend_string, len))))
        // right-to-left.
        let len_addr = jit_add_offset(jit, ref_, ZEND_STRING_LEN_OFFSET);
        let len_ref = _ir_load(jctx(jit), IR_ADDR as ir_type, len_addr);
        let str_ref = jit_add_offset(jit, ref_, ZEND_STRING_VAL_OFFSET);
        let func = jit_const_func(
            jit,
            zend_write.map(|f| f as usize).unwrap_or(0),
            0,
        );
        _ir_call_2(jctx(jit), IR_VOID as ir_type, func, str_ref, len_ref);

        if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0 {
            jit_zval_ptr_dtor(jit, op1_addr, op1_info, false, opline);
        }

        zend_jit_check_exception(jit);
    }
    1
}

pub unsafe fn zend_jit_strlen(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
) -> c_int {
    if (*opline).op1_type == IS_CONST {
        // zv = RT_CONSTANT(opline, opline->op1);
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *mut zval;
        debug_assert!(z_type_p(zv) == IS_STRING);
        // len = Z_STRLEN_P(zv);
        let len = *(((*zv).value.ptr as *const u8).add(ZEND_STRING_LEN_OFFSET) as *const usize);

        // jit_set_Z_LVAL(jit, res_addr, ir_CONST_LONG(len))
        let len_ref = ir_const_i64(jctx(jit), len as zend_long);
        jit_set_z_lval(jit, res_addr, len_ref);
        if z_mode(res_addr) != IS_REG {
            jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
        } else if zend_jit_store_var_if_necessary(
            jit,
            (*opline).result.var as c_int,
            res_addr,
            MAY_BE_LONG,
        ) == 0
        {
            return 0;
        }
    } else {
        debug_assert!(
            op1_info & (MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) == MAY_BE_STRING
        );

        let mut ref_ = jit_z_ptr(jit, op1_addr);
        // ref = ir_LOAD_L(ir_ADD_OFFSET(ref,
        //   offsetof(zend_string, len)));
        let len_addr = jit_add_offset(jit, ref_, ZEND_STRING_LEN_OFFSET);
        ref_ = _ir_load(jctx(jit), IR_LONG as ir_type, len_addr);
        jit_set_z_lval(jit, res_addr, ref_);

        if z_mode(res_addr) == IS_REG {
            if zend_jit_store_var_if_necessary(
                jit,
                (*opline).result.var as c_int,
                res_addr,
                MAY_BE_LONG,
            ) == 0
            {
                return 0;
            }
        } else {
            jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
        }
        jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
    }
    1
}

pub unsafe fn zend_jit_count(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    may_throw: c_int,
) -> c_int {
    if (*opline).op1_type == IS_CONST {
        // zv = RT_CONSTANT(opline, opline->op1);
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *mut zval;
        debug_assert!(z_type_p(zv) == IS_ARRAY);
        // count = zend_hash_num_elements(Z_ARRVAL_P(zv));
        let count: zend_long =
            zend_hash_num_elements((*zv).value.ptr as *const HashTable) as zend_long;

        // jit_set_Z_LVAL(jit, res_addr,
        //   ir_CONST_LONG(count))
        let count_ref = ir_const_i64(jctx(jit), count);
        jit_set_z_lval(jit, res_addr, count_ref);
        if z_mode(res_addr) != IS_REG {
            jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
        } else if zend_jit_store_var_if_necessary(
            jit,
            (*opline).result.var as c_int,
            res_addr,
            MAY_BE_LONG,
        ) == 0
        {
            return 0;
        }
    } else {
        debug_assert!(
            op1_info & (MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) == MAY_BE_ARRAY
        );
        // Note: See the implementation of ZEND_COUNT in Zend/zend_vm_def.h - arrays do not contain IS_UNDEF starting in php 8.1+.

        let mut ref_ = jit_z_ptr(jit, op1_addr);
        // sizeof(void*) == 8 in this build; the 32-bit
        // path is a plain ir_LOAD_L of nNumOfElements.
        // ref = ir_LOAD_U32(ir_ADD_OFFSET(ref,
        //   offsetof(HashTable, nNumOfElements)));
        let num_addr = jit_add_offset(jit, ref_, HASH_TABLE_N_NUM_OF_ELEMENTS_OFFSET);
        ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, num_addr);
        // ref = ir_ZEXT_L(ref);
        ref_ = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_LONG as u32), ref_);
        jit_set_z_lval(jit, res_addr, ref_);

        if z_mode(res_addr) == IS_REG {
            if zend_jit_store_var_if_necessary(
                jit,
                (*opline).result.var as c_int,
                res_addr,
                MAY_BE_LONG,
            ) == 0
            {
                return 0;
            }
        } else {
            jit_set_z_type_info(jit, res_addr, IS_LONG as u32);
        }
        jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
    }

    if may_throw != 0 {
        zend_jit_check_exception(jit);
    }
    1
}

pub unsafe fn zend_jit_in_array(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    op1_addr: zend_jit_addr,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> c_int {
    // HashTable *ht =
    // Z_ARRVAL_P(RT_CONSTANT(opline, opline->op2));
    let ht = (*((opline as *const u8)
        .add((*opline).op2.constant as i32 as isize as usize)
        as *const zval))
        .value
        .ptr as *mut HashTable;
    // zend_jit_addr res_addr =
    // ZEND_ADDR_MEM_ZVAL(ZREG_FP, opline->result.var);
    let res_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize);
    let mut ref_: ir_ref;

    debug_assert!((*opline).op1_type != IS_VAR && (*opline).op1_type != IS_TMP_VAR);
    debug_assert!(
        op1_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF) == MAY_BE_STRING
    );

    // JIT: result = zend_hash_find_ex(ht, Z_STR_P(op1), OP1_TYPE == IS_CONST);
    if (*opline).op1_type != IS_CONST {
        // ref = ir_CALL_2(IR_ADDR,
        //   ir_CONST_FC_FUNC(zend_hash_find),
        //   ir_CONST_ADDR(ht), jit_Z_PTR(jit, op1_addr))
        // right-to-left.
        let key_ref = jit_z_ptr(jit, op1_addr);
        let ht_ref = jit_const_addr(jit, ht as usize);
        let func = jit_const_func(jit, zend_hash_find as usize, IR_FASTCALL_FUNC);
        ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key_ref);
    } else {
        // zend_string *str =
        // Z_STR_P(RT_CONSTANT(opline, opline->op1));
        let str_ = (*((opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval))
            .value
            .ptr as *mut zend_string;

        // ref = ir_CALL_2(IR_ADDR,
        //   ir_CONST_FC_FUNC(zend_hash_find_known_hash),
        //   ir_CONST_ADDR(ht), ir_CONST_ADDR(str))
        // right-to-left.
        let str_ref = jit_const_addr(jit, str_ as usize);
        let ht_ref = jit_const_addr(jit, ht as usize);
        let func = jit_const_func(
            jit,
            zend_hash_find_known_hash as usize,
            IR_FASTCALL_FUNC,
        );
        ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, str_ref);
    }

    if !exit_addr.is_null() {
        if smart_branch_opcode == ZEND_JMPZ {
            // ir_GUARD(ref, ir_CONST_ADDR(exit_addr))
            // right-to-left.
            let exit_ref = jit_const_addr(jit, exit_addr as usize);
            _ir_guard(jctx(jit), ref_, exit_ref);
        } else {
            // ir_GUARD_NOT(ref, ir_CONST_ADDR(exit_addr))
            // right-to-left.
            let exit_ref = jit_const_addr(jit, exit_addr as usize);
            _ir_guard_not(jctx(jit), ref_, exit_ref);
        }
    } else if smart_branch_opcode != 0 {
        debug_assert!((*jit).b >= 0);
        // bb = &jit->ssa->cfg.blocks[jit->b];
        let bb = (*(*jit).ssa).cfg.blocks.add((*jit).b as usize);
        debug_assert!((*bb).successors_count == 2);
        ref_ = jit_if_ex(
            jit,
            ref_,
            if smart_branch_opcode == ZEND_JMPZ {
                target_label2
            } else {
                target_label
            } as ir_ref,
        );
        _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(0), (*jit).b, ref_);
        _zend_jit_add_predecessor_ref(jit, *(*bb).successors.add(1), (*jit).b, ref_);
        (*jit).b = -1;
    } else {
        // jit_set_Z_TYPE_INFO_ex(jit, res_addr,
        //   ir_ADD_U32(ir_ZEXT_U32(ir_NE(ref, IR_NULL)),
        //     ir_CONST_U32(IS_FALSE))) right-to-left.
        let c = ir_const_u32(jctx(jit), IS_FALSE as u32);
        let cond = cmpop(jit, IR_NE, ref_, IR_NULL);
        let zext = ir_fold1(jctx(jit), ir_opt(IR_ZEXT as u32, IR_U32 as u32), cond);
        let type_info = binop(jit, IR_ADD, IR_U32, zext, c);
        jit_set_z_type_info_ex(jit, res_addr, type_info);
    }

    1
}

pub unsafe fn zend_jit_rope(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op2_info: u32,
) -> c_int {
    // offset = (opline->opcode == ZEND_ROPE_INIT) ?
    //   opline->result.var :
    //   opline->op1.var +
    //     opline->extended_value * sizeof(zend_string*);
    let offset: u32 = if (*opline).opcode == ZEND_ROPE_INIT {
        (*opline).result.var
    } else {
        (*opline).op1.var
            + (*opline).extended_value * ::core::mem::size_of::<*mut zend_string>() as u32
    };

    if (*opline).op2_type == IS_CONST {
        // zval *zv = RT_CONSTANT(opline, opline->op2);
        let zv = (opline as *const u8)
            .add((*opline).op2.constant as i32 as isize as usize)
            as *mut zval;
        debug_assert!(z_type_p(zv) == IS_STRING);
        // str = Z_STR_P(zv);
        let str_ = (*zv).value.ptr as *mut zend_string;

        // ir_STORE(ir_ADD_OFFSET(jit_FP(jit), offset),
        //   ir_CONST_ADDR(str)) right-to-left.
        let str_ref = jit_const_addr(jit, str_ as usize);
        let fp = jit_fp(jit);
        let dst = jit_add_offset(jit, fp, offset as usize);
        _ir_store(jctx(jit), dst, str_ref);
    } else {
        // OP2_ADDR(): OP_ADDR(opline, op2_type, op2).
        let op2_addr = if (*opline).op2_type == IS_CONST {
            let zv = (opline as *const u8)
                .add((*opline).op2.constant as i32 as isize as usize)
                as *const zval;
            zend_addr_const_zval(zv)
        } else {
            zend_addr_mem_zval(ZREG_FP as i32, (*opline).op2.var as usize)
        };

        debug_assert!(
            op2_info & (MAY_BE_UNDEF | MAY_BE_ANY | MAY_BE_REF) == MAY_BE_STRING
        );

        let ref_ = jit_z_ptr(jit, op2_addr);
        // ir_STORE(ir_ADD_OFFSET(jit_FP(jit), offset), ref)
        let fp = jit_fp(jit);
        let dst = jit_add_offset(jit, fp, offset as usize);
        _ir_store(jctx(jit), dst, ref_);
        if (*opline).op2_type == IS_CV {
            let if_refcounted = jit_if_refcounted(jit, op2_addr);
            _ir_if_true(jctx(jit), if_refcounted);
            jit_gc_addref(jit, ref_);
            let long_path = _ir_end(jctx(jit));

            _ir_if_false(jctx(jit), if_refcounted);
            merge_with(jit, long_path);
        }
    }

    if (*opline).opcode == ZEND_ROPE_END {
        // RES_ADDR(): OP_ADDR(opline, result_type,
        // result).
        let res_addr = if (*opline).result_type == IS_CONST {
            let zv = (opline as *const u8)
                .add((*opline).result.constant as i32 as isize as usize)
                as *const zval;
            zend_addr_const_zval(zv)
        } else {
            zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize)
        };

        // ref = ir_CALL_2(IR_ADDR,
        //   ir_CONST_FC_FUNC(zend_jit_rope_end),
        //   ir_ADD_OFFSET(jit_FP(jit), opline->op1.var),
        //   ir_CONST_U32(opline->extended_value))
        // right-to-left.
        let count_ref = ir_const_u32(jctx(jit), (*opline).extended_value);
        let fp = jit_fp(jit);
        let rope_ref = jit_add_offset(jit, fp, (*opline).op1.var as usize);
        let func = jit_const_func(jit, zend_jit_rope_end as usize, IR_FASTCALL_FUNC);
        let ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, rope_ref, count_ref);

        jit_set_z_ptr(jit, res_addr, ref_);
        jit_set_z_type_info(jit, res_addr, IS_STRING_EX);
    }

    1
}
// ---- zend_jit_ir.c:11870-12346 (chunk 10 part B:
// zend_jit_zval_copy_deref_reg, zend_jit_zval_copy_deref,
// zend_jit_fetch_dimension_address_inner head + the whole
// MAY_BE_LONG branch). The inner function is NOT closed
// here: the last brace closes if (op2_info & MAY_BE_LONG)
// and part C continues the function body. Locals live at
// the splice point: res_addr, ref_, cond, if_found,
// if_type (init IS_UNUSED as ir_ref, quirk preserved),
// test_zval_inputs/test_zval_values (*mut ir_refs over
// test_zval_inputs_buf/test_zval_values_buf stack buffers,
// count/limit already initialised); the long-branch locals
// (op2_loaded/packed_loaded/bad_packed_key/if_packed/h/
// idx_not_found_inputs) are scoped inside the MAY_BE_LONG
// block exactly as in C and do not reach part C. cond and
// if_found are initialised to IR_UNUSED (C leaves them
// uninitialised) so part C reads are definite-assignment
// safe; every C read is after an assignment anyway.
// SIZEOF_ZEND_LONG == 8: only the 64-bit paths are
// translated; the == 4 blocks (zval.w2 copy in
// zend_jit_zval_copy_deref, the non-truncating compare)
// are omitted, noted inline where they stood.
//
// Builder macro mapping (module convention, gcc
// right-to-left argument evaluation preserved):
// ir_LOAD_A/U32 = _ir_load(jctx, IR_ADDR/IR_U32, x);
// ir_ADD_OFFSET = jit_add_offset; ir_ADD_A/AND_U32/MUL_L
// = binop(jit, IR_ADD/IR_AND/IR_MUL, IR_ADDR/IR_U32/
// IR_LONG, a, b) (IR_LONG == IR_I64); ir_EQ/ULT = cmpop;
// ir_TRUNC_U32/ZEXT_L/BITCAST_A = ir_fold1(jctx,
// ir_opt(IR_TRUNC/IR_ZEXT/IR_BITCAST, IR_U32/IR_LONG/
// IR_ADDR), x); ir_CONST_ADDR = jit_const_addr;
// ir_CONST_FC_FUNC(f) = jit_const_func(jit, f as usize,
// IR_FASTCALL_FUNC); ir_CONST_U32/LONG = ir_const_u32/
// ir_const_i64; ir_CALL/1/2, ir_IF family, ir_END,
// ir_GUARD(_NOT), ir_MERGE_list/N, ir_PHI_2/N are the
// _ir_* functions; ir_END_list/ir_END_PHI_list assign
// back; ir_MERGE_WITH_EMPTY_FALSE = merge_with_empty_
// false; ir_refs_init(refs, 4) is a [0u64; 3] stack
// buffer (ir_refs_size(4) == 24) with count = 0,
// limit = 4, as elsewhere in the module. JIT_G(trigger)
// is jit_globals.trigger; Z_MODE/Z_ZV are z_mode/z_zv.
//
// NEEDS EXTERNAL ITEMS (integrator supplies; nothing is
// defined in this part):
// Constants:
//   BP_VAR_R: u32 = 0, BP_VAR_W: u32 = 1,
//   BP_VAR_RW: u32 = 2, BP_VAR_IS: u32 = 3,
//   BP_VAR_UNSET: u32 = 5 (zend_compile.h:1059-1064;
//   u32 because the inner `type` parameter is u32 and is
//   matched on). Existing BP_JIT_IS is c_int = 6 with no
//   other uses in the module (verified): change its type
//   to u32 so the match arm and comparisons below type-
//   check as written.
//   MAY_BE_ARRAY_PACKED: u32 = 1 << 21,
//   MAY_BE_ARRAY_NUMERIC_HASH: u32 = 1 << 22,
//   MAY_BE_ARRAY_KEY_LONG: u32 =
//     MAY_BE_ARRAY_PACKED | MAY_BE_ARRAY_NUMERIC_HASH
//     (zend_type_info.h:59-64),
//   MAY_BE_PACKED_GUARD: u32 = 1 << 27
//     (zend_inference.h:31; same bit as the existing
//     MAY_BE_CLASS_GUARD, distinct meaning),
//   HT_MAX_SIZE: i64 = 0x4000_0000 (zend_types.h:471,
//   64-bit), Z_TYPE_FLAGS_MASK: u32 = 65280 (0xff00,
//   zend_types.h:735),
//   HASH_TABLE_U_FLAGS_OFFSET: usize = 8
//     (offsetof(zend_array, u.flags)),
//   HASH_TABLE_AR_DATA_OFFSET: usize = 16 and
//   HASH_TABLE_AR_PACKED_OFFSET: usize = 16
//     (arData/arPacked union, offsetof(zend_array,
//     arPacked); only the packed name is used here),
//   HASH_TABLE_N_NUM_USED_OFFSET: usize = 24
//     (offsetof(zend_array, nNumUsed)).
// Imports to add to the ext_opcache_jit_ir use list:
//   IR_ULT, IR_BITCAST (everything else used below is
//   already imported or defined in the module, incl.
//   _ir_end_phi_list, _ir_phi_n, _ir_merge_n, IR_TRUNC,
//   IR_ZEXT, jit_stub_id::jit_stub_undefined_offset,
//   HASH_FLAG_PACKED, ZEND_REFERENCE_VAL_OFFSET,
//   ZEND_JIT_ON_HOT_TRACE, ZEND_JIT_EXIT_TO_VM,
//   ZEND_JIT_EXIT_PACKED_GUARD, GCC_GLOBAL_REGS: c_int
//   = 1, zend_jit_trace_get_exit_point (returns u32 in
//   the module, C int32_t) / zend_jit_trace_get_exit_
//   addr, and the zend_hash_index_lookup extern).
// Real externs (only their addresses are taken as IR
// constants, never called at JIT-compile time here):
//   zend_hash_index_find, _zend_hash_index_find:
//     fn(ht: *mut HashTable, h: zend_ulong) -> *mut zval
// Deferred helpers (address only; loud abort stubs via
// jit_deferred_abort! until their chunks land):
//   zend_jit_undefined_long_key_ex,
//   zend_jit_hash_index_lookup_rw,
//   zend_jit_hash_index_lookup_rw_no_packed

pub unsafe fn zend_jit_zval_copy_deref_reg(
    jit: *mut zend_jit_ctx,
    res_addr: zend_jit_addr,
    res_info: u32,
    val_addr: zend_jit_addr,
    type_: ir_ref,
    values: *mut ir_ref,
) -> c_int {
    let _ = res_addr; // unused in C as well
    let mut if_type: ir_ref;
    let mut val: ir_ref;

    if res_info == MAY_BE_LONG {
        // ir_IF(ir_EQ(type, ir_CONST_U32(IS_LONG)))
        // right-to-left: ir_CONST_U32 first.
        let c = ir_const_u32(jctx(jit), IS_LONG as u32);
        let eq = cmpop(jit, IR_EQ, type_, c);
        if_type = _ir_if(jctx(jit), eq);
        _ir_if_true(jctx(jit), if_type);
        val = jit_zval_addr(jit, val_addr);
        *values = _ir_end_phi_list(jctx(jit), *values, val);
        _ir_if_false(jctx(jit), if_type);
        let ptr = jit_z_ptr(jit, val_addr);
        val = jit_add_offset(jit, ptr, ZEND_REFERENCE_VAL_OFFSET);
        *values = _ir_end_phi_list(jctx(jit), *values, val);
    } else if res_info == MAY_BE_DOUBLE {
        let c = ir_const_u32(jctx(jit), IS_DOUBLE as u32);
        let eq = cmpop(jit, IR_EQ, type_, c);
        if_type = _ir_if(jctx(jit), eq);
        _ir_if_true(jctx(jit), if_type);
        val = jit_zval_addr(jit, val_addr);
        *values = _ir_end_phi_list(jctx(jit), *values, val);
        _ir_if_false(jctx(jit), if_type);
        let ptr = jit_z_ptr(jit, val_addr);
        val = jit_add_offset(jit, ptr, ZEND_REFERENCE_VAL_OFFSET);
        *values = _ir_end_phi_list(jctx(jit), *values, val);
    } else {
        unreachable!() // ZEND_UNREACHABLE
    }
    1
}

pub unsafe fn zend_jit_zval_copy_deref(
    jit: *mut zend_jit_ctx,
    res_addr: zend_jit_addr,
    val_addr: zend_jit_addr,
    mut type_: ir_ref,
) -> c_int {
    let mut if_refcounted: ir_ref;
    let mut if_reference: ir_ref;
    let mut if_refcounted2: ir_ref;
    let mut ptr: ir_ref;
    let mut val2: ir_ref;
    let mut ptr2: ir_ref;
    let mut type2: ir_ref;
    // ir_refs_init(merge_inputs/types/ptrs, 4): alloca
    // (ir_refs_size(4)) == 24-byte stack buffers. The
    // SIZEOF_ZEND_LONG == 4 `values` list (zval.w2 copy)
    // is not compiled on this target.
    let mut merge_inputs_buf = [0u64; 3];
    let mut types_buf = [0u64; 3];
    let mut ptrs_buf = [0u64; 3];
    let merge_inputs = merge_inputs_buf.as_mut_ptr() as *mut ir_refs;
    let types = types_buf.as_mut_ptr() as *mut ir_refs;
    let ptrs = ptrs_buf.as_mut_ptr() as *mut ir_refs;
    (*merge_inputs).count = 0;
    (*merge_inputs).limit = 4;
    (*types).count = 0;
    (*types).limit = 4;
    (*ptrs).count = 0;
    (*ptrs).limit = 4;

    // JIT: ptr = Z_PTR_P(val);
    ptr = jit_z_ptr(jit, val_addr);

    // JIT: if (Z_OPT_REFCOUNTED_P(val)) {
    // ir_IF(ir_AND_U32(type, ir_CONST_U32(Z_TYPE_FLAGS_MASK)))
    // right-to-left: ir_CONST_U32 first.
    let c = ir_const_u32(jctx(jit), Z_TYPE_FLAGS_MASK);
    let and = binop(jit, IR_AND, IR_U32, type_, c);
    if_refcounted = _ir_if(jctx(jit), and);
    _ir_if_false_cold(jctx(jit), if_refcounted);
    ir_refs_add(merge_inputs, _ir_end(jctx(jit)));
    ir_refs_add(types, type_);
    ir_refs_add(ptrs, ptr);

    _ir_if_true(jctx(jit), if_refcounted);

    // JIT: if (UNEXPECTED(Z_OPT_ISREF_P(val))) {
    let c = ir_const_u32(jctx(jit), IS_REFERENCE_EX);
    let eq = cmpop(jit, IR_EQ, type_, c);
    if_reference = _ir_if(jctx(jit), eq);
    // if_reference = ir_IF(ir_EQ(ir_TRUNC_U8(type),
    // ir_CONST_U8(IS_REFERENCE))); // TODO: fix IR to
    // avoid need for extra register ??? (C comment)
    _ir_if_true(jctx(jit), if_reference);

    // JIT: val = Z_REFVAL_P(val);
    val2 = jit_add_offset(jit, ptr, ZEND_REFERENCE_VAL_OFFSET);
    type2 = jit_z_type_info_ref(jit, val2);
    ptr2 = jit_z_ptr_ref(jit, val2);

    // JIT: if (Z_OPT_REFCOUNTED_P(val)) {
    let c = ir_const_u32(jctx(jit), Z_TYPE_FLAGS_MASK);
    let and = binop(jit, IR_AND, IR_U32, type2, c);
    if_refcounted2 = _ir_if(jctx(jit), and);
    _ir_if_false_cold(jctx(jit), if_refcounted2);
    ir_refs_add(merge_inputs, _ir_end(jctx(jit)));
    ir_refs_add(types, type2);
    ir_refs_add(ptrs, ptr2);

    _ir_if_true(jctx(jit), if_refcounted2);
    merge_with_empty_false(jit, if_reference);
    type_ = _ir_phi_2(jctx(jit), IR_U32 as ir_type, type2, type_);
    ptr = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ptr2, ptr);

    // JIT: Z_ADDREF_P(val);
    jit_gc_addref(jit, ptr);
    ir_refs_add(merge_inputs, _ir_end(jctx(jit)));
    ir_refs_add(types, type_);
    ir_refs_add(ptrs, ptr);

    _ir_merge_n(
        jctx(jit),
        (*merge_inputs).count as ir_ref,
        (*merge_inputs).refs.as_mut_ptr(),
    );
    type_ = _ir_phi_n(
        jctx(jit),
        IR_U32 as ir_type,
        (*types).count as ir_ref,
        (*types).refs.as_mut_ptr(),
    );
    ptr = _ir_phi_n(
        jctx(jit),
        IR_ADDR as ir_type,
        (*ptrs).count as ir_ref,
        (*ptrs).refs.as_mut_ptr(),
    );

    // JIT: Z_PTR_P(res) = ptr;
    jit_set_z_ptr(jit, res_addr, ptr);
    jit_set_z_type_info_ex(jit, res_addr, type_);

    1
}

pub unsafe fn zend_jit_fetch_dimension_address_inner(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    type_: u32,
    op1_info: u32,
    op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    dim_type: u8,
    found_exit_addr: *const c_void,
    not_found_exit_addr: *const c_void,
    mut exit_addr: *const c_void,
    result_type_guard: bool,
    ht_ref: ir_ref,
    found_inputs: *mut ir_refs,
    found_vals: *mut ir_refs,
    end_inputs: *mut ir_ref,
    not_found_inputs: *mut ir_ref,
) -> c_int {
    let res_addr =
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize);
    let mut ref_: ir_ref = IR_UNUSED;
    let mut cond: ir_ref = IR_UNUSED;
    let mut if_found: ir_ref = IR_UNUSED;
    // Quirk: initialised to IS_UNUSED (== 0, same value
    // as IR_UNUSED), not IR_UNUSED, in C.
    let mut if_type: ir_ref = IS_UNUSED as ir_ref;
    // ir_refs_init(test_zval_inputs/test_zval_values, 4)
    let mut test_zval_inputs_buf = [0u64; 3];
    let mut test_zval_values_buf = [0u64; 3];
    let test_zval_inputs =
        test_zval_inputs_buf.as_mut_ptr() as *mut ir_refs;
    let test_zval_values =
        test_zval_values_buf.as_mut_ptr() as *mut ir_refs;
    (*test_zval_inputs).count = 0;
    (*test_zval_inputs).limit = 4;
    (*test_zval_values).count = 0;
    (*test_zval_values).limit = 4;

    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
        && type_ == BP_VAR_R
        && exit_addr.is_null()
    {
        let exit_point =
            zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
        exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if exit_addr.is_null() {
            return 0;
        }
    }

    if op2_info & MAY_BE_LONG != 0 {
        let mut op2_loaded = false;
        let mut packed_loaded = false;
        let mut bad_packed_key = false;
        // Quirk: initialised to IS_UNDEF (== 0), not
        // IR_UNUSED, in C; tested for truthiness below.
        let mut if_packed: ir_ref = IS_UNDEF as ir_ref;
        let mut h: ir_ref = IR_UNUSED;
        let mut idx_not_found_inputs: ir_ref = IR_UNUSED;

        if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) != 0 {
            // JIT: if (EXPECTED(Z_TYPE_P(dim) == IS_LONG))
            if_type = jit_if_z_type(jit, op2_addr, IS_LONG);
            _ir_if_true(jctx(jit), if_type);
        }
        if op1_info & MAY_BE_PACKED_GUARD != 0 {
            let exit_point = zend_jit_trace_get_exit_point(
                opline,
                ZEND_JIT_EXIT_PACKED_GUARD,
            );
            // Shadows the parameter, as in C.
            let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

            if exit_addr.is_null() {
                return 0;
            }
            // cond = ir_AND_U32(ir_LOAD_U32(ir_ADD_OFFSET(
            // ht_ref, offsetof(zend_array, u.flags))),
            // ir_CONST_U32(HASH_FLAG_PACKED))
            // right-to-left: ir_CONST_U32 first.
            let c = ir_const_u32(jctx(jit), HASH_FLAG_PACKED);
            let a = jit_add_offset(jit, ht_ref, HASH_TABLE_U_FLAGS_OFFSET);
            let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
            cond = binop(jit, IR_AND, IR_U32, flags, c);
            if op1_info & MAY_BE_ARRAY_PACKED != 0 {
                // ir_GUARD(cond, ir_CONST_ADDR(exit_addr))
                // right-to-left: ir_CONST_ADDR first.
                let e = jit_const_addr(jit, exit_addr as usize);
                _ir_guard(jctx(jit), cond, e);
            } else {
                let e = jit_const_addr(jit, exit_addr as usize);
                _ir_guard_not(jctx(jit), cond, e);
            }
        }
        if type_ == BP_VAR_W {
            // JIT: hval = Z_LVAL_P(dim);
            h = jit_z_lval(jit, op2_addr);
            op2_loaded = true;
        }
        if op1_info & MAY_BE_ARRAY_PACKED != 0 {
            let mut val: zend_long = -1;

            if z_mode(op2_addr) == IS_CONST_ZVAL {
                val = (*z_zv(op2_addr)).value.lval;
                if val >= 0 && val < HT_MAX_SIZE {
                    packed_loaded = true;
                } else {
                    bad_packed_key = true;
                }
                h = ir_const_i64(jctx(jit), val); // ir_CONST_LONG
            } else {
                if !op2_loaded {
                    // JIT: hval = Z_LVAL_P(dim);
                    h = jit_z_lval(jit, op2_addr);
                    op2_loaded = true;
                }
                packed_loaded = true;
            }

            if dim_type == IS_UNDEF && type_ == BP_VAR_W && packed_loaded {
                /* don't generate "fast" code for packed array */
                packed_loaded = false;
            }

            if packed_loaded {
                // JIT: ZEND_HASH_INDEX_FIND(ht, hval, retval, num_undef);
                if op1_info & MAY_BE_ARRAY_NUMERIC_HASH != 0 {
                    // if_packed = ir_IF(ir_AND_U32(ir_LOAD_U32(
                    // ir_ADD_OFFSET(ht_ref, offsetof(
                    // zend_array, u.flags))),
                    // ir_CONST_U32(HASH_FLAG_PACKED)))
                    let c = ir_const_u32(jctx(jit), HASH_FLAG_PACKED);
                    let a = jit_add_offset(
                        jit,
                        ht_ref,
                        HASH_TABLE_U_FLAGS_OFFSET,
                    );
                    let flags = _ir_load(jctx(jit), IR_U32 as ir_type, a);
                    let and = binop(jit, IR_AND, IR_U32, flags, c);
                    if_packed = _ir_if(jctx(jit), and);
                    _ir_if_true(jctx(jit), if_packed);
                }
                // JIT: if (EXPECTED((zend_ulong)(_h) <
                // (zend_ulong)(_ht)->nNumUsed))
                let a = jit_add_offset(
                    jit,
                    ht_ref,
                    HASH_TABLE_N_NUM_USED_OFFSET,
                );
                ref_ = _ir_load(jctx(jit), IR_U32 as ir_type, a);
                // SIZEOF_ZEND_LONG == 8 path only.
                if (z_mode(op2_addr) == IS_CONST_ZVAL
                    && val >= 0
                    && val <= u32::MAX as zend_long)
                    || (!op2_range.is_null()
                        && (*op2_range).min >= 0
                        && (*op2_range).max <= u32::MAX as zend_long)
                {
                    /* comapre only the lower 32-bits to allow
                     * load fusion on x86_64 (C comment, sic) */
                    // cond = ir_ULT(ir_TRUNC_U32(h), ref)
                    let t = ir_fold1(
                        jctx(jit),
                        ir_opt(IR_TRUNC as u32, IR_U32 as u32),
                        h,
                    );
                    cond = cmpop(jit, IR_ULT, t, ref_);
                } else {
                    // cond = ir_ULT(h, ir_ZEXT_L(ref))
                    let z = ir_fold1(
                        jctx(jit),
                        ir_opt(IR_ZEXT as u32, IR_LONG as u32),
                        ref_,
                    );
                    cond = cmpop(jit, IR_ULT, h, z);
                }
                if type_ == BP_JIT_IS {
                    if !not_found_exit_addr.is_null() {
                        let e = jit_const_addr(
                            jit,
                            not_found_exit_addr as usize,
                        );
                        _ir_guard(jctx(jit), cond, e);
                    } else {
                        let if_fit = _ir_if(jctx(jit), cond);
                        _ir_if_false(jctx(jit), if_fit);
                        *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                        _ir_if_true(jctx(jit), if_fit);
                    }
                } else if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
                    && type_ == BP_VAR_R
                {
                    let e = jit_const_addr(jit, exit_addr as usize);
                    _ir_guard(jctx(jit), cond, e);
                } else if type_ == BP_VAR_IS
                    && !not_found_exit_addr.is_null()
                {
                    let e =
                        jit_const_addr(jit, not_found_exit_addr as usize);
                    _ir_guard(jctx(jit), cond, e);
                } else if type_ == BP_VAR_RW
                    && !not_found_exit_addr.is_null()
                {
                    let e =
                        jit_const_addr(jit, not_found_exit_addr as usize);
                    _ir_guard(jctx(jit), cond, e);
                } else if type_ == BP_VAR_IS && result_type_guard {
                    let if_fit = _ir_if(jctx(jit), cond);
                    _ir_if_false(jctx(jit), if_fit);
                    *not_found_inputs =
                        _ir_end_list(jctx(jit), *not_found_inputs);
                    _ir_if_true(jctx(jit), if_fit);
                } else {
                    let if_fit = _ir_if(jctx(jit), cond);
                    _ir_if_false(jctx(jit), if_fit);
                    idx_not_found_inputs =
                        _ir_end_list(jctx(jit), idx_not_found_inputs);
                    _ir_if_true(jctx(jit), if_fit);
                }
                // JIT: _ret = &_ht->arPacked[h];
                // ref = ir_MUL_L(h, ir_CONST_LONG(sizeof(zval)))
                // right-to-left: ir_CONST_LONG first.
                let c = ir_const_i64(
                    jctx(jit),
                    ::core::mem::size_of::<zval>() as zend_long,
                );
                ref_ = binop(jit, IR_MUL, IR_LONG, h, c);
                // ref = ir_BITCAST_A(ref)
                ref_ = ir_fold1(
                    jctx(jit),
                    ir_opt(IR_BITCAST as u32, IR_ADDR as u32),
                    ref_,
                );
                // ref = ir_ADD_A(ir_LOAD_A(ir_ADD_OFFSET(
                // ht_ref, offsetof(zend_array, arPacked))), ref)
                let a = jit_add_offset(
                    jit,
                    ht_ref,
                    HASH_TABLE_AR_PACKED_OFFSET,
                );
                let base = _ir_load(jctx(jit), IR_ADDR as ir_type, a);
                ref_ = binop(jit, IR_ADD, IR_ADDR, base, ref_);
                if type_ == BP_JIT_IS {
                    ir_refs_add(test_zval_values, ref_);
                    ir_refs_add(test_zval_inputs, _ir_end(jctx(jit)));
                }
            }
        }
        match type_ {
            BP_JIT_IS => {
                if op1_info & MAY_BE_ARRAY_NUMERIC_HASH != 0 {
                    if if_packed != 0 {
                        _ir_if_false(jctx(jit), if_packed);
                        if_packed = IR_UNUSED;
                    }
                    if !op2_loaded {
                        // JIT: hval = Z_LVAL_P(dim);
                        h = jit_z_lval(jit, op2_addr);
                        op2_loaded = true;
                    }
                    // ref = ir_CALL_2(IR_ADDR,
                    // ir_CONST_FC_FUNC(..._hash_index_find),
                    // ht_ref, h); only the func constant has
                    // a side effect among the arguments.
                    let func = if packed_loaded {
                        jit_const_func(
                            jit,
                            _zend_hash_index_find as usize,
                            IR_FASTCALL_FUNC,
                        )
                    } else {
                        jit_const_func(
                            jit,
                            zend_hash_index_find as usize,
                            IR_FASTCALL_FUNC,
                        )
                    };
                    ref_ = _ir_call_2(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        func,
                        ht_ref,
                        h,
                    );
                    if !not_found_exit_addr.is_null() {
                        let e = jit_const_addr(
                            jit,
                            not_found_exit_addr as usize,
                        );
                        _ir_guard(jctx(jit), ref_, e);
                    } else {
                        if_found = _ir_if(jctx(jit), ref_);
                        _ir_if_false(jctx(jit), if_found);
                        *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                        _ir_if_true(jctx(jit), if_found);
                    }
                    ir_refs_add(test_zval_values, ref_);
                    ir_refs_add(test_zval_inputs, _ir_end(jctx(jit)));
                } else if not_found_exit_addr.is_null() && !packed_loaded {
                    *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                }
            }
            BP_VAR_R | BP_VAR_IS | BP_VAR_UNSET => {
                if packed_loaded {
                    let type_ref = jit_z_type_ref(jit, ref_);

                    if result_type_guard {
                        /* perform IS_UNDEF check only after
                         * result type guard (during
                         * deoptimization) */
                    } else if jit_globals.trigger
                        == ZEND_JIT_ON_HOT_TRACE
                        && type_ == BP_VAR_R
                    {
                        let e = jit_const_addr(jit, exit_addr as usize);
                        _ir_guard(jctx(jit), type_ref, e);
                    } else if type_ == BP_VAR_IS
                        && !not_found_exit_addr.is_null()
                    {
                        let e = jit_const_addr(
                            jit,
                            not_found_exit_addr as usize,
                        );
                        _ir_guard(jctx(jit), type_ref, e);
                    } else {
                        let if_def = _ir_if(jctx(jit), type_ref);
                        _ir_if_false(jctx(jit), if_def);
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                        _ir_if_true(jctx(jit), if_def);
                    }
                    ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                    ir_refs_add(found_vals, ref_);
                }
                if op1_info & MAY_BE_ARRAY_NUMERIC_HASH != 0 {
                    if if_packed != 0 {
                        _ir_if_false(jctx(jit), if_packed);
                        if_packed = IR_UNUSED;
                    }
                    if !op2_loaded {
                        // JIT: hval = Z_LVAL_P(dim);
                        h = jit_z_lval(jit, op2_addr);
                        op2_loaded = true;
                    }
                    let func = if packed_loaded {
                        jit_const_func(
                            jit,
                            _zend_hash_index_find as usize,
                            IR_FASTCALL_FUNC,
                        )
                    } else {
                        jit_const_func(
                            jit,
                            zend_hash_index_find as usize,
                            IR_FASTCALL_FUNC,
                        )
                    };
                    ref_ = _ir_call_2(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        func,
                        ht_ref,
                        h,
                    );
                    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
                        && type_ == BP_VAR_R
                    {
                        let e = jit_const_addr(jit, exit_addr as usize);
                        _ir_guard(jctx(jit), ref_, e);
                    } else if type_ == BP_VAR_IS
                        && !not_found_exit_addr.is_null()
                    {
                        let e = jit_const_addr(
                            jit,
                            not_found_exit_addr as usize,
                        );
                        _ir_guard(jctx(jit), ref_, e);
                    } else if type_ == BP_VAR_IS && result_type_guard {
                        if_found = _ir_if(jctx(jit), ref_);
                        _ir_if_false(jctx(jit), if_found);
                        *not_found_inputs =
                            _ir_end_list(jctx(jit), *not_found_inputs);
                        _ir_if_true(jctx(jit), if_found);
                    } else {
                        if_found = _ir_if(jctx(jit), ref_);
                        _ir_if_false(jctx(jit), if_found);
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                        _ir_if_true(jctx(jit), if_found);
                    }
                    ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                    ir_refs_add(found_vals, ref_);
                } else if !packed_loaded {
                    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
                        && type_ == BP_VAR_R
                    {
                        // jit_SIDE_EXIT(jit,
                        // ir_CONST_ADDR(exit_addr))
                        let e = jit_const_addr(jit, exit_addr as usize);
                        jit_side_exit(jit, e);
                    } else if type_ == BP_VAR_IS
                        && !not_found_exit_addr.is_null()
                    {
                        let e = jit_const_addr(
                            jit,
                            not_found_exit_addr as usize,
                        );
                        jit_side_exit(jit, e);
                    } else if type_ == BP_VAR_IS && result_type_guard {
                        *not_found_inputs =
                            _ir_end_list(jctx(jit), *not_found_inputs);
                    } else {
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                    }
                }

                if idx_not_found_inputs != 0 {
                    _ir_merge_list(jctx(jit), idx_not_found_inputs);
                    match type_ {
                        BP_VAR_R => {
                            debug_assert!(
                                jit_globals.trigger
                                    != ZEND_JIT_ON_HOT_TRACE
                            );
                            // JIT: zend_error(E_WARNING,
                            // "Undefined array key "
                            // ZEND_LONG_FMT, hval);
                            // JIT: retval =
                            // &EG(uninitialized_zval);
                            jit_set_ex_opline(jit, opline);
                            if z_mode(op2_addr) == IS_REG {
                                if !op2_loaded {
                                    // JIT: hval =
                                    // Z_LVAL_P(dim); (C does
                                    // not set op2_loaded here)
                                    h = jit_z_lval(jit, op2_addr);
                                }
                                if GCC_GLOBAL_REGS != 0 {
                                    // ir_CALL_1(IR_VOID,
                                    // ir_CONST_FC_FUNC(
                                    // zend_jit_undefined_
                                    // long_key_ex), h)
                                    let func = jit_const_func(
                                        jit,
                                        zend_jit_undefined_long_key_ex
                                            as usize,
                                        IR_FASTCALL_FUNC,
                                    );
                                    _ir_call_1(
                                        jctx(jit),
                                        IR_VOID as ir_type,
                                        func,
                                        h,
                                    );
                                } else {
                                    // ir_CALL_2(IR_VOID,
                                    // ir_CONST_FC_FUNC(...),
                                    // h, jit_FP(jit))
                                    // right-to-left: jit_FP
                                    // before the func const.
                                    let fp = jit_fp(jit);
                                    let func = jit_const_func(
                                        jit,
                                        zend_jit_undefined_long_key_ex
                                            as usize,
                                        IR_FASTCALL_FUNC,
                                    );
                                    _ir_call_2(
                                        jctx(jit),
                                        IR_VOID as ir_type,
                                        func,
                                        h,
                                        fp,
                                    );
                                }
                            } else {
                                // ir_CALL(IR_VOID,
                                // jit_STUB_FUNC_ADDR(jit,
                                // jit_stub_undefined_offset,
                                // IR_FASTCALL_FUNC))
                                let func = jit_stub_func_addr(
                                    jit,
                                    jit_stub_id::jit_stub_undefined_offset,
                                    IR_FASTCALL_FUNC,
                                );
                                _ir_call(
                                    jctx(jit),
                                    IR_VOID as ir_type,
                                    func,
                                );
                            }
                            *end_inputs =
                                _ir_end_list(jctx(jit), *end_inputs);
                        }
                        BP_VAR_IS | BP_VAR_UNSET => {
                            if not_found_exit_addr.is_null() {
                                // JIT: retval =
                                // &EG(uninitialized_zval);
                                jit_set_z_type_info(
                                    jit,
                                    res_addr,
                                    IS_NULL as u32,
                                );
                                *end_inputs =
                                    _ir_end_list(jctx(jit), *end_inputs);
                            }
                        }
                        _ => unreachable!(), // ZEND_UNREACHABLE
                    }
                }
            }
            BP_VAR_RW => {
                if packed_loaded {
                    if !not_found_exit_addr.is_null() {
                        ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                        ir_refs_add(found_vals, ref_);
                    } else {
                        // ir_IF(jit_Z_TYPE_ref(jit, ref))
                        let t = jit_z_type_ref(jit, ref_);
                        let if_def = _ir_if(jctx(jit), t);
                        _ir_if_true(jctx(jit), if_def);
                        ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                        ir_refs_add(found_vals, ref_);
                        _ir_if_false_cold(jctx(jit), if_def);
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                    }
                }
                if !packed_loaded
                    || not_found_exit_addr.is_null()
                    || op1_info & MAY_BE_ARRAY_NUMERIC_HASH != 0
                {
                    if if_packed != 0 {
                        _ir_if_false(jctx(jit), if_packed);
                        if_packed = IR_UNUSED;
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                    } else if !packed_loaded {
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                    }

                    _ir_merge_list(jctx(jit), idx_not_found_inputs);
                    if !op2_loaded {
                        // JIT: hval = Z_LVAL_P(dim);
                        // (C does not set op2_loaded here)
                        h = jit_z_lval(jit, op2_addr);
                    }
                    let func = if packed_loaded {
                        jit_const_func(
                            jit,
                            zend_jit_hash_index_lookup_rw_no_packed
                                as usize,
                            IR_FASTCALL_FUNC,
                        )
                    } else {
                        jit_const_func(
                            jit,
                            zend_jit_hash_index_lookup_rw as usize,
                            IR_FASTCALL_FUNC,
                        )
                    };
                    ref_ = _ir_call_2(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        func,
                        ht_ref,
                        h,
                    );
                    if !not_found_exit_addr.is_null() {
                        let e = jit_const_addr(
                            jit,
                            not_found_exit_addr as usize,
                        );
                        _ir_guard(jctx(jit), ref_, e);
                    } else {
                        if_found = _ir_if(jctx(jit), ref_);
                        _ir_if_false(jctx(jit), if_found);
                        *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                        _ir_if_true(jctx(jit), if_found);
                    }
                    ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                    ir_refs_add(found_vals, ref_);
                }
            }
            BP_VAR_W => {
                if packed_loaded {
                    let t = jit_z_type_ref(jit, ref_);
                    let if_def = _ir_if(jctx(jit), t);
                    _ir_if_true_cold(jctx(jit), if_def);
                    ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                    ir_refs_add(found_vals, ref_);
                    _ir_if_false(jctx(jit), if_def);
                    idx_not_found_inputs =
                        _ir_end_list(jctx(jit), idx_not_found_inputs);
                }
                if op1_info & MAY_BE_ARRAY_KEY_LONG == 0
                    || op1_info & MAY_BE_ARRAY_NUMERIC_HASH != 0
                    || packed_loaded
                    || bad_packed_key
                    || dim_type == IS_UNDEF
                {
                    if if_packed != 0 {
                        _ir_if_false(jctx(jit), if_packed);
                        if_packed = IR_UNUSED;
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                    } else if !packed_loaded {
                        idx_not_found_inputs =
                            _ir_end_list(jctx(jit), idx_not_found_inputs);
                    }
                    _ir_merge_list(jctx(jit), idx_not_found_inputs);
                    if !op2_loaded {
                        // JIT: hval = Z_LVAL_P(dim);
                        // (C does not set op2_loaded here)
                        h = jit_z_lval(jit, op2_addr);
                    }
                    // ref = ir_CALL_2(IR_ADDR,
                    // ir_CONST_FC_FUNC(zend_hash_index_lookup),
                    // ht_ref, h)
                    let func = jit_const_func(
                        jit,
                        zend_hash_index_lookup as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        func,
                        ht_ref,
                        h,
                    );
                    ir_refs_add(found_inputs, _ir_end(jctx(jit)));
                    ir_refs_add(found_vals, ref_);
                }
            }
            _ => unreachable!(), // ZEND_UNREACHABLE
        }
    }
    // part C continues zend_jit_fetch_dimension_address_inner
    // here (MAY_BE_STRING branch onward); the function is
    // intentionally not closed in this part.
// ---- zend_jit_ir.c:12347-12581 (chunk 10 part C:
// zend_jit_fetch_dimension_address_inner, second half:
// the string-key branch, the other-types branch, the
// BP_JIT_IS tail and the function close). Continuation
// fragment: no signature, spliced after part B inside
// the function body; ends with the closing brace. ----
//
// NEEDS EXTERNAL ITEMS (referenced below by the
// module's naming convention, definitions to be
// supplied by the integrator -- nothing is defined in
// this part):
// Constants:
//   BP_VAR_R: u32 = 0, BP_VAR_W: u32 = 1,
//   BP_VAR_RW: u32 = 2, BP_VAR_IS: u32 = 3,
//   BP_VAR_UNSET: u32 = 5 (zend_compile.h BP_VAR_*
//   fetch types; BP_JIT_IS = 6 already exists as
//   c_int, compared/matched via `as u32`)
//   ZEND_STRING_VAL_OFFSET: usize = 24
//     (offsetof(zend_string, val); the module's
//     zend_string view already has val@24)
//   ZEND_ASSIGN_DIM: u8 = 23 (opcode; compared
//     against (*opline).opcode, a u8)
// Deferred helpers (only their addresses are taken
// as IR constants, never called at JIT-compile time
// here; loud abort stubs via jit_deferred_abort!):
//   zend_jit_symtable_find,
//   zend_jit_symtable_lookup_rw,
//   zend_jit_symtable_lookup_w,
//   zend_jit_hash_lookup_rw,
//   zend_jit_fetch_dim_r_helper,
//   zend_jit_fetch_dim_isset_helper,
//   zend_jit_fetch_dim_is_helper,
//   zend_jit_fetch_dim_rw_helper,
//   zend_jit_fetch_dim_w_helper,
//   zend_jit_assign_dim_fetch_w_helper
// Real externs (address taken as IR constant):
//   zend_hash_find -- extern already declared in
//     the module (fn zend_hash_find(*const
//     HashTable, *mut zend_string) -> *mut zval)
//   zend_hash_find_known_hash -- needs extern decl
//     in this module (same shape as zend_hash_find)
//   zend_hash_lookup -- needs extern decl in this
//     module (zend_hash_lookup(HashTable*,
//     zend_string*) -> zval*)
// Import additions needed (from
// crate::ext_opcache_jit_ir): IR_CHAR and
// ir_const_char (ir_LOAD_C is _ir_load(IR_CHAR),
// ir_CONST_CHAR('9') is ir_const_char(b'9' as
// c_char); c_char is already imported). Everything
// else used here is already imported/defined:
// _ir_if/_true/_false/_true_cold/_false_cold,
// _ir_end, _ir_end_list (assigns back into
// *end_inputs/*not_found_inputs), _ir_guard,
// _ir_guard_not, _ir_call, _ir_call_2, _ir_call_3,
// _ir_phi_2, _ir_phi_n, _ir_merge_n, _ir_load,
// ir_const_u8 (ir_CONST_U8), IR_ADDR/IR_I32/IR_VOID/
// IR_ULE/IR_GT/IR_FASTCALL_FUNC, cmpop (ir_ULE/
// ir_GT), merge_with (ir_MERGE_WITH), jit_add_offset
// (ir_ADD_OFFSET), jit_const_addr (ir_CONST_ADDR),
// jit_const_func (ir_CONST_FC_FUNC),
// jit_stub_func_addr (jit_STUB_FUNC_ADDR with
// jit_stub_id::jit_stub_undefined_key), jit_z_ptr,
// jit_zval_addr, jit_z_type_ref, jit_zval_deref_ref,
// jit_set_z_type_info, jit_set_ex_opline,
// jit_if_z_type, ir_refs_add, jit_globals.trigger
// (JIT_G(trigger)), IS_CONST/IS_VAR/IS_TMP_VAR/
// IS_STRING/IS_NULL/IS_UNDEF/IS_UNUSED,
// MAY_BE_STRING/MAY_BE_LONG/MAY_BE_ANY/MAY_BE_UNDEF/
// MAY_BE_ARRAY/MAY_BE_ARRAY_OF_REF,
// ZEND_JIT_ON_HOT_TRACE. ir_refs fields are
// count: u32 / limit: u32 / refs: [ir_ref; 0], so
// test_zval_inputs->count is (*test_zval_inputs).
// count and ->refs is (*test_zval_inputs).refs.
// as_mut_ptr().
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention
// (ir_CONST_CHAR before the key load, ir_CONST_ADDR
// before ir_GUARD/ir_GUARD_NOT, the res_addr
// jit_ZVAL_ADDR before the func constant in
// ir_CALL_3, ir_CONST_U8 before jit_Z_TYPE_ref).
// Preserved upstream quirks:
//   - In the other-types branch the consumed
//     if_type is reset to IS_UNDEF, not IS_UNUSED
//     as in the string branch above; both are 0,
//     kept verbatim.
//   - The final BP_JIT_IS dead-code branch
//     (op2_info has no MAY_BE_ANY|MAY_BE_UNDEF) is
//     kept as written, comment included.
//   - The BP_JIT_IS tail merges on
//     test_zval_inputs->count but phis on
//     test_zval_values->count; the two counts are
//     assumed equal upstream, kept verbatim. The
//     whole tail is also skipped when
//     test_zval_inputs->count is 0.

    if op2_info & MAY_BE_STRING != 0 {
        let key: ir_ref;

        if if_type != 0 {
            _ir_if_false(jctx(jit), if_type);
            if_type = IS_UNUSED as ir_ref;
        }

        if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_STRING)) != 0 {
            // JIT: if (EXPECTED(Z_TYPE_P(dim) == IS_STRING))
            if_type = jit_if_z_type(jit, op2_addr, IS_STRING);
            _ir_if_true(jctx(jit), if_type);
        }

        // JIT: offset_key = Z_STR_P(dim);
        key = jit_z_ptr(jit, op2_addr);

        // JIT: retval = zend_hash_find(ht, offset_key);
        match type_ {
            _ if type_ == BP_JIT_IS as u32 => {
                if (*opline).op2_type != IS_CONST {
                    let if_num: ir_ref;
                    let end1: ir_ref;
                    let ref2: ir_ref;

                    // ir_IF(ir_ULE(ir_LOAD_C(ir_ADD_OFFSET(key,
                    //   offsetof(zend_string, val))),
                    //   ir_CONST_CHAR('9'))) right-to-left.
                    let nine = ir_const_char(jctx(jit), b'9' as c_char);
                    let val_addr = jit_add_offset(jit, key, ZEND_STRING_VAL_OFFSET);
                    let first = _ir_load(jctx(jit), IR_CHAR as ir_type, val_addr);
                    if_num = _ir_if(jctx(jit), cmpop(jit, IR_ULE, first, nine));
                    _ir_if_true_cold(jctx(jit), if_num);
                    let func = jit_const_func(
                        jit,
                        zend_jit_symtable_find as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                    end1 = _ir_end(jctx(jit));
                    _ir_if_false(jctx(jit), if_num);
                    let func =
                        jit_const_func(jit, zend_hash_find as usize, IR_FASTCALL_FUNC);
                    ref2 = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                    merge_with(jit, end1);
                    ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
                } else {
                    let func = jit_const_func(
                        jit,
                        zend_hash_find_known_hash as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                }
                if !not_found_exit_addr.is_null() {
                    // ir_GUARD(ref, ir_CONST_ADDR(..))
                    // right-to-left.
                    let addr = jit_const_addr(jit, not_found_exit_addr as usize);
                    _ir_guard(jctx(jit), ref_, addr);
                } else {
                    if_found = _ir_if(jctx(jit), ref_);
                    _ir_if_false(jctx(jit), if_found);
                    *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                    _ir_if_true(jctx(jit), if_found);
                }
                ir_refs_add(test_zval_values, ref_);
                let end = _ir_end(jctx(jit));
                ir_refs_add(test_zval_inputs, end);
            }
            BP_VAR_R | BP_VAR_IS | BP_VAR_UNSET => {
                if (*opline).op2_type != IS_CONST {
                    let if_num: ir_ref;
                    let end1: ir_ref;
                    let ref2: ir_ref;

                    // ir_IF(ir_ULE(ir_LOAD_C(ir_ADD_OFFSET(key,
                    //   offsetof(zend_string, val))),
                    //   ir_CONST_CHAR('9'))) right-to-left.
                    let nine = ir_const_char(jctx(jit), b'9' as c_char);
                    let val_addr = jit_add_offset(jit, key, ZEND_STRING_VAL_OFFSET);
                    let first = _ir_load(jctx(jit), IR_CHAR as ir_type, val_addr);
                    if_num = _ir_if(jctx(jit), cmpop(jit, IR_ULE, first, nine));
                    _ir_if_true_cold(jctx(jit), if_num);
                    let func = jit_const_func(
                        jit,
                        zend_jit_symtable_find as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                    end1 = _ir_end(jctx(jit));
                    _ir_if_false(jctx(jit), if_num);
                    let func =
                        jit_const_func(jit, zend_hash_find as usize, IR_FASTCALL_FUNC);
                    ref2 = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                    merge_with(jit, end1);
                    ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
                } else {
                    let func = jit_const_func(
                        jit,
                        zend_hash_find_known_hash as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                }
                if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE && type_ == BP_VAR_R {
                    // ir_GUARD(ref, ir_CONST_ADDR(exit_addr))
                    // right-to-left.
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    _ir_guard(jctx(jit), ref_, addr);
                } else if type_ == BP_VAR_IS && !not_found_exit_addr.is_null() {
                    let addr = jit_const_addr(jit, not_found_exit_addr as usize);
                    _ir_guard(jctx(jit), ref_, addr);
                } else if type_ == BP_VAR_IS && result_type_guard {
                    if_found = _ir_if(jctx(jit), ref_);
                    _ir_if_false(jctx(jit), if_found);
                    *not_found_inputs = _ir_end_list(jctx(jit), *not_found_inputs);
                    _ir_if_true(jctx(jit), if_found);
                } else {
                    if_found = _ir_if(jctx(jit), ref_);
                    match type_ {
                        BP_VAR_R => {
                            _ir_if_false_cold(jctx(jit), if_found);
                            // JIT: zend_error(E_WARNING, "Undefined array key \"%s\"", ZSTR_VAL(offset_key));
                            jit_set_ex_opline(jit, opline);
                            let stub = jit_stub_func_addr(
                                jit,
                                jit_stub_id::jit_stub_undefined_key,
                                IR_FASTCALL_FUNC,
                            );
                            _ir_call(jctx(jit), IR_VOID as ir_type, stub);
                            *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                        }
                        BP_VAR_IS | BP_VAR_UNSET => {
                            _ir_if_false(jctx(jit), if_found);
                            // JIT: retval = &EG(uninitialized_zval);
                            jit_set_z_type_info(jit, res_addr, IS_NULL as u32);
                            *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                        }
                        _ => unreachable!(),
                    }
                    _ir_if_true(jctx(jit), if_found);
                }
                let end = _ir_end(jctx(jit));
                ir_refs_add(found_inputs, end);
                ir_refs_add(found_vals, ref_);
            }
            BP_VAR_RW => {
                if (*opline).op2_type != IS_CONST {
                    let func = jit_const_func(
                        jit,
                        zend_jit_symtable_lookup_rw as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                } else {
                    let func = jit_const_func(
                        jit,
                        zend_jit_hash_lookup_rw as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                }
                if !not_found_exit_addr.is_null() {
                    let addr = jit_const_addr(jit, not_found_exit_addr as usize);
                    _ir_guard(jctx(jit), ref_, addr);
                } else {
                    if_found = _ir_if(jctx(jit), ref_);
                    _ir_if_false(jctx(jit), if_found);
                    *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                    _ir_if_true(jctx(jit), if_found);
                }
                let end = _ir_end(jctx(jit));
                ir_refs_add(found_inputs, end);
                ir_refs_add(found_vals, ref_);
            }
            BP_VAR_W => {
                if (*opline).op2_type != IS_CONST {
                    let func = jit_const_func(
                        jit,
                        zend_jit_symtable_lookup_w as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                } else {
                    let func =
                        jit_const_func(jit, zend_hash_lookup as usize, IR_FASTCALL_FUNC);
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, key);
                }
                let end = _ir_end(jctx(jit));
                ir_refs_add(found_inputs, end);
                ir_refs_add(found_vals, ref_);
            }
            _ => unreachable!(),
        }
    }

    if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_STRING)) != 0 {
        if if_type != 0 {
            _ir_if_false_cold(jctx(jit), if_type);
            if_type = IS_UNDEF as ir_ref;
        }
        if type_ != BP_VAR_RW {
            jit_set_ex_opline(jit, opline);
        }
        ref_ = jit_zval_addr(jit, op2_addr);
        match type_ {
            BP_VAR_R => {
                // ir_CALL_3(IR_VOID, ir_CONST_FC_FUNC(..),
                //   ht_ref, ref, jit_ZVAL_ADDR(jit,
                //   res_addr)) right-to-left.
                let res = jit_zval_addr(jit, res_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_r_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(jctx(jit), IR_VOID as ir_type, func, ht_ref, ref_, res);
                *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
            }
            _ if type_ == BP_JIT_IS as u32 => {
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_isset_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(jctx(jit), IR_I32 as ir_type, func, ht_ref, ref_);
                if !not_found_exit_addr.is_null() {
                    let addr = jit_const_addr(jit, not_found_exit_addr as usize);
                    _ir_guard(jctx(jit), ref_, addr);
                    let end = _ir_end(jctx(jit));
                    ir_refs_add(found_inputs, end);
                } else if !found_exit_addr.is_null() {
                    let addr = jit_const_addr(jit, found_exit_addr as usize);
                    _ir_guard_not(jctx(jit), ref_, addr);
                    *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                } else {
                    if_found = _ir_if(jctx(jit), ref_);
                    _ir_if_true(jctx(jit), if_found);
                    let end = _ir_end(jctx(jit));
                    ir_refs_add(found_inputs, end);
                    _ir_if_false(jctx(jit), if_found);
                    *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
                }
            }
            BP_VAR_IS | BP_VAR_UNSET => {
                // ir_CALL_3 right-to-left, as BP_VAR_R.
                let res = jit_zval_addr(jit, res_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_is_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(jctx(jit), IR_VOID as ir_type, func, ht_ref, ref_, res);
                *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
            }
            BP_VAR_RW => {
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_rw_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, ref_);
                if_found = _ir_if(jctx(jit), ref_);
                _ir_if_true(jctx(jit), if_found);
                let end = _ir_end(jctx(jit));
                ir_refs_add(found_inputs, end);
                ir_refs_add(found_vals, ref_);
                _ir_if_false(jctx(jit), if_found);
                *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
            }
            BP_VAR_W => {
                if (*opline).opcode == ZEND_ASSIGN_DIM
                    && (*opline.add(1)).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                {
                    let func = jit_const_func(
                        jit,
                        zend_jit_assign_dim_fetch_w_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, ref_);
                } else {
                    let func = jit_const_func(
                        jit,
                        zend_jit_fetch_dim_w_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, ref_);
                }
                if_found = _ir_if(jctx(jit), ref_);
                _ir_if_true(jctx(jit), if_found);
                let end = _ir_end(jctx(jit));
                ir_refs_add(found_inputs, end);
                ir_refs_add(found_vals, ref_);
                _ir_if_false(jctx(jit), if_found);
                *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
            }
            _ => unreachable!(),
        }
    }

    if type_ == BP_JIT_IS as u32 && op2_info & (MAY_BE_ANY | MAY_BE_UNDEF) == 0 {
        /* dead code */
        *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
    } else if type_ == BP_JIT_IS as u32
        && op1_info & MAY_BE_ARRAY != 0
        && op2_info & (MAY_BE_LONG | MAY_BE_STRING) != 0
        && (*test_zval_inputs).count != 0
    {
        _ir_merge_n(
            jctx(jit),
            (*test_zval_inputs).count as ir_ref,
            (*test_zval_inputs).refs.as_mut_ptr(),
        );
        ref_ = _ir_phi_n(
            jctx(jit),
            IR_ADDR as ir_type,
            (*test_zval_values).count as ir_ref,
            (*test_zval_values).refs.as_mut_ptr(),
        );

        if op1_info & MAY_BE_ARRAY_OF_REF != 0 {
            ref_ = jit_zval_deref_ref(jit, ref_);
        }
        // cond = ir_GT(jit_Z_TYPE_ref(jit, ref),
        //   ir_CONST_U8(IS_NULL)) right-to-left.
        let null_c = ir_const_u8(jctx(jit), IS_NULL);
        let t = jit_z_type_ref(jit, ref_);
        cond = cmpop(jit, IR_GT, t, null_c);
        if !not_found_exit_addr.is_null() {
            let addr = jit_const_addr(jit, not_found_exit_addr as usize);
            _ir_guard(jctx(jit), cond, addr);
            let end = _ir_end(jctx(jit));
            ir_refs_add(found_inputs, end);
        } else if !found_exit_addr.is_null() {
            let addr = jit_const_addr(jit, found_exit_addr as usize);
            _ir_guard_not(jctx(jit), cond, addr);
            *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
        } else {
            let if_set = _ir_if(jctx(jit), cond);
            _ir_if_false(jctx(jit), if_set);
            *end_inputs = _ir_end_list(jctx(jit), *end_inputs);
            _ir_if_true(jctx(jit), if_set);
            let end = _ir_end(jctx(jit));
            ir_refs_add(found_inputs, end);
        }
    }

    1
}

// ---- Round 591 (JIT zend_jit_ir chunk 11):
// ---- zend_jit_ir.c:12582-13828 translated
// ---- (zend_jit_fetch_dim_read,
// ---- zend_jit_prepare_array_update,
// ---- zend_jit_fetch_dim,
// ---- zend_jit_isset_isempty_dim,
// ---- zend_jit_assign_dim,
// ---- zend_jit_assign_dim_op), plus
// ---- zend_jit_may_avoid_refcounting pulled
// ---- forward from zend_jit.c:511-547.
// ---- JIT still degraded-disabled, no fake enable.
// ---- Deferred loud abort stubs (bodies land with
// ---- zend_jit_helpers.c; only their addresses are
// ---- taken as IR constants):
// ---- zend_jit_fetch_dim_str_offset_r_helper,
// ---- zend_jit_fetch_dim_str_r_helper,
// ---- zend_jit_fetch_dim_str_is_helper,
// ---- zend_jit_fetch_dim_obj_r_helper,
// ---- zend_jit_fetch_dim_obj_is_helper,
// ---- zend_jit_fetch_dim_obj_w_helper,
// ---- zend_jit_fetch_dim_obj_rw_helper,
// ---- zend_jit_invalid_array_use,
// ---- zend_jit_invalid_array_access,
// ---- zend_jit_prepare_assign_dim_ref,
// ---- zend_jit_zval_array_dup,
// ---- zend_jit_isset_dim_helper,
// ---- zend_jit_assign_dim_helper,
// ---- zend_jit_assign_dim_op_helper.
// ---- (zend_jit_undefined_op_helper and
// ---- zend_jit_assign_op_to_typed_ref already have
// ---- stubs from earlier chunks.)
// ---- Real externs: zend_hash_next_index_insert
// ---- (zend_hash.h:150, address only),
// ---- zend_array_element_type
// ---- (Zend/Optimizer/zend_inference.h:224, called
// ---- at JIT-compile time).

pub const ZEND_FETCH_DIM_R: u8 = 81;
pub const ZEND_FETCH_OBJ_R: u8 = 82;
pub const ZEND_FETCH_DIM_W: u8 = 84;
pub const ZEND_FETCH_DIM_RW: u8 = 87;
pub const ZEND_FETCH_DIM_FUNC_ARG: u8 = 93;
pub const ZEND_FETCH_OBJ_FUNC_ARG: u8 = 94;
pub const ZEND_FETCH_DIM_UNSET: u8 = 96;
pub const ZEND_ISSET_ISEMPTY_DIM_OBJ: u8 = 115;
pub const ZEND_OP_DATA: u8 = 137;
pub const ZEND_FETCH_LIST_W: u8 = 155;
pub const ZEND_ISEMPTY: u32 = 1 << 0;
pub const ZEND_EXTRA_VALUE: u32 = 1;
pub const MAY_HAVE_DTOR: u32 = MAY_BE_OBJECT
    | MAY_BE_RESOURCE
    | MAY_BE_ARRAY_OF_ARRAY
    | MAY_BE_ARRAY_OF_OBJECT
    | MAY_BE_ARRAY_OF_RESOURCE;
pub const SSA_VAR_INFO_AVOID_REFCOUNTING_BIT: u8 = 1 << 5;

extern "C" {
    fn zend_hash_next_index_insert(
        ht: *mut HashTable,
        p_data: *mut zval,
    ) -> *mut zval;
    fn zend_array_element_type(
        t1: u32,
        op_type: u8,
        write: c_int,
        insert: c_int,
    ) -> u32;
}

jit_deferred_abort!(zend_jit_fetch_dim_str_offset_r_helper);
jit_deferred_abort!(zend_jit_fetch_dim_str_r_helper);
jit_deferred_abort!(zend_jit_fetch_dim_str_is_helper);
jit_deferred_abort!(zend_jit_fetch_dim_obj_r_helper);
jit_deferred_abort!(zend_jit_fetch_dim_obj_is_helper);
jit_deferred_abort!(zend_jit_fetch_dim_obj_w_helper);
jit_deferred_abort!(zend_jit_fetch_dim_obj_rw_helper);
jit_deferred_abort!(zend_jit_invalid_array_use);
jit_deferred_abort!(zend_jit_invalid_array_access);
jit_deferred_abort!(zend_jit_prepare_assign_dim_ref);
jit_deferred_abort!(zend_jit_zval_array_dup);
jit_deferred_abort!(zend_jit_isset_dim_helper);
jit_deferred_abort!(zend_jit_assign_dim_helper);
jit_deferred_abort!(zend_jit_assign_dim_op_helper);
// ---- zend_jit.c:511-547 (pull forward:
// zend_jit_may_avoid_refcounting) +
// zend_jit_ir.c:12582-13049 (chunk 11 part A:
// zend_jit_fetch_dim_read,
// zend_jit_prepare_array_update) ----
//
// NEEDS EXTERNAL ITEMS (referenced below by the
// module's naming convention, definitions to be
// supplied by the integrator -- nothing is defined
// in this part):
// New constants (measured in php-src headers):
//   ZEND_FETCH_DIM_R: u8 = 81
//     (Zend/zend_vm_opcodes.h:204)
//   ZEND_FETCH_OBJ_R: u8 = 82
//     (Zend/zend_vm_opcodes.h:205)
//   ZEND_FETCH_DIM_RW: u8 = 87
//     (Zend/zend_vm_opcodes.h:210)
//   ZEND_FETCH_DIM_FUNC_ARG: u8 = 93
//     (Zend/zend_vm_opcodes.h:216)
//   ZEND_FETCH_OBJ_FUNC_ARG: u8 = 94
//     (Zend/zend_vm_opcodes.h:217)
//   ZEND_ISSET_ISEMPTY_DIM_OBJ: u8 = 115
//     (Zend/zend_vm_opcodes.h:238)
//   ZEND_ISEMPTY: u32 = 1 << 0
//     (Zend/zend_compile.h:1100; compared against
//     opline->extended_value, u32)
//   ZEND_EXTRA_VALUE: u32 = 1
//     (Zend/zend_compile.h:853; compared against
//     Z_EXTRA_P(zv) == zv->u2.extra, the module
//     zval view's u2: u32)
//   MAY_HAVE_DTOR: u32 = MAY_BE_OBJECT
//     | MAY_BE_RESOURCE | MAY_BE_ARRAY_OF_ARRAY
//     | MAY_BE_ARRAY_OF_OBJECT
//     | MAY_BE_ARRAY_OF_RESOURCE
//     (Zend/Optimizer/zend_inference.h:35-37; all
//     five MAY_BE_* already exist in the module)
//   SSA_VAR_INFO_AVOID_REFCOUNTING_BIT: u8 = 1 << 5
//     (zend_ssa_var_info.avoid_refcounting is the
//     6th bitfield bool after type@0 -- has_range,
//     is_instanceof, recursive, use_as_double,
//     delayed_fetch_this, avoid_refcounting --
//     Zend/Optimizer/zend_ssa.h:121-133; same flags
//     byte at the existing
//     SSA_VAR_INFO_FLAGS_OFFSET = 4, consistent
//     with the existing
//     SSA_VAR_INFO_IS_INSTANCEOF_BIT = 1 << 1.
//     Written below by raw byte access exactly
//     like clear_ssa_var_info_is_instanceof, since
//     the module's zend_ssa_var_info view has only
//     type_.)
// Import additions: none. Everything used is
// already imported/defined in the module:
// IR_ADDR/IR_VOID/IR_EQ/IR_LE/IR_UNUSED,
// _ir_if/_ir_if_true/_ir_if_false/_ir_if_true_cold/
// _ir_if_false_cold/_ir_end/_ir_end_list (assigns
// back, as the C ir_END_list macro does)/
// _ir_merge_list/_ir_merge_n/_ir_phi_2/_ir_phi_n/
// _ir_call_1/_ir_call_2/_ir_call_3/_ir_guard/
// _ir_begin, ir_const_u8/ir_const_u32, ctx_control
// (jit->ctx.control), jctx/binop/cmpop/merge_with
// (ir_MERGE_WITH), jit_const_addr (ir_CONST_ADDR),
// jit_const_func with IR_FASTCALL_FUNC
// (ir_CONST_FC_FUNC), jit_stub_addr (jit_STUB_ADDR)
// / jit_stub_func_addr (jit_STUB_FUNC_ADDR) with
// jit_stub_id::jit_stub_exception_handler_undef /
// jit_stub_new_array, jit_add_offset
// (ir_ADD_OFFSET), jit_zval_addr/jit_z_type/
// jit_z_type_info/jit_z_lval/jit_z_ptr/
// jit_z_ptr_ref/jit_set_z_ptr/jit_set_z_type_info/
// jit_if_z_type/jit_if_z_type_ref (takes the type
// as an ir_ref, hence ir_CONST_U8 materialised
// first)/jit_guard_z_type/jit_gc_refcount/
// jit_zval_copy (jit_ZVAL_COPY, dst_info -1 passed
// as -1i32 as u32)/jit_free_op (jit_FREE_OP)/
// jit_set_ex_opline (jit_SET_EX_OPLINE)/
// jit_zval_deref_ref (jit_ZVAL_DEREF_ref),
// zend_addr_ref_zval (ZEND_ADDR_REF_ZVAL), z_mode
// (Z_MODE) / z_zv (Z_ZV), ex_var_to_num
// (EX_VAR_TO_NUM), stack_info/set_stack_info/
// set_stack_reg/set_stack_type/set_stack_reg_ex
// (STACK_INFO/SET_STACK_INFO/SET_STACK_REG/
// SET_STACK_TYPE/SET_STACK_REG_EX),
// has_concrete_type/concrete_type (returns u32,
// cast to u8 as in chunk 9), rc_may_be_1/
// rc_may_be_n (RC_MAY_BE_1/N), ir_refs_add,
// zend_jit_trace_get_exit_point (returns u32 in
// the module, C int32_t) /
// zend_jit_trace_get_exit_addr,
// zend_jit_guard_fetch_result_type,
// zend_jit_fetch_dimension_address_inner,
// zend_jit_zval_copy_deref,
// zend_jit_store_var_if_necessary,
// zend_jit_type_check_undef,
// zend_jit_check_exception, BP_VAR_R/BP_VAR_IS,
// ZEND_FETCH_DIM_IS/ZEND_FETCH_OBJ_IS/
// ZEND_FETCH_LIST_R/ZEND_ASSIGN_DIM_OP,
// ZEND_JIT_ON_HOT_TRACE, ZEND_JIT_EXIT_TO_VM/
// ZEND_JIT_EXIT_FREE_OP1/ZEND_JIT_EXIT_FREE_OP2,
// ZREG_NONE/ZREG_TYPE_ONLY/ZREG_FP,
// ZEND_REFERENCE_VAL_OFFSET (offsetof(
// zend_reference, val) == 8), IS_CONST/IS_VAR/
// IS_TMP_VAR/IS_CONST_ZVAL/IS_REG, IS_UNDEF/
// IS_NULL/IS_STRING/IS_ARRAY/IS_OBJECT/
// IS_REFERENCE, the MAY_BE_* family,
// TRACE_FRAME_MASK_LAST_SEND_BY_VAL
// (TRACE_FRAME_IS_LAST_SEND_BY_VAL(frame) is
// (*frame)._info & mask != 0, as in chunk 8),
// jit_globals (JIT_G(trigger) is
// jit_globals.trigger, JIT_G(current_frame) is
// jit_globals.current_frame, its ->stack is
// &raw mut (*frame).stack as
// *mut zend_jit_trace_stack, as in
// zend_jit_guard_fetch_result_type).
// Deferred helpers (only their addresses are taken
// as IR constants, never called at JIT-compile time
// here; loud abort stubs via jit_deferred_abort!
// until the zend_jit_helpers.c chunk; all static
// there):
//   zend_jit_fetch_dim_str_offset_r_helper
//     (zend_jit_helpers.c:1230)
//   zend_jit_fetch_dim_str_r_helper
//     (zend_jit_helpers.c:1235)
//   zend_jit_fetch_dim_str_is_helper
//     (zend_jit_helpers.c:1258)
//   zend_jit_fetch_dim_obj_r_helper
//     (zend_jit_helpers.c:1340)
//   zend_jit_fetch_dim_obj_is_helper
//     (zend_jit_helpers.c:1367)
//   zend_jit_invalid_array_use
//     (zend_jit_helpers.c:2679)
//   zend_jit_invalid_array_access
//     (zend_jit_helpers.c:2687)
//   zend_jit_prepare_assign_dim_ref
//     (zend_jit_helpers.c:2747)
//   zend_jit_zval_array_dup
//     (zend_jit_helpers.c:2806)
//   zend_jit_undefined_op_helper already has a
//   jit_deferred_abort! stub in the module; no new
//   declaration needed.
// Real externs: none.
// OP1_ADDR() is inlined as in chunks 5-10
// (IS_CONST: opline-relative zend_addr_const_zval,
// else zend_addr_mem_zval(ZREG_FP, var));
// RT_CONSTANT is inlined opline-relative likewise
// (ZEND_USE_ABS_CONST_ADDR == 0). Z_TYPE_P(zv) is
// z_type_p, Z_STRVAL_P(zv) goes through
// (*zv).value.ptr + ZEND_STRING_VAL_OFFSET (the
// existing constant), Z_EXTRA_P(zv) is (*zv).u2.
// ir_refs_init(found_inputs/found_vals, 10) is a
// 48-byte stack buffer (ir_refs_size(10) == 8 +
// 10*4) == [u64; 6]; ir_refs_init(array_inputs/
// array_values, 4) is [u64; 3], as in chunk 10.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention
// (ir_CALL_1/2/3 materialise the last argument
// first, then earlier side-effecting arguments,
// then the func constant; ir_IF(ir_EQ/ir_LE(..,
// ir_CONST_U8/U32(..))) materialises the constant
// before the load; ir_GUARD materialises the stub
// address first), as in chunks 3-10.
// Open points / preserved upstream quirks:
//   - ZEND_JIT_USE_RC_INFERENCE is defined in this
//     build (module head note), so the #ifdef block
//     at the end of zend_jit_fetch_dim_read is kept
//     unconditionally, with the #ifdef noted.
//   - In the not-found exit setup, the result stack
//     info is restored before
//     zend_jit_trace_get_exit_addr is checked, and
//     on failure the function returns 0 without
//     restoring the op1 stack reg (when
//     op1_avoid_refcounting); preserved verbatim.
//   - if_type is reset to IS_UNDEF (== 0, same value
//     as IR_UNUSED) after each ir_IF_FALSE_cold, not
//     IR_UNUSED; preserved.
//   - The empty `if (Z_MODE(res_addr) != IS_REG) {}`
//     branch after the guarded ZVAL_COPY is kept.
//   - zend_jit_may_avoid_refcounting's switch
//     fallthroughs (FETCH_OBJ_FUNC_ARG ->
//     FETCH_OBJ_R/IS, FETCH_DIM_FUNC_ARG ->
//     FETCH_DIM_R/IS) are emulated by merging each
//     func-arg opcode into the following arm and
//     running its guard first; the "break missing
//     intentionally" comments are kept.

// zend_jit_may_avoid_refcounting (zend_jit.c:
// 511-547, pulled forward: zend_jit_fetch_dim_read
// below calls it on opline+1).
pub unsafe fn zend_jit_may_avoid_refcounting(
    opline: *const zend_op,
    op1_info: u32,
) -> bool {
    match (*opline).opcode {
        ZEND_FETCH_OBJ_FUNC_ARG | ZEND_FETCH_OBJ_R | ZEND_FETCH_OBJ_IS => {
            if (*opline).opcode == ZEND_FETCH_OBJ_FUNC_ARG
                && (jit_globals.current_frame.is_null()
                    || (*(*jit_globals.current_frame).call).func.is_null()
                    || (*(*jit_globals.current_frame).call)._info
                        & TRACE_FRAME_MASK_LAST_SEND_BY_VAL
                        == 0)
            {
                return false;
            }
            /* break missing intentionally */
            if op1_info & MAY_BE_OBJECT != 0 && (*opline).op2_type == IS_CONST {
                // RT_CONSTANT(opline, opline->op2)
                let zv = (opline as *const u8)
                    .add((*opline).op2.constant as i32 as isize as usize)
                    as *const zval;
                if z_type_p(zv) == IS_STRING {
                    // Z_STRVAL_P(RT_CONSTANT(opline,
                    // opline->op2))[0]
                    let strval = ((*zv).value.ptr as *const u8)
                        .add(ZEND_STRING_VAL_OFFSET)
                        as *const c_char;
                    if *strval != 0 {
                        return true;
                    }
                }
            }
        }
        ZEND_FETCH_DIM_FUNC_ARG | ZEND_FETCH_DIM_R | ZEND_FETCH_DIM_IS => {
            if (*opline).opcode == ZEND_FETCH_DIM_FUNC_ARG
                && (jit_globals.current_frame.is_null()
                    || (*(*jit_globals.current_frame).call).func.is_null()
                    || (*(*jit_globals.current_frame).call)._info
                        & TRACE_FRAME_MASK_LAST_SEND_BY_VAL
                        == 0)
            {
                return false;
            }
            /* break missing intentionally */
            return true;
        }
        ZEND_ISSET_ISEMPTY_DIM_OBJ => {
            if (*opline).extended_value & ZEND_ISEMPTY == 0 {
                return true;
            }
        }
        _ => {}
    }
    false
}

pub unsafe fn zend_jit_fetch_dim_read(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    ssa: *mut zend_ssa,
    ssa_op: *const zend_ssa_op,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_avoid_refcounting: bool,
    mut op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    mut res_info: u32,
    res_addr: zend_jit_addr,
    dim_type: u8,
) -> c_int {
    let orig_op1_addr: zend_jit_addr;
    let mut exit_addr: *const c_void = ::core::ptr::null();
    let mut not_found_exit_addr: *const c_void = ::core::ptr::null();
    let mut result_type_guard = false;
    let mut result_avoid_refcounting = false;
    let may_be_string: u32 = if (*opline).opcode != ZEND_FETCH_LIST_R {
        MAY_BE_STRING
    } else {
        0
    };
    let mut may_throw: c_int = 0;
    let mut if_type: ir_ref = IR_UNUSED;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut not_found_inputs: ir_ref = IR_UNUSED;

    // orig_op1_addr = OP1_ADDR(): OP_ADDR(opline,
    // op1_type, op1), ZEND_USE_ABS_CONST_ADDR == 0.
    orig_op1_addr = if (*opline).op1_type == IS_CONST {
        let zv = (opline as *const u8)
            .add((*opline).op1.constant as i32 as isize as usize)
            as *const zval;
        zend_addr_const_zval(zv)
    } else {
        zend_addr_mem_zval(ZREG_FP as i32, (*opline).op1.var as usize)
    };

    if (*opline).opcode != ZEND_FETCH_DIM_IS
        && jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE
        && !has_concrete_type(op1_info)
    {
        let exit_point =
            zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
        exit_addr = zend_jit_trace_get_exit_addr(exit_point);
        if exit_addr.is_null() {
            return 0;
        }
    }

    if res_info & MAY_BE_GUARD != 0
        && !jit_globals.current_frame.is_null()
        && op1_info & (MAY_BE_ANY | MAY_BE_UNDEF) == MAY_BE_ARRAY
    {
        if op2_info
            & ((MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF)
                - (MAY_BE_STRING | MAY_BE_LONG))
            == 0
        {
            result_type_guard = true;
            res_info &= !MAY_BE_GUARD;
            (*(*ssa).var_info.add((*ssa_op).result_def as usize)).type_ &=
                !MAY_BE_GUARD;
        }

        if (*opline).result_type & (IS_VAR | IS_TMP_VAR) != 0
            && ((*opline).opcode == ZEND_FETCH_LIST_R
                || (*opline).op1_type & (IS_VAR | IS_TMP_VAR) == 0
                || op1_avoid_refcounting)
            && res_info
                & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
                != 0
            && (*ssa_op.add(1)).op1_use == (*ssa_op).result_def
            && op2_info
                & ((MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF)
                    - (MAY_BE_STRING | MAY_BE_LONG))
                == 0
            && zend_jit_may_avoid_refcounting(opline.add(1), res_info)
        {
            result_avoid_refcounting = true;
            // ssa->var_info[ssa_op->result_def].
            // avoid_refcounting = 1 (raw bitfield byte,
            // see header note).
            let info = (*ssa).var_info.add((*ssa_op).result_def as usize);
            *((info as *mut u8).add(SSA_VAR_INFO_FLAGS_OFFSET)) |=
                SSA_VAR_INFO_AVOID_REFCOUNTING_BIT;
        }

        if (*opline).opcode == ZEND_FETCH_DIM_IS && res_info & MAY_BE_NULL == 0 {
            let mut flags: u32 = 0;
            let mut old_op1_info: u32 = 0;
            let old_info: u32;
            let stack = &raw mut (*jit_globals.current_frame).stack
                as *mut zend_jit_trace_stack;
            let exit_point: u32;

            if (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                && !op1_avoid_refcounting
            {
                flags |= ZEND_JIT_EXIT_FREE_OP1;
            }
            if (*opline).op2_type & (IS_VAR | IS_TMP_VAR) != 0
                && op2_info
                    & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT
                        | MAY_BE_RESOURCE)
                    != 0
            {
                flags |= ZEND_JIT_EXIT_FREE_OP2;
            }

            if op1_avoid_refcounting {
                old_op1_info =
                    stack_info(stack, ex_var_to_num((*opline).op1.var));
                set_stack_reg(
                    stack,
                    ex_var_to_num((*opline).op1.var),
                    ZREG_NONE,
                );
            }

            old_info =
                stack_info(stack, ex_var_to_num((*opline).result.var));
            set_stack_type(
                stack,
                ex_var_to_num((*opline).result.var),
                IS_NULL,
                false,
            );
            set_stack_reg_ex(
                stack,
                ex_var_to_num((*opline).result.var),
                ZREG_NONE,
                ZREG_TYPE_ONLY,
            );
            exit_point = zend_jit_trace_get_exit_point(opline.add(1), flags);
            set_stack_info(
                stack,
                ex_var_to_num((*opline).result.var),
                old_info,
            );
            not_found_exit_addr = zend_jit_trace_get_exit_addr(exit_point);
            if not_found_exit_addr.is_null() {
                return 0;
            }

            if op1_avoid_refcounting {
                set_stack_info(
                    stack,
                    ex_var_to_num((*opline).op1.var),
                    old_op1_info,
                );
            }
        }
    }

    if op1_info & MAY_BE_REF != 0 {
        let mut ref_ = jit_zval_addr(jit, op1_addr);
        ref_ = jit_zval_deref_ref(jit, ref_);
        op1_addr = zend_addr_ref_zval(ref_);
    }

    if op1_info & MAY_BE_ARRAY != 0 {
        let ht_ref: ir_ref;
        // ir_refs_init(found_inputs/found_vals, 10):
        // 48-byte stack buffers.
        let mut found_inputs_buf = [0u64; 6];
        let mut found_vals_buf = [0u64; 6];
        let found_inputs = found_inputs_buf.as_mut_ptr() as *mut ir_refs;
        let found_vals = found_vals_buf.as_mut_ptr() as *mut ir_refs;
        (*found_inputs).count = 0;
        (*found_inputs).limit = 10;
        (*found_vals).count = 0;
        (*found_vals).limit = 10;

        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_ARRAY) != 0 {
            if !exit_addr.is_null()
                && op1_info & (MAY_BE_OBJECT | may_be_string) == 0
            {
                jit_guard_z_type(jit, op1_addr, IS_ARRAY, exit_addr);
            } else {
                if_type = jit_if_z_type(jit, op1_addr, IS_ARRAY);
                _ir_if_true(jctx(jit), if_type);
            }
        }

        ht_ref = jit_z_ptr(jit, op1_addr);

        if op2_info
            & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_STRING))
            != 0
            || ((*opline).opcode != ZEND_FETCH_DIM_IS
                && jit_globals.trigger != ZEND_JIT_ON_HOT_TRACE)
        {
            may_throw = 1;
        }

        if zend_jit_fetch_dimension_address_inner(
            jit,
            opline,
            if (*opline).opcode != ZEND_FETCH_DIM_IS {
                BP_VAR_R
            } else {
                BP_VAR_IS
            },
            op1_info,
            op2_info,
            op2_addr,
            op2_range,
            dim_type,
            ::core::ptr::null(),
            not_found_exit_addr,
            exit_addr,
            result_type_guard,
            ht_ref,
            found_inputs,
            found_vals,
            &mut end_inputs,
            &mut not_found_inputs,
        ) == 0
        {
            return 0;
        }

        if (*found_inputs).count != 0 {
            let ref_: ir_ref;
            let mut val_addr: zend_jit_addr;

            _ir_merge_n(
                jctx(jit),
                (*found_inputs).count as ir_ref,
                (*found_inputs).refs.as_mut_ptr(),
            );
            ref_ = _ir_phi_n(
                jctx(jit),
                IR_ADDR as ir_type,
                (*found_vals).count as ir_ref,
                (*found_vals).refs.as_mut_ptr(),
            );
            val_addr = zend_addr_ref_zval(ref_);

            if result_type_guard {
                let type_ = concrete_type(res_info) as u8;
                let mut flags: u32 = 0;

                if (*opline).opcode != ZEND_FETCH_LIST_R
                    && (*opline).op1_type & (IS_VAR | IS_TMP_VAR) != 0
                    && !op1_avoid_refcounting
                {
                    flags |= ZEND_JIT_EXIT_FREE_OP1;
                }
                if (*opline).op2_type & (IS_VAR | IS_TMP_VAR) != 0
                    && op2_info
                        & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT
                            | MAY_BE_RESOURCE)
                        != 0
                {
                    flags |= ZEND_JIT_EXIT_FREE_OP2;
                }

                val_addr = zend_jit_guard_fetch_result_type(
                    jit,
                    opline,
                    val_addr,
                    type_,
                    op1_info & MAY_BE_ARRAY_OF_REF != 0,
                    flags,
                    op1_avoid_refcounting,
                );
                if val_addr == 0 {
                    return 0;
                }

                if not_found_inputs != 0 {
                    not_found_inputs =
                        _ir_end_list(jctx(jit), not_found_inputs);
                    _ir_merge_list(jctx(jit), not_found_inputs);
                }

                // ZVAL_COPY
                jit_zval_copy(
                    jit,
                    res_addr,
                    -1i32 as u32,
                    val_addr,
                    res_info,
                    !result_avoid_refcounting,
                );
                if z_mode(res_addr) != IS_REG {
                } else if zend_jit_store_var_if_necessary(
                    jit,
                    (*opline).result.var as c_int,
                    res_addr,
                    res_info,
                ) == 0
                {
                    return 0;
                }
            } else if op1_info & MAY_BE_ARRAY_OF_REF != 0 {
                // ZVAL_COPY_DEREF
                let type_info = jit_z_type_info(jit, val_addr);
                if zend_jit_zval_copy_deref(jit, res_addr, val_addr, type_info)
                    == 0
                {
                    return 0;
                }
            } else {
                // ZVAL_COPY
                jit_zval_copy(
                    jit,
                    res_addr,
                    -1i32 as u32,
                    val_addr,
                    res_info,
                    true,
                );
            }

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else if not_found_inputs != 0 {
            _ir_merge_list(jctx(jit), not_found_inputs);
            jit_set_z_type_info(jit, res_addr, IS_NULL as u32);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else if end_inputs == 0 && ctx_control(jctx(jit)) != 0 {
            end_inputs = _ir_end_list(jctx(jit), end_inputs); /* dead code */
        }
    }

    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_ARRAY) != 0 {
        if if_type != 0 {
            _ir_if_false_cold(jctx(jit), if_type);
            if_type = IS_UNDEF as ir_ref;
        }

        if (*opline).opcode != ZEND_FETCH_LIST_R
            && op1_info & MAY_BE_STRING != 0
        {
            let str_ref: ir_ref;

            may_throw = 1;
            if op1_info
                & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_ARRAY | MAY_BE_STRING))
                != 0
            {
                if !exit_addr.is_null() && op1_info & MAY_BE_OBJECT == 0 {
                    jit_guard_z_type(jit, op1_addr, IS_STRING, exit_addr);
                } else {
                    if_type = jit_if_z_type(jit, op1_addr, IS_STRING);
                    _ir_if_true(jctx(jit), if_type);
                }
            }
            jit_set_ex_opline(jit, opline);
            str_ref = jit_z_ptr(jit, op1_addr);
            if (*opline).opcode != ZEND_FETCH_DIM_IS {
                let ref_: ir_ref;

                if op2_info & (MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_GUARD)
                    == MAY_BE_LONG
                {
                    // ir_CALL_2(IR_ADDR, ir_CONST_FC_FUNC(
                    // zend_jit_fetch_dim_str_offset_r_
                    // helper), str_ref, jit_Z_LVAL(jit,
                    // op2_addr)) right-to-left.
                    let arg2 = jit_z_lval(jit, op2_addr);
                    let func = jit_const_func(
                        jit,
                        zend_jit_fetch_dim_str_offset_r_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        func,
                        str_ref,
                        arg2,
                    );
                } else {
                    // ir_CALL_2 right-to-left, as above.
                    let arg2 = jit_zval_addr(jit, op2_addr);
                    let func = jit_const_func(
                        jit,
                        zend_jit_fetch_dim_str_r_helper as usize,
                        IR_FASTCALL_FUNC,
                    );
                    ref_ = _ir_call_2(
                        jctx(jit),
                        IR_ADDR as ir_type,
                        func,
                        str_ref,
                        arg2,
                    );
                }
                jit_set_z_ptr(jit, res_addr, ref_);
                jit_set_z_type_info(jit, res_addr, IS_STRING as u32);
            } else {
                // ir_CALL_3(IR_VOID, ir_CONST_FC_FUNC(
                // zend_jit_fetch_dim_str_is_helper),
                // str_ref, jit_ZVAL_ADDR(jit, op2_addr),
                // jit_ZVAL_ADDR(jit, res_addr))
                // right-to-left.
                let arg3 = jit_zval_addr(jit, res_addr);
                let arg2 = jit_zval_addr(jit, op2_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_str_is_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(
                    jctx(jit),
                    IR_VOID as ir_type,
                    func,
                    str_ref,
                    arg2,
                    arg3,
                );
            }
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }

        if op1_info & MAY_BE_OBJECT != 0 {
            let arg2: ir_ref;

            if if_type != 0 {
                _ir_if_false_cold(jctx(jit), if_type);
                if_type = IS_UNDEF as ir_ref;
            }

            may_throw = 1;
            if op1_info
                & ((MAY_BE_ANY | MAY_BE_UNDEF)
                    - (MAY_BE_ARRAY | MAY_BE_OBJECT | may_be_string))
                != 0
            {
                if !exit_addr.is_null() {
                    jit_guard_z_type(jit, op1_addr, IS_OBJECT, exit_addr);
                } else {
                    if_type = jit_if_z_type(jit, op1_addr, IS_OBJECT);
                    _ir_if_true(jctx(jit), if_type);
                }
            }

            jit_set_ex_opline(jit, opline);
            if (*opline).op2_type == IS_CONST
                && (*((opline as *const u8)
                    .add((*opline).op2.constant as i32 as isize as usize)
                    as *const zval))
                    .u2
                    == ZEND_EXTRA_VALUE
            {
                // Z_EXTRA_P(RT_CONSTANT(opline,
                // opline->op2)) == ZEND_EXTRA_VALUE
                debug_assert!(z_mode(op2_addr) == IS_CONST_ZVAL);
                // arg2 = ir_CONST_ADDR(Z_ZV(op2_addr)+1)
                arg2 = jit_const_addr(jit, z_zv(op2_addr).add(1) as usize);
            } else {
                arg2 = jit_zval_addr(jit, op2_addr);
            }

            if (*opline).opcode != ZEND_FETCH_DIM_IS {
                // ir_CALL_3(IR_VOID, ir_CONST_FC_FUNC(
                // zend_jit_fetch_dim_obj_r_helper),
                // jit_ZVAL_ADDR(jit, op1_addr), arg2,
                // jit_ZVAL_ADDR(jit, res_addr))
                // right-to-left.
                let arg3 = jit_zval_addr(jit, res_addr);
                let arg1 = jit_zval_addr(jit, op1_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_obj_r_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(
                    jctx(jit),
                    IR_VOID as ir_type,
                    func,
                    arg1,
                    arg2,
                    arg3,
                );
            } else {
                // ir_CALL_3 right-to-left, as above.
                let arg3 = jit_zval_addr(jit, res_addr);
                let arg1 = jit_zval_addr(jit, op1_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_obj_is_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(
                    jctx(jit),
                    IR_VOID as ir_type,
                    func,
                    arg1,
                    arg2,
                    arg3,
                );
            }

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }

        if op1_info
            & ((MAY_BE_ANY | MAY_BE_UNDEF)
                - (MAY_BE_ARRAY | MAY_BE_OBJECT | may_be_string))
            != 0
            && (exit_addr.is_null()
                || op1_info & (MAY_BE_ARRAY | MAY_BE_OBJECT | may_be_string)
                    == 0)
        {
            if if_type != 0 {
                _ir_if_false_cold(jctx(jit), if_type);
                if_type = IS_UNDEF as ir_ref;
            }

            if ((*opline).opcode != ZEND_FETCH_DIM_IS
                && op1_info & MAY_BE_UNDEF != 0)
                || op2_info & MAY_BE_UNDEF != 0
            {
                jit_set_ex_opline(jit, opline);
                if (*opline).opcode != ZEND_FETCH_DIM_IS
                    && op1_info & MAY_BE_UNDEF != 0
                {
                    may_throw = 1;
                    let t = jit_z_type(jit, op1_addr);
                    zend_jit_type_check_undef(
                        jit,
                        t,
                        (*opline).op1.var,
                        ::core::ptr::null(),
                        false,
                        true,
                        false,
                    );
                }

                if op2_info & MAY_BE_UNDEF != 0 {
                    may_throw = 1;
                    let t = jit_z_type(jit, op2_addr);
                    zend_jit_type_check_undef(
                        jit,
                        t,
                        (*opline).op2.var,
                        ::core::ptr::null(),
                        false,
                        true,
                        false,
                    );
                }
            }

            if (*opline).opcode != ZEND_FETCH_DIM_IS {
                let ref_: ir_ref;

                may_throw = 1;
                if op1_info & MAY_BE_UNDEF != 0 || op2_info & MAY_BE_UNDEF != 0
                {
                    ref_ = jit_zval_addr(jit, orig_op1_addr);
                } else {
                    jit_set_ex_opline(jit, opline);
                    ref_ = jit_zval_addr(jit, op1_addr);
                }
                if (*opline).opcode == ZEND_FETCH_LIST_R {
                    // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
                    // zend_jit_invalid_array_use), ref)
                    // right-to-left.
                    let func = jit_const_func(
                        jit,
                        zend_jit_invalid_array_use as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
                } else {
                    // ir_CALL_1 right-to-left, as above.
                    let func = jit_const_func(
                        jit,
                        zend_jit_invalid_array_access as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_1(jctx(jit), IR_VOID as ir_type, func, ref_);
                }
            }

            jit_set_z_type_info(jit, res_addr, IS_NULL as u32);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    }

    if end_inputs != 0 {
        _ir_merge_list(jctx(jit), end_inputs);

        // #ifdef ZEND_JIT_USE_RC_INFERENCE (defined)
        if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0
            && op1_info & MAY_BE_OBJECT != 0
        {
            /* Magic offsetGet() may increase refcount of the key */
            op2_info |= MAY_BE_RCN;
        }
        // #endif

        if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0 {
            if op2_info & MAY_HAVE_DTOR != 0 && op2_info & MAY_BE_RC1 != 0 {
                may_throw = 1;
            }
            jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);
        }
        if (*opline).opcode != ZEND_FETCH_LIST_R && !op1_avoid_refcounting {
            if (*opline).op1_type & (IS_TMP_VAR | IS_VAR) != 0 {
                if op1_info & MAY_HAVE_DTOR != 0 && op1_info & MAY_BE_RC1 != 0
                {
                    may_throw = 1;
                }
                jit_free_op(
                    jit,
                    (*opline).op1_type,
                    (*opline).op1,
                    op1_info,
                    opline,
                );
            }
        }

        if may_throw != 0 {
            zend_jit_check_exception(jit);
        }
    } else if op1_info & (MAY_BE_ANY | MAY_BE_UNDEF) != 0 {
        _ir_begin(jctx(jit), IR_UNUSED); /* unreachable tail */
    }

    1
}

pub unsafe fn zend_jit_prepare_array_update(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info_ptr: *mut u32,
    mut op1_addr: zend_jit_addr,
    if_type: *mut ir_ref,
    ht_ref: *mut ir_ref,
    may_throw: *mut c_int,
) -> zend_jit_addr {
    let mut ref_: ir_ref = IR_UNUSED;
    let mut array_reference_end: ir_ref = IR_UNUSED;
    let mut array_reference_ref: ir_ref = IR_UNUSED;
    // ir_refs_init(array_inputs/array_values, 4):
    // 24-byte stack buffers.
    let mut array_inputs_buf = [0u64; 3];
    let mut array_values_buf = [0u64; 3];
    let array_inputs = array_inputs_buf.as_mut_ptr() as *mut ir_refs;
    let array_values = array_values_buf.as_mut_ptr() as *mut ir_refs;
    let mut op1_info: u32 = *op1_info_ptr;
    (*array_inputs).count = 0;
    (*array_inputs).limit = 4;
    (*array_values).count = 0;
    (*array_values).limit = 4;

    ref_ = jit_zval_addr(jit, op1_addr);
    if op1_info & MAY_BE_REF != 0 {
        let if_reference: ir_ref;
        let if_array: ir_ref;
        let end1: ir_ref;
        let ref2: ir_ref;

        *may_throw = 1;
        if_reference = jit_if_z_type(jit, op1_addr, IS_REFERENCE);
        _ir_if_false(jctx(jit), if_reference);
        end1 = _ir_end(jctx(jit));
        _ir_if_true_cold(jctx(jit), if_reference);
        // array_reference_ref = ir_ADD_OFFSET(
        // jit_Z_PTR_ref(jit, ref),
        // offsetof(zend_reference, val))
        let ptr = jit_z_ptr_ref(jit, ref_);
        array_reference_ref = jit_add_offset(jit, ptr, ZEND_REFERENCE_VAL_OFFSET);
        // if_array = jit_if_Z_TYPE_ref(jit,
        // array_reference_ref, ir_CONST_U8(IS_ARRAY))
        // right-to-left: ir_CONST_U8 first.
        let c = ir_const_u8(jctx(jit), IS_ARRAY);
        if_array = jit_if_z_type_ref(jit, array_reference_ref, c);
        _ir_if_true(jctx(jit), if_array);
        array_reference_end = _ir_end(jctx(jit));
        _ir_if_false_cold(jctx(jit), if_array);
        if (*opline).opcode != ZEND_FETCH_DIM_RW
            && (*opline).opcode != ZEND_ASSIGN_DIM_OP
        {
            jit_set_ex_opline(jit, opline);
        }
        // ref2 = ir_CALL_1(IR_ADDR, ir_CONST_FC_FUNC(
        // zend_jit_prepare_assign_dim_ref), ref)
        // right-to-left.
        let func = jit_const_func(
            jit,
            zend_jit_prepare_assign_dim_ref as usize,
            IR_FASTCALL_FUNC,
        );
        ref2 = _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, ref_);
        // ir_GUARD(ref2, jit_STUB_ADDR(jit,
        // jit_stub_exception_handler_undef))
        // right-to-left.
        let stub = jit_stub_addr(
            jit,
            jit_stub_id::jit_stub_exception_handler_undef,
        );
        _ir_guard(jctx(jit), ref2, stub);

        merge_with(jit, end1); // ir_MERGE_WITH(end1)
        ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref2, ref_);
        op1_addr = zend_addr_ref_zval(ref_);
    }

    if op1_info & MAY_BE_ARRAY != 0 {
        let mut op1_ref: ir_ref = ref_;

        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_ARRAY) != 0 {
            *if_type = jit_if_z_type(jit, op1_addr, IS_ARRAY);
            _ir_if_true(jctx(jit), *if_type);
        }
        if array_reference_end != 0 {
            merge_with(jit, array_reference_end);
            // ir_MERGE_WITH(array_reference_end)
            op1_ref = _ir_phi_2(
                jctx(jit),
                IR_ADDR as ir_type,
                ref_,
                array_reference_ref,
            );
        }
        // JIT: SEPARATE_ARRAY()
        ref_ = jit_z_ptr_ref(jit, op1_ref);
        if rc_may_be_n(op1_info) {
            if rc_may_be_1(op1_info) {
                // ir_ref if_refcount_1 = ir_IF(ir_EQ(
                // jit_GC_REFCOUNT(jit, ref),
                // ir_CONST_U32(1))) right-to-left.
                let c = ir_const_u32(jctx(jit), 1);
                let rc = jit_gc_refcount(jit, ref_);
                let eq = cmpop(jit, IR_EQ, rc, c);
                let if_refcount_1 = _ir_if(jctx(jit), eq);
                _ir_if_true(jctx(jit), if_refcount_1);
                ir_refs_add(array_inputs, _ir_end(jctx(jit)));
                ir_refs_add(array_values, ref_);
                _ir_if_false(jctx(jit), if_refcount_1);
            }
            // ref = ir_CALL_1(IR_ADDR, ir_CONST_FC_FUNC(
            // zend_jit_zval_array_dup), op1_ref)
            // right-to-left.
            let func = jit_const_func(
                jit,
                zend_jit_zval_array_dup as usize,
                IR_FASTCALL_FUNC,
            );
            ref_ = _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, op1_ref);
        }
        if (*array_inputs).count != 0
            || op1_info & (MAY_BE_UNDEF | MAY_BE_NULL) != 0
        {
            ir_refs_add(array_inputs, _ir_end(jctx(jit)));
            ir_refs_add(array_values, ref_);
        }
    }

    if op1_info & (MAY_BE_UNDEF | MAY_BE_NULL) != 0 {
        if *if_type != 0 {
            _ir_if_false_cold(jctx(jit), *if_type);
            *if_type = IR_UNUSED;
        }
        if op1_info & (MAY_BE_ANY - (MAY_BE_NULL | MAY_BE_ARRAY)) != 0 {
            // *if_type = ir_IF(ir_LE(jit_Z_TYPE(jit,
            // op1_addr), ir_CONST_U8(IS_NULL)))
            // right-to-left.
            let c = ir_const_u8(jctx(jit), IS_NULL);
            let t = jit_z_type(jit, op1_addr);
            let le = cmpop(jit, IR_LE, t, c);
            *if_type = _ir_if(jctx(jit), le);
            _ir_if_true(jctx(jit), *if_type);
        }
        if op1_info & MAY_BE_UNDEF != 0
            && ((*opline).opcode == ZEND_FETCH_DIM_RW
                || (*opline).opcode == ZEND_ASSIGN_DIM_OP)
        {
            let mut end1: ir_ref = IR_UNUSED;

            *may_throw = 1;
            if op1_info & MAY_BE_NULL != 0 {
                // ir_ref if_def = ir_IF(jit_Z_TYPE(jit,
                // op1_addr))
                let t = jit_z_type(jit, op1_addr);
                let if_def = _ir_if(jctx(jit), t);
                _ir_if_true(jctx(jit), if_def);
                end1 = _ir_end(jctx(jit));
                _ir_if_false(jctx(jit), if_def);
            }
            // ir_CALL_1(IR_VOID, ir_CONST_FC_FUNC(
            // zend_jit_undefined_op_helper),
            // ir_CONST_U32(opline->op1.var))
            // right-to-left.
            let c = ir_const_u32(jctx(jit), (*opline).op1.var);
            let func = jit_const_func(
                jit,
                zend_jit_undefined_op_helper as usize,
                IR_FASTCALL_FUNC,
            );
            _ir_call_1(jctx(jit), IR_VOID as ir_type, func, c);
            if end1 != 0 {
                merge_with(jit, end1); // ir_MERGE_WITH(end1)
            }
        }
        // JIT: ZVAL_ARR(container, zend_new_array(8));
        // ref = ir_CALL_1(IR_ADDR, jit_STUB_FUNC_ADDR(
        // jit, jit_stub_new_array, IR_FASTCALL_FUNC),
        // jit_ZVAL_ADDR(jit, op1_addr))
        // right-to-left.
        let arg1 = jit_zval_addr(jit, op1_addr);
        let func = jit_stub_func_addr(
            jit,
            jit_stub_id::jit_stub_new_array,
            IR_FASTCALL_FUNC,
        );
        ref_ = _ir_call_1(jctx(jit), IR_ADDR as ir_type, func, arg1);
        if (*array_inputs).count != 0 {
            ir_refs_add(array_inputs, _ir_end(jctx(jit)));
            ir_refs_add(array_values, ref_);
        }
        op1_info &= !(MAY_BE_UNDEF | MAY_BE_NULL);
        op1_info |= MAY_BE_ARRAY | MAY_BE_RC1;
        *op1_info_ptr = op1_info;
    }

    if (*array_inputs).count != 0 {
        _ir_merge_n(
            jctx(jit),
            (*array_inputs).count as ir_ref,
            (*array_inputs).refs.as_mut_ptr(),
        );
        ref_ = _ir_phi_n(
            jctx(jit),
            IR_ADDR as ir_type,
            (*array_values).count as ir_ref,
            (*array_values).refs.as_mut_ptr(),
        );
    }

    *ht_ref = ref_;
    op1_addr
}
// ---- zend_jit_ir.c:13051-13596 (chunk 11 part B:
// zend_jit_fetch_dim, zend_jit_isset_isempty_dim,
// zend_jit_assign_dim) ----
//
// NEEDS EXTERNAL ITEMS (referenced below by the
// module's naming convention, definitions to be
// supplied by the integrator -- nothing is defined
// in this part):
// New constants (measured in php-src headers):
//   ZEND_FETCH_DIM_W: u8 = 84
//     (zend_vm_opcodes.h:207)
//   ZEND_FETCH_DIM_RW: u8 = 87
//     (zend_vm_opcodes.h:210)
//   ZEND_FETCH_DIM_UNSET: u8 = 96
//     (zend_vm_opcodes.h:219)
//   ZEND_FETCH_LIST_W: u8 = 155
//     (zend_vm_opcodes.h:278)
//   ZEND_ISEMPTY: u32 = 1 << 0
//     (zend_compile.h:1100; compared against
//     (*opline).extended_value, a u32)
//   ZEND_EXTRA_VALUE: u32 = 1
//     (zend_compile.h:853; Z_EXTRA_P(zv) is
//     (*zv).u2, zend_types.h:728-729, and the
//     module's zval view has u2: u32)
//   MAY_HAVE_DTOR: u32 = MAY_BE_OBJECT
//     | MAY_BE_RESOURCE | MAY_BE_ARRAY_OF_ARRAY
//     | MAY_BE_ARRAY_OF_OBJECT
//     | MAY_BE_ARRAY_OF_RESOURCE
//     (Optimizer/zend_inference.h:35-37; all five
//     MAY_BE_* already exist in the module)
// Import addition in the module's
// crate::ext_opcache_jit_ir use list: _ir_call_4
// (ir_CALL_4; _ir_call/_call_1/_call_2/_call_3,
// _ir_if/_if_true/_if_false/_if_false_cold, _ir_end,
// _ir_end_list (assigns back), _ir_merge_list,
// _ir_merge_n, _ir_phi_n, ir_const_u32, IR_ADDR/
// IR_I32/IR_VOID/IR_NULL/IR_UNUSED are already
// imported; ir_CONST_ADDR is jit_const_addr,
// ir_CONST_FC_FUNC is jit_const_func with
// IR_FASTCALL_FUNC, ir_CONST_U32 is ir_const_u32,
// ir_MERGE_WITH is merge_with, jit_EG(field) is
// jit_eg(jit, EG_<FIELD>_OFFSET),
// jit_STUB_FUNC_ADDR(jit, jit_stub_cannot_add_
// element, IR_FASTCALL_FUNC) is jit_stub_func_addr
// with jit_stub_id::jit_stub_cannot_add_element,
// and the jit_* helpers are the module's
// jit_set_ex_opline/jit_zval_addr/jit_z_type/
// jit_z_ptr/jit_set_z_ptr/jit_set_z_type_info/
// jit_if_z_type/jit_zval_deref_ref/jit_free_op/
// jit_guard_not_z_type/jit_side_exit).
// New extern "C" (real Zend symbols; signatures
// from the php-src headers):
//   fn zend_hash_next_index_insert(
//     ht: *mut HashTable, pData: *mut zval)
//     -> *mut zval (zend_hash.h:150; only its
//     address is taken as an IR constant here)
//   fn zend_array_element_type(t1: u32,
//     op_type: u8, write: c_int, insert: c_int)
//     -> u32 (Optimizer/zend_inference.h:224;
//     called at JIT-compile time in
//     zend_jit_assign_dim)
// Deferred helpers (only their addresses are taken
// as IR constants, never called at JIT-compile time
// here; loud abort stubs via jit_deferred_abort!
// until the zend_jit_helpers.c chunk; all static
// there):
//   zend_jit_fetch_dim_obj_w_helper
//     (zend_jit_helpers.c:1630)
//   zend_jit_fetch_dim_obj_rw_helper
//     (zend_jit_helpers.c:1635)
//   zend_jit_assign_dim_helper
//     (zend_jit_helpers.c:1659)
//   zend_jit_isset_dim_helper
//     (zend_jit_helpers.c:1918)
// Already in the module, no new declaration:
// zend_jit_undefined_op_helper (existing abort
// stub), zend_jit_fetch_dimension_address_inner
// (chunk 10; its result_type_guard parameter is
// bool, so the C 0 is passed as false, and the
// NULL found_vals/not_found_inputs are null_mut),
// zend_jit_simple_assign /
// zend_jit_assign_to_variable_call /
// zend_jit_assign_to_variable (var_def_info -1 is
// -1i32 as u32, check_exception 0 is false, the
// ref_addr 0 is zend_jit_addr 0),
// zend_jit_update_regs, zend_jit_check_exception,
// zend_jit_check_exception_undef_result,
// _zend_jit_add_predecessor_ref (target_label/
// target_label2 are uint32_t in C, cast to c_int
// for its b parameter, as elsewhere in the
// module), zend_jit_trace_get_exit_point (module
// stub returning u32) / zend_jit_trace_get_exit_
// addr, jit_globals.trigger (JIT_G(trigger)),
// EG_UNINITIALIZED_ZVAL_OFFSET, BP_VAR_W/
// BP_VAR_RW/BP_VAR_UNSET/BP_JIT_IS, IS_CONST/
// IS_TMP_VAR/IS_VAR/IS_UNUSED/IS_NULL/IS_FALSE/
// IS_TRUE/IS_ARRAY/IS_INDIRECT, MAY_BE_* incl.
// MAY_BE_RCN, ZEND_JMPZ/ZEND_JMPNZ,
// ZEND_JIT_ON_HOT_TRACE, ZEND_JIT_EXIT_TO_VM,
// ZREG_FP, zend_addr_mem_zval/zend_addr_ref_zval,
// z_mode/z_zv, ir_refs_add.
// From part A of this chunk (same names, called
// directly): zend_jit_prepare_array_update(jit,
// opline, &mut op1_info, op1_addr, &mut if_type,
// &mut ht_ref, &mut may_throw) -> zend_jit_addr,
// matching the C signature (uint32_t*, ir_ref*,
// ir_ref*, int* out-params, may_throw c_int here).
// RT_CONSTANT(opline, opline->op2) is inlined
// opline-relative as in chunks 5-10; Z_ZV(addr)+1
// is z_zv(addr).add(1). ZEND_JIT_USE_RC_INFERENCE
// is defined (zend_jit.c:57), so the three
// #ifdef blocks are kept as plain code, as
// elsewhere in the module.
// Evaluation order: nested builder macros follow
// the module's gcc right-to-left convention (the
// jit_EG argument before ir_CONST_FC_FUNC in
// ir_CALL_2, the res/op1 jit_ZVAL_ADDR arguments
// before ir_CONST_FC_FUNC in ir_CALL_3, the op3/op1
// jit_ZVAL_ADDR arguments before ir_CONST_FC_FUNC
// in ir_CALL_4, ir_CONST_U32 before
// ir_CONST_FC_FUNC in ir_CALL_1).
// Open points / preserved upstream quirks:
//   - ht_ref is uninitialised in C in both
//     zend_jit_fetch_dim and zend_jit_assign_dim
//     (filled by zend_jit_prepare_array_update
//     through the pointer); initialised to
//     IR_UNUSED here.
//   - zend_jit_fetch_dim's non-array switch has
//     the ZEND_FETCH_DIM_UNSET case commented out
//     upstream (with a stray "|" in the comment);
//     preserved verbatim, so UNSET hits
//     ZEND_UNREACHABLE there.
//   - zend_jit_isset_isempty_dim asserts
//     !(extended_value & ZEND_ISEMPTY) at entry
//     yet still carries both empty() branches as
//     ZEND_UNREACHABLE with the TODO comments;
//     preserved verbatim.
//   - zend_jit_isset_isempty_dim merges
//     false_inputs unconditionally on the false
//     path (even when it is IR_UNUSED); preserved.

pub unsafe fn zend_jit_fetch_dim(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    mut op1_addr: zend_jit_addr,
    mut op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    res_addr: zend_jit_addr,
    dim_type: u8,
) -> c_int {
    let mut may_throw: c_int = 0;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut ref_: ir_ref;
    let mut if_type: ir_ref = IR_UNUSED;
    let mut ht_ref: ir_ref = IR_UNUSED;

    if (*opline).opcode == ZEND_FETCH_DIM_RW {
        jit_set_ex_opline(jit, opline);
    }

    op1_addr = zend_jit_prepare_array_update(
        jit,
        opline,
        &mut op1_info,
        op1_addr,
        &mut if_type,
        &mut ht_ref,
        &mut may_throw,
    );

    if op1_info & MAY_BE_ARRAY != 0 {
        // ir_refs_init(found_inputs/found_vals, 8):
        // alloca(ir_refs_size(8)) = 40-byte stack
        // buffers.
        let mut found_inputs_buf = [0u64; 5];
        let mut found_vals_buf = [0u64; 5];
        let found_inputs = found_inputs_buf.as_mut_ptr() as *mut ir_refs;
        let found_vals = found_vals_buf.as_mut_ptr() as *mut ir_refs;
        (*found_inputs).count = 0;
        (*found_inputs).limit = 8;
        (*found_vals).count = 0;
        (*found_vals).limit = 8;

        if (*opline).op2_type == IS_UNUSED {
            let if_ok: ir_ref;

            may_throw = 1;
            // JIT:var_ptr = zend_hash_next_index_insert(Z_ARRVAL_P(container), &EG(uninitialized_zval));
            // ir_CALL_2 arguments evaluate
            // right-to-left: jit_EG before
            // ir_CONST_FC_FUNC.
            let eg = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
            let func = jit_const_func(
                jit,
                zend_hash_next_index_insert as usize,
                IR_FASTCALL_FUNC,
            );
            ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, eg);

            // JIT: if (UNEXPECTED(!var_ptr)) {
            if_ok = _ir_if(jctx(jit), ref_);
            _ir_if_false_cold(jctx(jit), if_ok);
            if (*opline).opcode != ZEND_FETCH_DIM_RW {
                jit_set_ex_opline(jit, opline);
            }
            let stub = jit_stub_func_addr(
                jit,
                jit_stub_id::jit_stub_cannot_add_element,
                IR_FASTCALL_FUNC,
            );
            _ir_call(jctx(jit), IR_VOID as ir_type, stub);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);

            _ir_if_true(jctx(jit), if_ok);
            jit_set_z_ptr(jit, res_addr, ref_);
            jit_set_z_type_info(jit, res_addr, IS_INDIRECT as u32);

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        } else {
            let type_: u32;

            match (*opline).opcode {
                ZEND_FETCH_DIM_W | ZEND_FETCH_LIST_W => {
                    type_ = BP_VAR_W;
                }
                ZEND_FETCH_DIM_RW => {
                    may_throw = 1;
                    type_ = BP_VAR_RW;
                }
                ZEND_FETCH_DIM_UNSET => {
                    type_ = BP_VAR_UNSET;
                }
                _ => unreachable!(), // ZEND_UNREACHABLE()
            }

            if op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_STRING)) != 0 {
                may_throw = 1;
            }
            if zend_jit_fetch_dimension_address_inner(
                jit,
                opline,
                type_,
                op1_info,
                op2_info,
                op2_addr,
                op2_range,
                dim_type,
                ::core::ptr::null(),
                ::core::ptr::null(),
                ::core::ptr::null(),
                false,
                ht_ref,
                found_inputs,
                found_vals,
                &mut end_inputs,
                ::core::ptr::null_mut(),
            ) == 0
            {
                return 0;
            }

            if type_ == BP_VAR_RW
                || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - (MAY_BE_LONG | MAY_BE_STRING)) != 0
            {
                if end_inputs != 0 {
                    _ir_merge_list(jctx(jit), end_inputs);
                    jit_set_z_type_info(jit, res_addr, IS_NULL as u32);
                    end_inputs = _ir_end(jctx(jit));
                }
            } else if op2_info & (MAY_BE_ANY | MAY_BE_UNDEF) == 0 {
                /* impossible dead path */
                end_inputs = _ir_end(jctx(jit));
            } else {
                debug_assert!(end_inputs == IR_UNUSED);
            }

            if (*found_inputs).count != 0 {
                _ir_merge_n(
                    jctx(jit),
                    (*found_inputs).count as ir_ref,
                    (*found_inputs).refs.as_mut_ptr(),
                );
                ref_ = _ir_phi_n(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    (*found_vals).count as ir_ref,
                    (*found_vals).refs.as_mut_ptr(),
                );
                jit_set_z_ptr(jit, res_addr, ref_);
                jit_set_z_type_info(jit, res_addr, IS_INDIRECT as u32);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        }
    }

    if op1_info & (MAY_BE_ANY - MAY_BE_ARRAY) != 0 {
        let arg2: ir_ref;

        may_throw = 1;

        if if_type != 0 {
            _ir_if_false(jctx(jit), if_type);
            if_type = IR_UNUSED;
        }

        if (*opline).opcode != ZEND_FETCH_DIM_RW {
            jit_set_ex_opline(jit, opline);
        }

        if (*opline).op2_type == IS_UNUSED {
            arg2 = IR_NULL;
        } else if (*opline).op2_type == IS_CONST
            && (*((opline as *const u8)
                .add((*opline).op2.constant as i32 as isize as usize)
                as *const zval))
                .u2
                == ZEND_EXTRA_VALUE
        {
            debug_assert!(z_mode(op2_addr) == IS_CONST_ZVAL);
            arg2 = jit_const_addr(jit, z_zv(op2_addr).add(1) as usize);
        } else {
            arg2 = jit_zval_addr(jit, op2_addr);
        }

        match (*opline).opcode {
            ZEND_FETCH_DIM_W | ZEND_FETCH_LIST_W => {
                // ir_CALL_3 arguments evaluate
                // right-to-left: res/op1 jit_ZVAL_ADDR
                // before ir_CONST_FC_FUNC.
                let res = jit_zval_addr(jit, res_addr);
                let op1 = jit_zval_addr(jit, op1_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_obj_w_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(jctx(jit), IR_VOID as ir_type, func, op1, arg2, res);
            }
            ZEND_FETCH_DIM_RW => {
                let res = jit_zval_addr(jit, res_addr);
                let op1 = jit_zval_addr(jit, op1_addr);
                let func = jit_const_func(
                    jit,
                    zend_jit_fetch_dim_obj_rw_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_3(jctx(jit), IR_VOID as ir_type, func, op1, arg2, res);
            }
//			case ZEND_FETCH_DIM_UNSET:
//				|	EXT_CALL zend_jit_fetch_dim_obj_unset_helper, r0
//				break;
            _ => unreachable!(), // ZEND_UNREACHABLE()
        }

        if op1_info & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_ARRAY) != 0 {
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    }

    // #ifdef ZEND_JIT_USE_RC_INFERENCE
    if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0
        && op1_info
            & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_ARRAY | MAY_BE_OBJECT)
            != 0
    {
        /* ASSIGN_DIM may increase refcount of the key */
        op2_info |= MAY_BE_RCN;
    }

    if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0
        && op2_info & MAY_HAVE_DTOR != 0
        && op2_info & MAY_BE_RC1 != 0
    {
        may_throw = 1;
    }

    if end_inputs != 0 {
        _ir_merge_list(jctx(jit), end_inputs);
    }

    jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);

    if may_throw != 0 {
        zend_jit_check_exception(jit);
    }

    1
}

pub unsafe fn zend_jit_isset_isempty_dim(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    op1_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_avoid_refcounting: bool,
    mut op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    dim_type: u8,
    may_throw: c_int,
    smart_branch_opcode: u8,
    target_label: u32,
    target_label2: u32,
    exit_addr: *const c_void,
) -> c_int {
    let res_addr: zend_jit_addr;
    let mut if_type: ir_ref = IR_UNUSED;
    let mut false_inputs: ir_ref = IR_UNUSED;
    let mut end_inputs: ir_ref = IR_UNUSED;
    // ir_refs_init(true_inputs, 8): alloca(
    // ir_refs_size(8)) = 40-byte stack buffer.
    let mut true_inputs_buf = [0u64; 5];
    let true_inputs = true_inputs_buf.as_mut_ptr() as *mut ir_refs;
    (*true_inputs).count = 0;
    (*true_inputs).limit = 8;

    // TODO: support for empty() ???
    debug_assert!((*opline).extended_value & ZEND_ISEMPTY == 0);

    res_addr = zend_addr_mem_zval(ZREG_FP as i32, (*opline).result.var as usize);

    if op1_info & MAY_BE_REF != 0 {
        let mut ref_ = jit_zval_addr(jit, op1_addr);
        ref_ = jit_zval_deref_ref(jit, ref_);
        op1_addr = zend_addr_ref_zval(ref_);
    }

    if op1_info & MAY_BE_ARRAY != 0 {
        let mut found_exit_addr: *const c_void = ::core::ptr::null();
        let mut not_found_exit_addr: *const c_void = ::core::ptr::null();
        let ht_ref: ir_ref;

        if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_ARRAY) != 0 {
            if_type = jit_if_z_type(jit, op1_addr, IS_ARRAY);
            _ir_if_true(jctx(jit), if_type);
        }

        ht_ref = jit_z_ptr(jit, op1_addr);

        if !exit_addr.is_null()
            && op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_ARRAY) == 0
            && may_throw == 0
            && ((*opline).op1_type & (IS_TMP_VAR | IS_VAR) == 0 || op1_avoid_refcounting)
            && ((*opline).op2_type & (IS_TMP_VAR | IS_VAR) == 0
                || op2_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_LONG) == 0)
        {
            if smart_branch_opcode == ZEND_JMPNZ {
                found_exit_addr = exit_addr;
            } else {
                not_found_exit_addr = exit_addr;
            }
        }
        if zend_jit_fetch_dimension_address_inner(
            jit,
            opline,
            BP_JIT_IS,
            op1_info,
            op2_info,
            op2_addr,
            op2_range,
            dim_type,
            found_exit_addr,
            not_found_exit_addr,
            ::core::ptr::null(),
            false,
            ht_ref,
            true_inputs,
            ::core::ptr::null_mut(),
            &mut false_inputs,
            ::core::ptr::null_mut(),
        ) == 0
        {
            return 0;
        }

        if !found_exit_addr.is_null() {
            _ir_merge_list(jctx(jit), false_inputs);
            return 1;
        } else if !not_found_exit_addr.is_null() {
            _ir_merge_n(
                jctx(jit),
                (*true_inputs).count as ir_ref,
                (*true_inputs).refs.as_mut_ptr(),
            );
            return 1;
        }
    }

    if op1_info & ((MAY_BE_ANY | MAY_BE_UNDEF) - MAY_BE_ARRAY) != 0 {
        if if_type != 0 {
            _ir_if_false(jctx(jit), if_type);
            if_type = IR_UNUSED;
        }

        if op1_info & (MAY_BE_STRING | MAY_BE_OBJECT) != 0 {
            let ref_: ir_ref;
            let arg1: ir_ref;
            let arg2: ir_ref;
            let if_true: ir_ref;

            jit_set_ex_opline(jit, opline);
            arg1 = jit_zval_addr(jit, op1_addr);
            if (*opline).op2_type == IS_CONST
                && (*((opline as *const u8)
                    .add((*opline).op2.constant as i32 as isize as usize)
                    as *const zval))
                    .u2
                    == ZEND_EXTRA_VALUE
            {
                debug_assert!(z_mode(op2_addr) == IS_CONST_ZVAL);
                arg2 = jit_const_addr(jit, z_zv(op2_addr).add(1) as usize);
            } else {
                arg2 = jit_zval_addr(jit, op2_addr);
            }
            let func = jit_const_func(
                jit,
                zend_jit_isset_dim_helper as usize,
                IR_FASTCALL_FUNC,
            );
            ref_ = _ir_call_2(jctx(jit), IR_I32 as ir_type, func, arg1, arg2);
            if_true = _ir_if(jctx(jit), ref_);
            _ir_if_true(jctx(jit), if_true);
            ir_refs_add(true_inputs, _ir_end(jctx(jit)));
            _ir_if_false(jctx(jit), if_true);
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        } else {
            if op2_info & MAY_BE_UNDEF != 0 {
                let mut end1: ir_ref = IR_UNUSED;

                if op2_info & MAY_BE_ANY != 0 {
                    let t = jit_z_type(jit, op2_addr);
                    let if_def = _ir_if(jctx(jit), t);
                    _ir_if_true(jctx(jit), if_def);
                    end1 = _ir_end(jctx(jit));
                    _ir_if_false(jctx(jit), if_def);
                }
                jit_set_ex_opline(jit, opline);
                // ir_CALL_1 arguments evaluate
                // right-to-left: ir_CONST_U32 before
                // ir_CONST_FC_FUNC.
                let var = ir_const_u32(jctx(jit), (*opline).op2.var);
                let func = jit_const_func(
                    jit,
                    zend_jit_undefined_op_helper as usize,
                    IR_FASTCALL_FUNC,
                );
                _ir_call_1(jctx(jit), IR_VOID as ir_type, func, var);
                if end1 != 0 {
                    merge_with(jit, end1);
                }
            }
            false_inputs = _ir_end_list(jctx(jit), false_inputs);
        }
    }

    // #ifdef ZEND_JIT_USE_RC_INFERENCE
    if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0 && op1_info & MAY_BE_OBJECT != 0 {
        /* Magic offsetExists() may increase refcount of the key */
        op2_info |= MAY_BE_RCN;
    }

    if (*true_inputs).count != 0 {
        _ir_merge_n(
            jctx(jit),
            (*true_inputs).count as ir_ref,
            (*true_inputs).refs.as_mut_ptr(),
        );

        jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);
        if !op1_avoid_refcounting {
            jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
        }
        if may_throw != 0 {
            zend_jit_check_exception_undef_result(jit, opline);
        }
        if (*opline).extended_value & ZEND_ISEMPTY == 0 {
            if !exit_addr.is_null() {
                if smart_branch_opcode == ZEND_JMPNZ {
                    let addr = jit_const_addr(jit, exit_addr as usize);
                    jit_side_exit(jit, addr);
                } else {
                    end_inputs = _ir_end_list(jctx(jit), end_inputs);
                }
            } else if smart_branch_opcode != 0 {
                if smart_branch_opcode == ZEND_JMPZ {
                    _zend_jit_add_predecessor_ref(
                        jit,
                        target_label2 as c_int,
                        (*jit).b,
                        _ir_end(jctx(jit)),
                    );
                } else if smart_branch_opcode == ZEND_JMPNZ {
                    _zend_jit_add_predecessor_ref(
                        jit,
                        target_label as c_int,
                        (*jit).b,
                        _ir_end(jctx(jit)),
                    );
                } else {
                    unreachable!() // ZEND_UNREACHABLE()
                }
            } else {
                jit_set_z_type_info(jit, res_addr, IS_TRUE as u32);
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else {
            unreachable!() // ZEND_UNREACHABLE(); // TODO: support for empty()
        }
    }

    _ir_merge_list(jctx(jit), false_inputs);
    jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);
    if !op1_avoid_refcounting {
        jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
    }
    if may_throw != 0 {
        zend_jit_check_exception_undef_result(jit, opline);
    }
    if (*opline).extended_value & ZEND_ISEMPTY == 0 {
        if !exit_addr.is_null() {
            if smart_branch_opcode == ZEND_JMPZ {
                let addr = jit_const_addr(jit, exit_addr as usize);
                jit_side_exit(jit, addr);
            } else {
                end_inputs = _ir_end_list(jctx(jit), end_inputs);
            }
        } else if smart_branch_opcode != 0 {
            if smart_branch_opcode == ZEND_JMPZ {
                _zend_jit_add_predecessor_ref(
                    jit,
                    target_label as c_int,
                    (*jit).b,
                    _ir_end(jctx(jit)),
                );
            } else if smart_branch_opcode == ZEND_JMPNZ {
                _zend_jit_add_predecessor_ref(
                    jit,
                    target_label2 as c_int,
                    (*jit).b,
                    _ir_end(jctx(jit)),
                );
            } else {
                unreachable!() // ZEND_UNREACHABLE()
            }
        } else {
            jit_set_z_type_info(jit, res_addr, IS_FALSE as u32);
            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    } else {
        unreachable!() // ZEND_UNREACHABLE(); // TODO: support for empty()
    }

    if exit_addr.is_null() && smart_branch_opcode != 0 {
        (*jit).b = -1;
    } else {
        _ir_merge_list(jctx(jit), end_inputs);
    }

    1
}

pub unsafe fn zend_jit_assign_dim(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_indirect: bool,
    mut op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    mut val_info: u32,
    mut op3_addr: zend_jit_addr,
    op3_def_addr: zend_jit_addr,
    res_addr: zend_jit_addr,
    dim_type: u8,
    mut may_throw: c_int,
) -> c_int {
    let mut if_type: ir_ref = IR_UNUSED;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut ht_ref: ir_ref = IR_UNUSED;

    if op3_addr != op3_def_addr && op3_def_addr != 0 {
        if zend_jit_update_regs(
            jit,
            (*opline.add(1)).op1.var,
            op3_addr,
            op3_def_addr,
            val_info,
        ) == 0
        {
            return 0;
        }
        if z_mode(op3_def_addr) == IS_REG && z_mode(op3_addr) != IS_REG {
            op3_addr = op3_def_addr;
        }
    }

    if jit_globals.trigger == ZEND_JIT_ON_HOT_TRACE && val_info & MAY_BE_UNDEF != 0 {
        let exit_point = zend_jit_trace_get_exit_point(opline, ZEND_JIT_EXIT_TO_VM);
        let exit_addr = zend_jit_trace_get_exit_addr(exit_point);

        if exit_addr.is_null() {
            return 0;
        }

        jit_guard_not_z_type(jit, op3_addr, IS_UNDEF, exit_addr);

        val_info &= !MAY_BE_UNDEF;
    }

    op1_addr = zend_jit_prepare_array_update(
        jit,
        opline,
        &mut op1_info,
        op1_addr,
        &mut if_type,
        &mut ht_ref,
        &mut may_throw,
    );

    if op1_info & MAY_BE_ARRAY != 0 {
        if (*opline).op2_type == IS_UNUSED {
            let var_info: u32 = MAY_BE_NULL;
            let if_ok: ir_ref;
            let ref_: ir_ref;
            let var_addr: zend_jit_addr;

            // JIT: var_ptr = zend_hash_next_index_insert(Z_ARRVAL_P(container), &EG(uninitialized_zval));
            // ir_CALL_2 arguments evaluate
            // right-to-left: jit_EG before
            // ir_CONST_FC_FUNC.
            let eg = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
            let func = jit_const_func(
                jit,
                zend_hash_next_index_insert as usize,
                IR_FASTCALL_FUNC,
            );
            ref_ = _ir_call_2(jctx(jit), IR_ADDR as ir_type, func, ht_ref, eg);

            // JIT: if (UNEXPECTED(!var_ptr)) {
            if_ok = _ir_if(jctx(jit), ref_);
            _ir_if_false_cold(jctx(jit), if_ok);

            // JIT: zend_throw_error(NULL, "Cannot add element to the array as the next element is already occupied");
            jit_set_ex_opline(jit, opline);
            let stub = jit_stub_func_addr(
                jit,
                jit_stub_id::jit_stub_cannot_add_element,
                IR_FASTCALL_FUNC,
            );
            _ir_call(jctx(jit), IR_VOID as ir_type, stub);
            jit_free_op(
                jit,
                (*opline.add(1)).op1_type,
                (*opline.add(1)).op1,
                val_info,
                ::core::ptr::null(),
            );

            end_inputs = _ir_end_list(jctx(jit), end_inputs);

            _ir_if_true(jctx(jit), if_ok);
            var_addr = zend_addr_ref_zval(ref_);
            if zend_jit_simple_assign(
                jit,
                opline,
                var_addr,
                var_info,
                -1i32 as u32,
                (*opline.add(1)).op1_type,
                op3_addr,
                val_info,
                res_addr,
                false,
            ) == 0
            {
                return 0;
            }
        } else {
            let mut var_info: u32 =
                zend_array_element_type(op1_info, (*opline).op1_type, 0, 0);
            let var_addr: zend_jit_addr;
            let ref_: ir_ref;
            // ir_refs_init(found_inputs/found_values,
            // 8): alloca(ir_refs_size(8)) = 40-byte
            // stack buffers.
            let mut found_inputs_buf = [0u64; 5];
            let mut found_values_buf = [0u64; 5];
            let found_inputs = found_inputs_buf.as_mut_ptr() as *mut ir_refs;
            let found_values = found_values_buf.as_mut_ptr() as *mut ir_refs;
            (*found_inputs).count = 0;
            (*found_inputs).limit = 8;
            (*found_values).count = 0;
            (*found_values).limit = 8;

            if zend_jit_fetch_dimension_address_inner(
                jit,
                opline,
                BP_VAR_W,
                op1_info,
                op2_info,
                op2_addr,
                op2_range,
                dim_type,
                ::core::ptr::null(),
                ::core::ptr::null(),
                ::core::ptr::null(),
                false,
                ht_ref,
                found_inputs,
                found_values,
                &mut end_inputs,
                ::core::ptr::null_mut(),
            ) == 0
            {
                return 0;
            }

            if op1_info & (MAY_BE_ARRAY_OF_REF | MAY_BE_OBJECT) != 0 {
                var_info |= MAY_BE_REF;
            }
            if var_info
                & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
                != 0
            {
                var_info |= MAY_BE_RC1;
            }

            if (*found_inputs).count != 0 {
                _ir_merge_n(
                    jctx(jit),
                    (*found_inputs).count as ir_ref,
                    (*found_inputs).refs.as_mut_ptr(),
                );
                ref_ = _ir_phi_n(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    (*found_values).count as ir_ref,
                    (*found_values).refs.as_mut_ptr(),
                );
                var_addr = zend_addr_ref_zval(ref_);

                // JIT: value = zend_assign_to_variable(variable_ptr, value, OP_DATA_TYPE);
                if (*opline).op1_type == IS_VAR
                    && z_mode(op3_addr) != IS_REG
                    && (*opline).result_type == IS_UNUSED
                    && (res_addr == 0 || z_mode(res_addr) != IS_REG)
                {
                    if zend_jit_assign_to_variable_call(
                        jit,
                        opline,
                        var_addr,
                        var_addr,
                        var_info,
                        -1i32 as u32,
                        (*opline.add(1)).op1_type,
                        op3_addr,
                        val_info,
                        res_addr,
                        false,
                    ) == 0
                    {
                        return 0;
                    }
                } else {
                    if zend_jit_assign_to_variable(
                        jit,
                        opline,
                        var_addr,
                        var_addr,
                        var_info,
                        -1i32 as u32,
                        (*opline.add(1)).op1_type,
                        op3_addr,
                        val_info,
                        res_addr,
                        0,
                        false,
                    ) == 0
                    {
                        return 0;
                    }
                }
            }
        }

        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    }

    if op1_info & (MAY_BE_ANY - MAY_BE_ARRAY) != 0 {
        let arg2: ir_ref;
        let arg4: ir_ref;

        if if_type != 0 {
            _ir_if_false_cold(jctx(jit), if_type);
            if_type = IR_UNUSED;
        }

        jit_set_ex_opline(jit, opline);

        if (*opline).op2_type == IS_UNUSED {
            arg2 = IR_NULL;
        } else if (*opline).op2_type == IS_CONST
            && (*((opline as *const u8)
                .add((*opline).op2.constant as i32 as isize as usize)
                as *const zval))
                .u2
                == ZEND_EXTRA_VALUE
        {
            debug_assert!(z_mode(op2_addr) == IS_CONST_ZVAL);
            arg2 = jit_const_addr(jit, z_zv(op2_addr).add(1) as usize);
        } else {
            arg2 = jit_zval_addr(jit, op2_addr);
        }

        if (*opline).result_type == IS_UNUSED {
            arg4 = IR_NULL;
        } else {
            arg4 = jit_zval_addr(jit, res_addr);
        }
        // ir_CALL_4 arguments evaluate right-to-left:
        // op3/op1 jit_ZVAL_ADDR before
        // ir_CONST_FC_FUNC.
        let op3 = jit_zval_addr(jit, op3_addr);
        let op1 = jit_zval_addr(jit, op1_addr);
        let func = jit_const_func(
            jit,
            zend_jit_assign_dim_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_call_4(jctx(jit), IR_VOID as ir_type, func, op1, arg2, op3, arg4);

        // #ifdef ZEND_JIT_USE_RC_INFERENCE
        if (*opline.add(1)).op1_type & (IS_TMP_VAR | IS_VAR) != 0
            && val_info & MAY_BE_RC1 != 0
        {
            /* ASSIGN_DIM may increase refcount of the value */
            val_info |= MAY_BE_RCN;
        }

        jit_free_op(
            jit,
            (*opline.add(1)).op1_type,
            (*opline.add(1)).op1,
            val_info,
            ::core::ptr::null(),
        );

        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    }

    // #ifdef ZEND_JIT_USE_RC_INFERENCE
    if (*opline).op2_type & (IS_TMP_VAR | IS_VAR) != 0
        && op1_info
            & (MAY_BE_UNDEF | MAY_BE_NULL | MAY_BE_FALSE | MAY_BE_ARRAY | MAY_BE_OBJECT)
            != 0
    {
        /* ASSIGN_DIM may increase refcount of the key */
        op2_info |= MAY_BE_RCN;
    }

    _ir_merge_list(jctx(jit), end_inputs);
    jit_free_op(jit, (*opline).op2_type, (*opline).op2, op2_info, opline);

    if !op1_indirect {
        jit_free_op(jit, (*opline).op1_type, (*opline).op1, op1_info, opline);
    }

    if may_throw != 0 {
        zend_jit_check_exception(jit);
    }

    1
}
// ---- zend_jit_ir.c:13598-13828 (chunk 11 part C:
// zend_jit_assign_dim_op) ----
//
// NEEDS EXTERNAL ITEMS (integrator supplies; nothing
// is defined in this part):
// New constants (measured in php-src headers):
//   ZEND_EXTRA_VALUE: u32 = 1
//     (zend_compile.h:853; u32 because the module's
//     zval view has u2: u32 and Z_EXTRA_P(zv) is
//     zv->u2.extra, zend_types.h:728-729, so the
//     check below reads (*rt_constant).u2 directly)
// New extern "C" (real Zend symbols):
//   zend_array_element_type:
//     fn(t1: u32, op_type: u8, write: c_int,
//        insert: c_int) -> u32
//     (Zend/Optimizer/zend_inference.h:224; called
//     at JIT-compile time here, so it must be the
//     real symbol, not a stub)
//   zend_hash_next_index_insert:
//     fn(ht: *mut HashTable, p_data: *mut zval)
//        -> *mut zval
//     (zend_hash.h:150; only its address is taken
//     as an IR constant here. Part B's
//     zend_jit_fetch_dim uses the same symbol;
//     declare it once if part B also lists it.)
// Deferred helper (address only; loud abort stub via
// jit_deferred_abort! until the zend_jit_helpers.c
// chunk lands):
//   zend_jit_assign_dim_op_helper
//     (zend_jit_helpers.c:1757, static void
//     ZEND_FASTCALL (zval *container, zval *dim,
//     zval *value, binary_op_type binary_op);
//     only its address is taken as an IR constant)
// Import addition in the module's
// crate::ext_opcache_jit_ir use list: _ir_call_4
// (exists in ext_opcache_jit_ir.rs via the
// ir_call_args! macro, not yet imported; everything
// else used below is already imported or defined in
// the module: IR_ADDR/IR_VOID/IR_NULL/IR_UNUSED,
// _ir_call/_call_2/_call_3, _ir_if/_if_true/_if_false/
// _if_true_cold/_if_false_cold, _ir_end/_end_list/
// _merge_2/_merge_n/_merge_list, _ir_phi_2/_phi_n,
// jit_const_addr/jit_const_func (+IR_FASTCALL_FUNC),
// jit_stub_func_addr
// (jit_stub_id::jit_stub_cannot_add_element),
// jit_eg (+EG_UNINITIALIZED_ZVAL_OFFSET),
// jit_add_offset (+ZEND_REFERENCE_VAL_OFFSET for
// offsetof(zend_reference, val)), jit_set_ex_opline,
// jit_zval_addr, jit_z_ptr_ref, jit_if_z_type,
// jit_if_typed_ref, jit_guard_z_type, jit_free_op,
// get_binary_op/binary_op_type, z_mode/z_zv/z_ssa_var,
// zend_addr_mem_zval/zend_addr_ref_zval, IS_UNUSED/
// IS_REG/IS_CONST_ZVAL/IS_CONST/IS_TMP_VAR/IS_VAR/
// IS_CV/IS_UNKNOWN/IS_UNDEF/IS_REFERENCE, MAY_BE_*,
// ZEND_ADD/SUB/MUL/DIV/MOD/SL/SR/CONCAT/BW_OR/BW_AND/
// BW_XOR, BP_VAR_RW, ZREG_FP, ir_refs/ir_refs_size,
// zend_jit_use_reg, zend_jit_spill_store_inv,
// zend_jit_math_helper, zend_jit_long_math_helper,
// zend_jit_concat_helper,
// zend_jit_fetch_dimension_address_inner,
// zend_jit_trace_get_exit_point (returns u32 in the
// module, C int32_t) / zend_jit_trace_get_exit_addr,
// zend_jit_check_exception, and the existing
// zend_jit_assign_op_to_typed_ref loud abort stub).
// zend_jit_prepare_array_update is provided by part A
// and called with its C signature:
//   (jit, opline, op1_info: *mut u32, op1_addr,
//    if_type: *mut ir_ref, ht_ref: *mut ir_ref,
//    may_throw: *mut c_int) -> zend_jit_addr
// Builder macro mapping follows chunk 10: ir_CALL/
// CALL_2/CALL_3/CALL_4, ir_IF family, ir_END,
// ir_MERGE_2/N/list and ir_PHI_2/N are the _ir_*
// functions (ir_END_list assigns back, ir_MERGE_list
// is _ir_merge_list); ir_CONST_FC_FUNC(f) is
// jit_const_func(jit, f as usize, IR_FASTCALL_FUNC);
// ir_CONST_ADDR is jit_const_addr; ir_ADD_OFFSET is
// jit_add_offset; jit_EG(uninitialized_zval) is
// jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
// jit_STUB_FUNC_ADDR(jit, id, IR_FASTCALL_FUNC) is
// jit_stub_func_addr; RT_CONSTANT(opline, op2) is
// inlined opline-relative (ZEND_USE_ABS_CONST_ADDR
// == 0, as elsewhere in the module);
// ir_refs_init(refs, 8) is a 40-byte stack buffer
// (ir_refs_size(8)) with count = 0, limit = 8.
// Nested builder-macro arguments materialise
// right-to-left (module gcc convention, as in
// chunk 10). ZEND_UNREACHABLE is unreachable!().

pub unsafe fn zend_jit_assign_dim_op(
    jit: *mut zend_jit_ctx,
    opline: *const zend_op,
    mut op1_info: u32,
    op1_def_info: u32,
    mut op1_addr: zend_jit_addr,
    op1_indirect: bool,
    op2_info: u32,
    op2_addr: zend_jit_addr,
    op2_range: *mut zend_ssa_range,
    mut op1_data_info: u32,
    op3_addr: zend_jit_addr,
    op1_data_range: *mut zend_ssa_range,
    dim_type: u8,
    mut may_throw: c_int,
) -> c_int {
    let mut var_addr: zend_jit_addr = IS_UNUSED as zend_jit_addr;
    let mut not_found_exit_addr: *const c_void = ::core::ptr::null();
    let mut var_info: u32 = MAY_BE_NULL;
    // Quirk: initialised to IS_UNUSED (== 0, same value
    // as IR_UNUSED), not IR_UNUSED, in C.
    let mut if_type: ir_ref = IS_UNUSED as ir_ref;
    let mut end_inputs: ir_ref = IR_UNUSED;
    let mut ht_ref: ir_ref = IR_UNUSED;
    let mut emit_fast_path = true;

    debug_assert!((*opline).result_type == IS_UNUSED);

    if may_throw != 0 {
        jit_set_ex_opline(jit, opline);
    }

    op1_addr = zend_jit_prepare_array_update(
        jit,
        opline,
        &mut op1_info,
        op1_addr,
        &mut if_type,
        &mut ht_ref,
        &mut may_throw,
    );

    if z_mode(op3_addr) == IS_REG
        && z_load(jit, op3_addr) != 0
        && (*(*jit).ra.add(z_ssa_var(op3_addr) as usize)).ref_ == IR_NULL
    {
        /* Force load */
        zend_jit_use_reg(jit, op3_addr);
    }

    if op1_info & MAY_BE_ARRAY != 0 {
        let var_def_info =
            zend_array_element_type(op1_def_info, (*opline).op1_type, 1, 0);

        if (*opline).op2_type == IS_UNUSED {
            var_info = MAY_BE_NULL;
            let if_ok: ir_ref;
            let ref_: ir_ref;

            // JIT: var_ptr = zend_hash_next_index_insert(Z_ARRVAL_P(container), &EG(uninitialized_zval));
            // ir_CALL_2 arguments evaluate right-to-left:
            // jit_EG first, then ir_CONST_FC_FUNC.
            let eg_uninitialized = jit_eg(jit, EG_UNINITIALIZED_ZVAL_OFFSET);
            let func = jit_const_func(
                jit,
                zend_hash_next_index_insert as usize,
                IR_FASTCALL_FUNC,
            );
            ref_ = _ir_call_2(
                jctx(jit),
                IR_ADDR as ir_type,
                func,
                ht_ref,
                eg_uninitialized,
            );

            // JIT: if (UNEXPECTED(!var_ptr)) {
            if_ok = _ir_if(jctx(jit), ref_);
            _ir_if_false_cold(jctx(jit), if_ok);

            // JIT: zend_throw_error(NULL, "Cannot add element to the array as the next element is already occupied");
            let stub = jit_stub_func_addr(
                jit,
                jit_stub_id::jit_stub_cannot_add_element,
                IR_FASTCALL_FUNC,
            );
            _ir_call(jctx(jit), IR_VOID as ir_type, stub);

            end_inputs = _ir_end_list(jctx(jit), end_inputs);

            _ir_if_true(jctx(jit), if_ok);
            var_addr = zend_addr_ref_zval(ref_);
        } else {
            let mut ref_: ir_ref;
            // ir_refs_init(found_inputs/found_values, 8):
            // alloca (ir_refs_size(8)) == 40-byte stack
            // buffers.
            let mut found_inputs_buf = [0u64; 5];
            let mut found_values_buf = [0u64; 5];
            let found_inputs =
                found_inputs_buf.as_mut_ptr() as *mut ir_refs;
            let found_values =
                found_values_buf.as_mut_ptr() as *mut ir_refs;
            (*found_inputs).count = 0;
            (*found_inputs).limit = 8;
            (*found_values).count = 0;
            (*found_values).limit = 8;

            var_info =
                zend_array_element_type(op1_info, (*opline).op1_type, 0, 0);
            if op1_info & (MAY_BE_ARRAY_OF_REF | MAY_BE_OBJECT) != 0 {
                var_info |= MAY_BE_REF;
            }
            if var_info
                & (MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
                != 0
            {
                var_info |= MAY_BE_RC1;
            }

            if dim_type != IS_UNKNOWN
                && dim_type != IS_UNDEF
                && op1_info & (MAY_BE_ANY | MAY_BE_UNDEF) == MAY_BE_ARRAY
                && op2_info & (MAY_BE_LONG | MAY_BE_STRING) != 0
                && op2_info
                    & ((MAY_BE_ANY | MAY_BE_UNDEF)
                        - (MAY_BE_LONG | MAY_BE_STRING))
                    == 0
            {
                let exit_point = zend_jit_trace_get_exit_point(opline, 0);
                not_found_exit_addr =
                    zend_jit_trace_get_exit_addr(exit_point);
                if not_found_exit_addr.is_null() {
                    return 0;
                }
            }

            if zend_jit_fetch_dimension_address_inner(
                jit,
                opline,
                BP_VAR_RW,
                op1_info,
                op2_info,
                op2_addr,
                op2_range,
                dim_type,
                ::core::ptr::null(),
                not_found_exit_addr,
                ::core::ptr::null(),
                false,
                ht_ref,
                found_inputs,
                found_values,
                &mut end_inputs,
                ::core::ptr::null_mut(),
            ) == 0
            {
                return 0;
            }

            if (*found_inputs).count != 0 {
                _ir_merge_n(
                    jctx(jit),
                    (*found_inputs).count as ir_ref,
                    (*found_inputs).refs.as_mut_ptr(),
                );
                ref_ = _ir_phi_n(
                    jctx(jit),
                    IR_ADDR as ir_type,
                    (*found_values).count as ir_ref,
                    (*found_values).refs.as_mut_ptr(),
                );
                var_addr = zend_addr_ref_zval(ref_);

                if !not_found_exit_addr.is_null() && dim_type != IS_REFERENCE
                {
                    jit_guard_z_type(
                        jit,
                        var_addr,
                        dim_type,
                        not_found_exit_addr,
                    );
                    var_info = (1u32 << dim_type)
                        | (var_info
                            & !(MAY_BE_ANY | MAY_BE_UNDEF | MAY_BE_REF));
                }
                if var_info & MAY_BE_REF != 0 {
                    let binary_op =
                        get_binary_op((*opline).extended_value as c_int);
                    let if_ref: ir_ref;
                    let if_typed: ir_ref;
                    let noref_path: ir_ref;
                    let ref_path: ir_ref;
                    let reference: ir_ref;
                    let ref2: ir_ref;
                    let arg2: ir_ref;

                    ref_ = jit_zval_addr(jit, var_addr);
                    if_ref = jit_if_z_type(jit, var_addr, IS_REFERENCE);
                    _ir_if_false(jctx(jit), if_ref);
                    noref_path = _ir_end(jctx(jit));
                    _ir_if_true(jctx(jit), if_ref);

                    reference = jit_z_ptr_ref(jit, ref_);
                    // offsetof(zend_reference, val) == 8
                    ref2 = jit_add_offset(jit, reference, ZEND_REFERENCE_VAL_OFFSET);
                    if_typed = jit_if_typed_ref(jit, reference);
                    _ir_if_false(jctx(jit), if_typed);
                    ref_path = _ir_end(jctx(jit));
                    _ir_if_true_cold(jctx(jit), if_typed);

                    if z_mode(op3_addr) == IS_REG {
                        let real_addr = zend_addr_mem_zval(
                            ZREG_FP as i32,
                            (*opline.add(1)).op1.var as usize,
                        );
                        if zend_jit_spill_store_inv(
                            jit,
                            op3_addr,
                            real_addr,
                            op1_data_info,
                        ) == 0
                        {
                            return 0;
                        }
                        arg2 = jit_zval_addr(jit, real_addr);
                    } else {
                        arg2 = jit_zval_addr(jit, op3_addr);
                    }
                    // ir_CALL_3 arguments evaluate
                    // right-to-left: ir_CONST_FC_FUNC
                    // (binary_op) first, then the
                    // typed-ref helper const.
                    let binary_op_ref = jit_const_func(
                        jit,
                        binary_op.map(|f| f as usize).unwrap_or(0),
                        IR_FASTCALL_FUNC,
                    );
                    let func = jit_const_func(
                        jit,
                        zend_jit_assign_op_to_typed_ref as usize,
                        IR_FASTCALL_FUNC,
                    );
                    _ir_call_3(
                        jctx(jit),
                        IR_VOID as ir_type,
                        func,
                        reference,
                        arg2,
                        binary_op_ref,
                    );

                    end_inputs = _ir_end_list(jctx(jit), end_inputs);

                    _ir_merge_2(jctx(jit), noref_path, ref_path);
                    ref_ = _ir_phi_2(jctx(jit), IR_ADDR as ir_type, ref_, ref2);
                    var_addr = zend_addr_ref_zval(ref_);
                }
            } else {
                emit_fast_path = false;
            }
        }

        if emit_fast_path {
            let mut val_op_type = (*opline.add(1)).op1_type;

            if val_op_type & (IS_TMP_VAR | IS_VAR) != 0 {
                /* prevent FREE_OP in the helpers */
                val_op_type = IS_CV;
            }

            // switch (opline->extended_value)
            match (*opline).extended_value {
                v if v == ZEND_ADD as u32
                    || v == ZEND_SUB as u32
                    || v == ZEND_MUL as u32
                    || v == ZEND_DIV as u32 =>
                {
                    if zend_jit_math_helper(
                        jit,
                        opline,
                        (*opline).extended_value as u8,
                        IS_CV,
                        (*opline).op1,
                        var_addr,
                        var_info,
                        val_op_type,
                        (*opline.add(1)).op1,
                        op3_addr,
                        op1_data_info,
                        0,
                        var_addr,
                        var_def_info,
                        var_info,
                        1, /* may overflow */
                        may_throw,
                    ) == 0
                    {
                        return 0;
                    }
                }
                v if v == ZEND_BW_OR as u32
                    || v == ZEND_BW_AND as u32
                    || v == ZEND_BW_XOR as u32
                    || v == ZEND_SL as u32
                    || v == ZEND_SR as u32
                    || v == ZEND_MOD as u32 =>
                {
                    if zend_jit_long_math_helper(
                        jit,
                        opline,
                        (*opline).extended_value as u8,
                        IS_CV,
                        (*opline).op1,
                        var_addr,
                        var_info,
                        ::core::ptr::null_mut(),
                        val_op_type,
                        (*opline.add(1)).op1,
                        op3_addr,
                        op1_data_info,
                        op1_data_range,
                        0,
                        var_addr,
                        var_def_info,
                        var_info,
                        may_throw,
                    ) == 0
                    {
                        return 0;
                    }
                }
                v if v == ZEND_CONCAT as u32 => {
                    if zend_jit_concat_helper(
                        jit,
                        opline,
                        IS_CV,
                        (*opline).op1,
                        var_addr,
                        var_info,
                        val_op_type,
                        (*opline.add(1)).op1,
                        op3_addr,
                        op1_data_info,
                        var_addr,
                        may_throw,
                    ) == 0
                    {
                        return 0;
                    }
                }
                _ => unreachable!(), // ZEND_UNREACHABLE
            }

            end_inputs = _ir_end_list(jctx(jit), end_inputs);
        }
    }

    if op1_info & (MAY_BE_ANY - MAY_BE_ARRAY) != 0 {
        let binary_op: binary_op_type;
        let arg2: ir_ref;

        if if_type != 0 {
            _ir_if_false_cold(jctx(jit), if_type);
            if_type = IS_UNUSED as ir_ref;
        }

        if (*opline).op2_type == IS_UNUSED {
            arg2 = IR_NULL;
        } else if (*opline).op2_type == IS_CONST
            && {
                // Z_EXTRA_P(RT_CONSTANT(opline, opline->op2))
                // (RT_CONSTANT is opline-relative.)
                let rt_constant = (opline as *const u8).add(
                    (*opline).op2.constant as i32 as isize as usize,
                ) as *const zval;
                (*rt_constant).u2 == ZEND_EXTRA_VALUE
            }
        {
            debug_assert!(z_mode(op2_addr) == IS_CONST_ZVAL);
            arg2 = jit_const_addr(jit, z_zv(op2_addr).add(1) as usize);
        } else {
            arg2 = jit_zval_addr(jit, op2_addr);
        }
        binary_op = get_binary_op((*opline).extended_value as c_int);
        // ir_CALL_4 arguments evaluate right-to-left:
        // ir_CONST_FC_FUNC(binary_op), then
        // jit_ZVAL_ADDR(op3_addr), then
        // jit_ZVAL_ADDR(op1_addr), then the helper
        // const (arg2 is already materialised above).
        let binary_op_ref = jit_const_func(
            jit,
            binary_op.map(|f| f as usize).unwrap_or(0),
            IR_FASTCALL_FUNC,
        );
        let arg3 = jit_zval_addr(jit, op3_addr);
        let arg1 = jit_zval_addr(jit, op1_addr);
        let func = jit_const_func(
            jit,
            zend_jit_assign_dim_op_helper as usize,
            IR_FASTCALL_FUNC,
        );
        _ir_call_4(
            jctx(jit),
            IR_VOID as ir_type,
            func,
            arg1,
            arg2,
            arg3,
            binary_op_ref,
        );
        end_inputs = _ir_end_list(jctx(jit), end_inputs);
    }

    if end_inputs != 0 {
        _ir_merge_list(jctx(jit), end_inputs);
    }

    if op1_data_info
        & (MAY_BE_REF | MAY_BE_STRING | MAY_BE_ARRAY | MAY_BE_OBJECT | MAY_BE_RESOURCE)
        != 0
    {
        op1_data_info |= MAY_BE_RC1 | MAY_BE_RCN;
    }
    jit_free_op(
        jit,
        (*opline.add(1)).op1_type,
        (*opline.add(1)).op1,
        op1_data_info,
        ::core::ptr::null(),
    );
    jit_free_op(
        jit,
        (*opline).op2_type,
        (*opline).op2,
        op2_info,
        ::core::ptr::null(),
    );
    if !op1_indirect {
        jit_free_op(
            jit,
            (*opline).op1_type,
            (*opline).op1,
            op1_info,
            ::core::ptr::null(),
        );
    }
    if may_throw != 0 {
        zend_jit_check_exception(jit);
    }

    1
}
