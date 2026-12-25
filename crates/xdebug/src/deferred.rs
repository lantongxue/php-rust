//! Deferred submodule symbols (round 615): every Xdebug
//! submodule except debugger/handler_dbgp.c (3,296 lines)
//! has landed; all 21 former lifecycle/PHP-function stubs
//! were replaced by real bodies in rounds 611-615.
//! Remaining: the xdebug_handler_dbgp remote-handler table
//! (10 function-pointer slots, handler_dbgp.c:62). Each
//! slot points at a loud abort function: a DBGp session
//! cannot start until handler_dbgp lands next round, and
//! calling one fails visibly, never faked. The gdb DBGp
//! breakpoint/step/variable/eval acceptance (user
//! 2026-12-25) runs with that chunk.

use ::core::ffi::c_int;

unsafe extern "C" fn xdebug_dbgp_not_yet_translated() -> c_int {
    eprintln!(
        "php-rust xdebug: DBGp handler not yet translated \
         (handler_dbgp.c, round 615)"
    );
    ::std::process::abort()
}

/// Layout matches struct _xdebug_remote_handler
/// (handlers.h:140): 10 function pointers.
#[no_mangle]
pub static mut xdebug_handler_dbgp: [Option<unsafe extern "C" fn() -> c_int>; 10] =
    [Some(xdebug_dbgp_not_yet_translated); 10];
