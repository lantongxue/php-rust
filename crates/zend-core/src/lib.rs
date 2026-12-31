//! Zend core modules extracted from the root crate (pure-Rust line
//! round 169): sort/stack/ptr-stack/llist/cpuinfo first, so extension
//! crates can depend on the definitions directly instead of extern
//! declarations. FFI quarantine crate, bodies dereference raw pointers.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, clippy::all)]

pub use php_zend_type_core as zend_type_core;
pub mod zend_sort;
pub mod zend_sort_core;
pub mod zend_stack;
pub mod zend_ptr_stack;
pub mod zend_llist;
pub mod zend_cpuinfo;
pub mod zend_call_stack;
pub mod zend_gdb;
pub mod zend_multibyte;
pub mod zend_vm_opcodes;
pub mod ps_title;
pub mod zend_extensions;
pub mod zend_observer;
pub mod zend_float;
pub mod zend_signal;
pub mod zend_strtod;
pub mod zend_dump;
pub mod zend_virtual_cwd;
pub mod zend_generators;
pub mod zend_ini_scanner;
#[forbid(unsafe_code)]
pub mod zend_arith_core;
#[forbid(unsafe_code)]
pub mod zend_binary_strcmp_core;
#[forbid(unsafe_code)]
pub mod zend_case_core;
#[forbid(unsafe_code)]
pub mod zend_hash_core;
#[forbid(unsafe_code)]
pub mod zend_highlight_core;
#[forbid(unsafe_code)]
pub mod zend_ini_quantity_core;
#[forbid(unsafe_code)]
pub mod zend_memnstr_core;
#[forbid(unsafe_code)]
pub mod zend_numeric_string_core;
#[forbid(unsafe_code)]
pub mod zend_print_core;
#[forbid(unsafe_code)]
pub mod zend_smart_str_core;
pub mod zend_va_list;
pub mod zend_smart_str;
pub mod zend_iterators;
pub mod zend_fibers;
pub mod zend_highlight;
pub mod zend_stream;
pub mod zend_list;
pub mod zend_string;
pub mod zend_alloc;
pub mod zend_hash;
pub mod zend_gc;
pub mod zend_variables;
pub mod zend_objects_API;
pub mod zend_objects;
pub mod zend_weakrefs;
pub mod zend_hrtime;
pub mod optimize_temp_vars_5;
pub mod compact_vars;
pub mod zend_dfg;
pub mod zend_ini;
pub mod zend_attributes;
pub mod zend_property_hooks;
pub mod zend_lazy_objects;
pub mod zend_constants;
pub mod block_pass;
pub mod compact_literals;
pub mod dce;
pub mod dfa_pass;
pub mod escape_analysis;
pub mod nop_removal;
pub mod optimize_func_calls;
pub mod pass1;
pub mod pass3;
pub mod sccp;
pub mod scdf;
pub mod zend_call_graph;
pub mod zend_cfg;
pub mod zend_func_info;
pub mod zend_inference;
pub mod zend_optimizer;
pub mod zend_ssa;
pub mod zend_operators;
pub mod zend_object_handlers;
pub mod zend_closures;
pub mod zend_enum;
pub mod zend_exceptions;
pub mod zend_ini_parser;
pub mod zend_opcode;
pub mod zend_default_classes;
pub mod zend_interfaces;
pub mod zend_builtin_functions;
pub mod zend;
pub mod zend_API;
pub mod zend_ast;
pub mod zend_compile;
pub mod zend_execute;
pub mod zend_execute_API;
pub mod zend_inheritance;
pub mod zend_language_parser;
pub mod zend_language_scanner;
pub mod zend_system_id;
pub mod sapi_globals;
