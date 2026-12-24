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
    ctx_control, ir_bind, ir_binding_find, ir_code_buffer, ir_const_double, ir_const_i64,
    ir_const_u32, ir_const_u8, ir_ctx, ir_emit2, ir_emit_n, ir_fold2, ir_insn, ir_insn_op,
    ir_opt, ir_reg_name, ir_reg_num, ir_set_op, ir_type, ir_unique_const_addr, _ir_call,
    _ir_call_1, _ir_end, _ir_end_list, _ir_guard, _ir_guard_not, _ir_if, _ir_if_false,
    _ir_if_true, _ir_ijmp, _ir_load, _ir_merge_2, _ir_merge_list, _ir_phi_2, _ir_rload,
    _ir_rstore, _ir_snapshot, _ir_snapshot_set_op, _ir_store, IR_ADDR, IR_AND, IR_BOOL,
    IR_CALL, IR_COPY, IR_DOUBLE, IR_EQ, IR_FUNC_ADDR, IR_I64, IR_LOAD, IR_LOOP_BEGIN,
    IR_MERGE, IR_NE, IR_NULL, IR_PHI, IR_REG_SPILL_LOAD, IR_REG_SPILL_SPECIAL, IR_RLOAD,
    IR_START, IR_SUB, IR_U32, IR_U8, IR_UNUSED, IR_VOID,
};
use crate::ext_opcache_jit_ir_emit::{ir_emit_exitgroup, ir_get_spill_slot_offset};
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
    pub _pad2: [u8; 168 - 96],
    pub filename: *mut zend_string,
    pub _pad3: [u8; 256 - 176],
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

/// `zend_basic_block` view: sizeof 64, flags@8,
/// predecessors_count@24 (measured).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct zend_basic_block {
    pub _pad0: [u8; 8],
    pub flags: u32,
    pub _pad1: [u8; 12],
    pub predecessors_count: c_int,
    pub _pad2: [u8; 64 - 28],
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

// GCC_GLOBAL_REGS is not defined in this build.
pub const IR_OPCODE_HANDLER_RET: u8 = IR_ADDR;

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

extern "C" {
    // Defined in zend_jit_trace.c (later chunk); declared
    // here as at zend_jit_ir.c:347. Not called in this
    // chunk, so no link reference is emitted yet.
    fn zend_jit_trace_exit(
        exit_num: u32,
        regs: *mut zend_jit_registers_buf,
    ) -> c_int;
}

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
