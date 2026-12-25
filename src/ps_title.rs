// `ps_title` (sapi/cli/ps_title.c, round 36) — FAITHFUL hand-written
// port of the Linux PS_USE_CLOBBER_ARGV path. The c2rust route was
// considered and rejected: the TU needs the raw argv pointers, which
// no Rust API exposes, and the interesting part is 60 lines.
//
// C's flow (sapi/cli/php_cli.c:1239, main()): `argv = save_ps_args(argc,
// argv)` runs FIRST, before getopt; the returned copies are what the
// program parses, because the original argv area becomes the title
// buffer. The same ordering matters here: `std::env::args()` reads the
// LIVE argv memory (verified with a scratch binary: clobbering argv[0]
// changes a later args() call), so the bin must call `save_ps_args`
// before it ever collects args, and parse the returned copies.
//
// Linux mechanics (ps_title.c): the argv strings and the environ
// strings sit contiguously on the initial stack; `ps_buffer` is
// argv[0] and `ps_buffer_size` runs to the end of the last environ
// string. The environ is moved out of the way (strdup'd copies, and
// the `environ` global repointed) so a long title cannot corrupt it,
// and argv[1..] are pointed at the end of the area (a NUL). The
// title buffer starts with `ps_buffer_cur_len = 0`, which is why
// `cli_get_process_title()` returns "" before any set (probed oracle).
// `set_ps_title` refuses `title_len >= ps_buffer_size` ("Too long")
// and pads the rest of the buffer with NULs, so `ps` shows exactly
// the title. `get_ps_title` returns the buffer with its length.
// Statics mirror C's (process-wide, written once at startup); the
// server is a sequential accept loop and the CLI is single-shot, so a
// Mutex is ample.

use std::ffi::{c_char, CStr, CString};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

extern "C" {
    static mut environ: *mut *mut c_char;
    // glibc: points at argv[0]. `__libc_argv`/`__libc_argc` are NOT
    // linkable (undefined reference), so the argv array is located by
    // scanning pointer words down from `environ`: the initial stack
    // layout is argv[0..argc-1], NULL, envp[0..], NULL, auxv.
    static program_invocation_name: *mut c_char;
}

struct PsState {
    // The title buffer address as usize (a raw pointer is not Send,
    // and this static must be Sync — the address never changes after
    // save, only cur_len does).
    buffer: usize,
    size: usize,
    cur_len: usize,
}

static PS_STATE: Mutex<PsState> = Mutex::new(PsState {
    buffer: 0,
    size: 0,
    cur_len: 0,
});
static PS_READY: AtomicBool = AtomicBool::new(false);

/// ps_title_errno strings (ps_title.c `ps_title_errno`), as C strings
/// for the `%s` in the zif warning.
pub const ERR_NOT_INITIALIZED: *const c_char =
    b"Not initialized correctly\0".as_ptr() as *const c_char;
pub const ERR_BUFFER_NOT_AVAILABLE: *const c_char =
    b"Buffer not contiguous\0".as_ptr() as *const c_char;
pub const ERR_TOO_LONG: *const c_char = b"Too long\0".as_ptr() as *const c_char;

/// `save_ps_args(argc, argv)` (ps_title.c:157). Must be the first thing
/// the bin does: it returns owned copies of argv for arg parsing (the
/// original argv memory becomes the title buffer afterwards).
/// Falls back to `std::env::args()` untouched when the argv area is
/// not usable (non-contiguous strings, or the stack scan fails) — then
/// the title functions report "not initialized", like C's clobber_error
/// path.
pub fn save_ps_args() -> Vec<String> {
    // Round 505: args_os + lossy — std::env::args() panics on a
    // non-UTF8 argv entry (tests/basic/bug71273.phpt passes an
    // iso-8859-1 extension_dir). C carries the bytes through; the
    // bin's argv is Vec<String>, so invalid sequences become
    // U+FFFD instead of crashing the process.
    let fallback = || {
        std::env::args_os()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<String>>()
    };
    unsafe {
        if crate::zend_type_core::ptr_is_absent(program_invocation_name.is_null()) || crate::zend_type_core::ptr_is_absent(environ.is_null()) {
            return fallback();
        }
        // Locate the argv array: scan pointer words down from environ
        // for the word equal to program_invocation_name (argv[0]).
        // Bounded: a normal stack has argc + envc words; give up
        // after 8192 rather than walk off the stack.
        let mut argv: *mut *mut c_char = std::ptr::null_mut();
        let mut p = environ.sub(1);
        for _ in 0..8192 {
            if crate::zend_type_core::ptr_is_absent((*p).is_null()) {
                // The NULL separator between argv and envp — keep going
                // down; argv[0] is below it.
            } else if *p == program_invocation_name {
                argv = p;
                break;
            }
            p = p.sub(1);
        }
        if crate::zend_type_core::ptr_is_absent(argv.is_null()) {
            return fallback();
        }
        // argc = pointers from argv[0] to the NULL separator.
        let mut argc: usize = 0;
        while !(*argv.add(argc)).is_null() {
            argc += 1;
            if argc > 8192 {
                return fallback();
            }
        }
        // Contiguity check (ps_title.c): argv strings contiguous,
        // then environ strings contiguous right after them.
        let mut end_of_area: *mut c_char = std::ptr::null_mut();
        let mut is_contiguous = true;
        for i in 0..argc {
            let s = *argv.add(i);
            if crate::zend_type_core::value_is_nonzero(i) && end_of_area.add(1) != s {
                is_contiguous = false;
                break;
            }
            end_of_area = s.add(libc::strlen(s));
        }
        if is_contiguous {
            let mut i: usize = 0;
            while !(*environ.add(i)).is_null() {
                let s = *environ.add(i);
                if end_of_area.add(1) == s {
                    end_of_area = s.add(libc::strlen(s));
                }
                i += 1;
                if i > 8192 {
                    is_contiguous = false;
                    break;
                }
            }
        }
        if !is_contiguous || crate::zend_type_core::ptr_is_absent(end_of_area.is_null()) {
            return fallback();
        }
        let buffer = *argv;
        let size = end_of_area as usize - buffer as usize;
        if crate::zend_type_core::value_is_zero(size) {
            return fallback();
        }
        // Copy argv strings (strdup) and build the new argv array.
        let mut argv_copies: Vec<CString> = Vec::with_capacity(argc + 1);
        for i in 0..argc {
            argv_copies.push(CStr::from_ptr(*argv.add(i)).to_owned());
        }
        let mut new_argv: Vec<*mut c_char> = argv_copies
            .iter()
            .map(|c| c.as_ptr() as *mut c_char)
            .collect();
        new_argv.push(std::ptr::null_mut());
        // Copy environ strings and build the new environ array; move
        // the environment out of the way (ps_title.c).
        let mut env_copies: Vec<CString> = Vec::new();
        let mut i: usize = 0;
        while !(*environ.add(i)).is_null() {
            env_copies.push(CStr::from_ptr(*environ.add(i)).to_owned());
            i += 1;
        }
        let mut new_environ: Vec<*mut c_char> = env_copies
            .iter()
            .map(|c| c.as_ptr() as *mut c_char)
            .collect();
        new_environ.push(std::ptr::null_mut());
        // Leak the copies + arrays (process lifetime, like C's mallocs
        // — cleanup_ps_args is never called by PHP).
        let owned: Vec<String> = argv_copies
            .iter()
            .map(|c| {
                c.to_string_lossy().into_owned()
            })
            .collect();
        let _ = Box::leak(argv_copies.into_boxed_slice());
        let new_argv_ptr = Box::leak(new_argv.into_boxed_slice()).as_mut_ptr();
        let _ = Box::leak(env_copies.into_boxed_slice());
        let new_environ_ptr = Box::leak(new_environ.into_boxed_slice()).as_mut_ptr();
        let _ = new_argv_ptr;
        environ = new_environ_ptr;
        // Point the extra argv slots at the end of the area (a NUL),
        // like C; argv[0] itself becomes the title buffer.
        for i in 1..argc {
            *argv.add(i) = buffer.add(size);
        }
        {
            let mut st = PS_STATE.lock().unwrap();
            st.buffer = buffer as usize;
            st.size = size;
            st.cur_len = 0;
        }
        PS_READY.store(true, Ordering::SeqCst);
        // Owned argv for the bin to parse (C's returned new_argv).
        owned
    }
}

/// `is_ps_title_available` (ps_title.c:289): SUCCESS iff save ran.
pub fn is_available() -> bool {
    PS_READY.load(Ordering::SeqCst)
}

/// `set_ps_title` (ps_title.c:345). C checks the length FIRST, then
/// availability — and `ps_buffer_size` is 0 until save runs, so an
/// uninitialized set reports "Too long" for any title (even ""). The
/// order below mirrors that exactly.
pub fn set_ps_title(title: &[u8]) -> Result<(), *const c_char> {
    let mut st = PS_STATE.lock().unwrap();
    if title.len() >= st.size {
        return Err(ERR_TOO_LONG);
    }
    if !PS_READY.load(Ordering::SeqCst) {
        return Err(ERR_NOT_INITIALIZED);
    }
    let buffer = st.buffer as *mut c_char;
    unsafe {
        std::ptr::copy_nonoverlapping(title.as_ptr(), buffer as *mut u8, title.len());
        // Include the final NUL (C memcpys title_len+1), then pad the
        // rest of the buffer with NULs (PS_PADDING on Linux).
        std::ptr::write_bytes(buffer.add(title.len()) as *mut u8, 0, st.size - title.len());
    }
    st.cur_len = title.len();
    Ok(())
}

/// `get_ps_title` (ps_title.c:407): the buffer and its live length.
pub fn get_ps_title() -> Result<(*const u8, usize), *const c_char> {
    if !PS_READY.load(Ordering::SeqCst) {
        return Err(ERR_NOT_INITIALIZED);
    }
    let st = PS_STATE.lock().unwrap();
    Ok((st.buffer as *const u8, st.cur_len))
}
