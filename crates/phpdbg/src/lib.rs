//! Round 550: sapi/phpdbg translated mechanically with c2rust
//! from the 19 upstream C TUs (phpdbg.c, phpdbg_bp.c,
//! phpdbg_break.c, phpdbg_btree.c, phpdbg_cmd.c, phpdbg_frame.c,
//! phpdbg_help.c, phpdbg_info.c, phpdbg_io.c, phpdbg_lexer.c,
//! phpdbg_list.c, phpdbg_out.c, phpdbg_parser.c, phpdbg_print.c,
//! phpdbg_prompt.c, phpdbg_set.c, phpdbg_sigsafe.c,
//! phpdbg_utils.c, phpdbg_watch.c; phpdbg_win.c is Windows-only
//! and excluded, see NOTES.md), built as an rlib linked into
//! the phpdbg bin target (src/bin/phpdbg.rs) exactly like the
//! C build links the SAPI against libphp. The TUs talk to each
//! other and to the engine through extern "C" declarations
//! resolved by the linker, as in the C build. The oracle was
//! built without HAVE_PHPDBG_READLINE (the prompt reads via
//! fgets) and with HAVE_USERFAULTFD_WRITEFAULT (watchpoints);
//! the translation carries the same configuration.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_mut, unused_variables, unused_assignments, improper_ctypes)]

pub mod phpdbg_core;
pub mod valist;
pub mod phpdbg;
pub mod phpdbg_bp;
pub mod phpdbg_break;
pub mod phpdbg_btree;
pub mod phpdbg_cmd;
pub mod phpdbg_frame;
pub mod phpdbg_help;
pub mod phpdbg_info;
pub mod phpdbg_io;
pub mod phpdbg_lexer;
pub mod phpdbg_list;
pub mod phpdbg_out;
pub mod phpdbg_parser;
pub mod phpdbg_print;
pub mod phpdbg_prompt;
pub mod phpdbg_set;
pub mod phpdbg_sigsafe;
pub mod phpdbg_utils;
pub mod phpdbg_watch;
