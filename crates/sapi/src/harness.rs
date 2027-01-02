//! The request harness: a minimal faithful slice of C's `zend_activate`
//! (Zend/zend.c) plus the `zend_startup` / `php_module_startup` pieces it
//! needs, extracted from tests/test_zend_language_scanner.rs in round 16
//! so the Rust CLI (src/bin/php.rs) can run .php files through the same
//! path the e2e tests use.
//!
//! One call to [`run_script`] (tests) or [`run_script_named`] (CLI) is one
//! "request": the compiler/executor state is reset per call, the VM handler
//! table is built once per process. The startup sequence mirrors
//! `zend_activate` + module startup: `gc_reset`, `init_compiler`, the
//! global function/class/auto-globals tables, `zend_observer_startup`,
//! `zend_startup_constants` + `zend_register_standard_constants`,
//! the full `zend_register_default_classes` sequence in C order,
//! `zend_init_rsrc_list_dtors` + `php_init_stream_wrappers`,
//! `init_executor`, `startup_scanner`, `zend_vm_init`,
//! `zend_init_exception_op`, the `zend_startup` function-pointer wiring
//! (`zend_compile_string.get()`, `zend_execute_ex.get()`), a capturing `zend_write.get()`,
//! the real ini system (`zend_ini_startup` + core/Zend/file/opcache
//! tables), the ext function tables (standard, Zend builtins, ctype,
//! json, opcache, date, hash, pcre, random, spl), the ext MINITs that
//! can run (json, uri, exec, password, assert, hash, pcre, string/crc32/
//! base64 intrin), the SPL/reflection class registrars, and the optimizer
//! startup (`zend_optimizer_startup`, once — it only builds the
//! func_info database). The optimizer itself does NOT run per script:
//! round 76 removed the round-10 `zend_optimize_script(script, -1, 0)`
//! call from `run_script_inner` because C's CLI never optimizes
//! (opcache.enable_cli=0 by default); running it produced the round-73
//! `serialize()` fold and the round-76 ECHO-compression divergences.
//!
//! Skipped pieces and why: the full `php_module_startup` is NOT called
//! (it runs php_init_config / zend_parse_ini_file, which lives in
//! untranslated Zend/zend_ini_parser.c; there is no php.ini here) —
//! `-d` overrides go through [`run_script_named`]'s `ini` argument
//! instead. `zm_startup_opcache` is NOT called (accel_startup would
//! call zend_jit_init, an abort stub while the JIT TUs are
//! untranslated, and hook zend_compile_file.get()).


use php_zend_core::zend_hash::_zend_hash_init;
use php_zend_core::zend_hash::zend_hash_destroy;
use php_zend_core::zend_objects_API::zend_objects_store_mark_destructed;
use php_zend_core::zend_list::zend_close_rsrc_list;
use php_zend_core::zend_list::zend_destroy_rsrc_list;

use crate::zend::zend_write;

use php_zend_helpers::sys::{__sigsetjmp};
use crate::zend as z;
use crate::main_spprintf as sp;
use crate::main_ticks as mt;
use crate::main_main as mm;
use php_c2rust_standard::ext_standard_php_fopen_wrapper as fw;

// Round 18: the fatal-error bailout. Each module declares the libc
// setjmp entry itself (same pattern as the opcache translation);
// the buf types are zend_execute_API's copies (the module that owns
// executor_globals.get() — each module's struct copies are distinct
// types, so the bailout buf and the objects-store pointer must use
// ea:: types, not zend.rs's). zend_objects_store_mark_destructed is
// likewise declared here with ea::_zend_objects_store, the way
// main_main.rs declares it with its own copy.
unsafe extern "C" {
}

// Round 18: request_tail() runs at most once per request. The
// fatal-error catch in run_script_inner calls request_tail() after a
// bailout; if the fatal happened inside the tail itself (the gh20906
// ob-handler lock error), a second run would re-invoke user ob
// callbacks and re-run pcre deactivation — so the tail is guarded.
static TAIL_ENTERED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
use php_c2rust_standard::ext_standard_http_fopen_wrapper as hfw;
use php_c2rust_standard::ext_standard_ftp_fopen_wrapper as ffw;
use crate::ext_uri_php_uri as uri;
use php_c2rust_ext::ext_mysqli_mysqli as mi;
use php_c2rust_ext::ext_mysqlnd_php_mysqlnd as mn;
use php_c2rust_ext::ext_pdo_pdo as pd;
use php_c2rust_ext::ext_pdo_mysql_pdo_mysql as pm;
use php_c2rust_ext::ext_pdo_sqlite_pdo_sqlite as ps;
use php_c2rust_ext::ext_sqlite3_sqlite3 as sq;
use php_c2rust_ext::ext_mbstring_mbstring as mb;
use php_c2rust_ext::ext_zlib_zlib as zb;
use php_c2rust_ext::ext_zlib_zlib_fopen_wrapper as zw;
use php_c2rust_ext::ext_session_session as sess;
use php_c2rust_ext::ext_sockets_sockets as sock;
use php_c2rust_ext::ext_libxml_libxml as lx;
use php_c2rust_ext::ext_xml_xml as xm;
use php_c2rust_ext::ext_simplexml_simplexml as sx;
use php_c2rust_ext::ext_xmlreader_php_xmlreader as xr;
use php_c2rust_ext::ext_xmlwriter_php_xmlwriter as xw;
use php_c2rust_ext::ext_openssl_openssl as ossl;
use php_c2rust_ext::ext_curl_interface as cu;
use php_c2rust_ext::ext_zip_php_zip as zp;
use php_c2rust_ext::ext_dom_php_dom as dom;
use php_c2rust_ext::ext_lexbor_php_lexbor as lexb;
use php_c2rust_ext::ext_gd_gd as gd;
use php_c2rust_ext::ext_filter_filter as filt;
use php_c2rust_ext::ext_phar_phar as phar;
use php_c2rust_ext::ext_iconv_iconv as icv;
use php_c2rust_ext::ext_tokenizer_tokenizer as tok;
use php_c2rust_ext::ext_gmp_gmp as gmp;
use php_c2rust_ext::ext_gettext_gettext as gettext;
use php_c2rust_ext::ext_fileinfo_fileinfo as finfo;
use php_c2rust_intl::ext_intl_php_intl as intl;
use php_c2rust_redis::ext_redis_redis as redis;
use php_c2rust_apcu::ext_apcu_php_apc as apcu;
use php_c2rust_imagick::ext_imagick_imagick as imagick;
use php_c2rust_xdebug::ext_xdebug_xdebug as xdebug;
use php_c2rust_xdebug::ext_xdebug_base_base as xdebug_base;
use php_c2rust_xdebug::ext_xdebug_lib_lib as xdebug_lib;
use php_c2rust_event::ext_event_php_event as event;
use php_c2rust_igbinary::ext_igbinary_igbinary as igbinary;
use php_c2rust_msgpack::ext_msgpack_msgpack as msgpack;
#[cfg(unix)]
use php_c2rust_ext::ext_pcntl_pcntl as pcntl;
#[cfg(unix)]
use php_c2rust_ext::ext_posix_posix as posix;
use php_c2rust_ext::ext_sodium_libsodium as sodium;
use php_c2rust_ext::ext_calendar_calendar as cal;
use php_c2rust_ext::ext_exif_exif as exif;
use php_c2rust_ext::ext_pdo_pgsql_pdo_pgsql as pdopg;
use php_c2rust_ext::ext_ldap_ldap as ldap;
use php_c2rust_ext::ext_pgsql_pgsql as pgsql;
use php_c2rust_ext::ext_bcmath_bcmath as bcmath;
use php_c2rust_ext::ext_soap_soap as soap;
use php_c2rust_ext::ext_xsl_php_xsl as xsl;
use php_c2rust_ext::ext_ftp_php_ftp as ftp;
use php_c2rust_ext::ext_dba_dba as dba;
use php_c2rust_ext::ext_ffi_ffi as ffi;
use php_c2rust_ext::ext_odbc_php_odbc as odbc;
use php_c2rust_ext::ext_tidy_tidy as tidy;
use php_c2rust_ext::ext_pdo_firebird_pdo_firebird as pdofb;
use php_c2rust_ext::ext_snmp_snmp as snmp;
use php_c2rust_ext::ext_enchant_enchant as enchant;
use php_c2rust_ext::ext_pdo_dblib_pdo_dblib as pdodblib;
use php_c2rust_ext::ext_readline_readline as readline;
use php_c2rust_ext::ext_readline_readline_cli as readline_cli;
use php_c2rust_ext::ext_bz2_bz2 as bz2;
use php_c2rust_ext::ext_pdo_odbc_pdo_odbc as pdoodbc;
use php_c2rust_ext::ext_sysvshm_sysvshm as sysvshm;
use php_c2rust_ext::ext_sysvmsg_sysvmsg as sysvmsg;
use php_c2rust_ext::ext_shmop_shmop as shmop;
use php_c2rust_ext::ext_sysvsem_sysvsem as sysvsem;
use crate::ext_ctype as ct;
use crate::ext_json as js;
use crate::ext_opcache_zend_accelerator_module as oc;
use crate::ext_opcache_zend_accelerator as accel;
use php_c2rust_date::ext_date as dt;
use crate::main_php_ini as ini;
use crate::zend_ini as zi;
use crate::zend_signal as zsig;
use crate::main_output as mo;
use crate::zend_alloc_shim_generated as shim;
use crate::ext_standard_basic_functions as bf;
use php_c2rust_standard::ext_standard_dir as dr;
use crate::main_streams_userspace as mus;
use php_c2rust_standard::ext_standard_exec as exc;
use php_c2rust_standard::ext_standard_password as pw;
use php_c2rust_standard::ext_standard_assert as ast;
use php_c2rust_standard::ext_standard_filters as sf;
use php_c2rust_standard::ext_standard_user_filters as uf;
use php_c2rust_standard::ext_standard_incomplete_class as ic;
use php_c2rust_standard::ext_standard_dl as dlm;
use php_c2rust_standard::ext_standard_proc_open as po;
use php_c2rust_standard::ext_standard_file as ef;
use php_c2rust_standard::ext_standard_browscap as bc;
use crate::main_streams as ms;
use crate::main_streams_plain_wrapper as mpw;
use crate::main_streams_memory as msm;
use php_c2rust_standard::ext_standard_math as em;
use crate::main_content_types as mct;
use crate::main_variables as mv;
use crate::zend_list as zl;
use crate::ext_standard_string as ss;
use php_c2rust_standard::ext_standard_image as ei;
use php_c2rust_standard::ext_standard_url_scanner_ex as us;
use php_c2rust_standard::ext_standard_var as ev;
use crate::main_fopen_wrappers as mfw;
use crate::main_streams_glob_wrapper as mgw;
use crate::ext_hash_hash as hh;
use crate::ext_pcre as pc;
use crate::ext_random_random as rr;
use crate::ext_spl_php_spl as spl;
use crate::ext_spl_exceptions as se;
use crate::ext_spl_iterators as si;
use crate::ext_spl_array as sa;
use crate::ext_spl_directory as sd;
use crate::ext_spl_dllist as sdl;
use crate::ext_spl_heap as sh;
use crate::ext_spl_fixedarray as sfa;
use crate::ext_spl_observer as so;
use crate::ext_reflection as rf;
use crate::zend_builtin_functions as zbf;
use crate::zend_API as api;
use crate::zend_attributes as at;
use crate::zend_closures as cl;
use crate::zend_default_classes as dc;
use crate::zend_enum as en;
use crate::zend_fibers as fb;
use crate::zend_generators as gen;
use crate::zend_iterators as it;
use crate::zend_weakrefs as wr;
use crate::zend_compile as c;
use crate::zend_constants as zc;
use crate::zend_execute as e;
use crate::zend_exceptions as ex;
use crate::zend_hash as h;
use crate::zend_interfaces as iface;
use crate::zend_observer as ob;
use crate::zend_operators as zo;
use crate::zend_optimizer as opt;
use crate::zend_execute_API as ea;
use crate::zend_extensions as ze;
use crate::zend_gc::gc_reset;
use crate::zend_language_scanner as s;
use crate::zend_string::{
    zend_interned_strings_activate, zend_string_copy, zend_string_init, zend_string_release,
};
use crate::zend_stream as zs;
use std::ffi::{c_char, CString};
use std::sync::{Mutex, Once};

static ACTIVATE_INTERNED: Once = Once::new();
static VM_INIT: Once = Once::new();
static GC_INIT: Once = Once::new();
static OUTPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static OUTPUT_STREAMING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Round 50: whether the output layer is active (C's OG(flags) &
/// PHP_OUTPUT_ACTIVATED). Error display and SAPI writes route on
/// it: while active, output_write appends to the capture (the
/// response under -S, the streamed stdout under the CLI); while
/// inactive — before php_output_activate() in request_startup, or
/// around the ini restore / after the flush in request_tail — C's
/// php_output_write falls through to php_output_direct (the
/// process's real stdout), so the harness writes straight to real
/// stdout too, never into the capture. That is the whole -S stdout
/// story: startup -d warnings (fired at INI registration, before
/// activation) and request-tail ini-restore warnings (fired after
/// the flush) belong on the server console, like the oracle's (its
/// stdout shows them once line-buffered; the round-49 "oracle
/// prints nothing" note was a stdio-buffering artifact — the
/// server was SIGTERM'd before its fully-buffered stdout flushed),
/// while script output belongs in the response only. Set true at
/// the per-request boundary in request_startup (next to
/// php_output_activate), flipped off around zend_ini_deactivate()
/// and after php_output_end_all() in request_tail; the next
/// request's boundary turns it back on.
static OUTPUT_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Round 19: live output for the CLI. C's CLI SAPI writes script
/// output to stdout as it is produced; the harness capture held it
/// until the request ended, so interactive children deadlocked: a
/// parent waiting on the child's stdout (ServerClientTestCase worker
/// notify, proc_open pipe tests) never saw output the child would
/// only emit at exit — 16 .phpt timeouts in the round-18 baseline.
/// When streaming is on, every captured write also goes straight to
/// real stdout (flushed). Enabled inside run_script_inner (after
/// the OUTPUT clear) for cli_mode only; the e2e tests keep the
/// capturing mode, so their assertions are unaffected.
fn output_write(bytes: &[u8]) {
    // Round 552: under php-cgi FastCGI, (*sapi_module.as_ptr()).ub_write is
    // sapi_fcgi_ub_write (cgi_main.c:1862): every write while a
    // FastCGI request is in flight goes out as FCGI_STDOUT
    // records — including the request-tail writes after
    // OUTPUT_ACTIVE flips off (ini-restore warnings, the
    // shutdown header send), which C sends through
    // php_output_direct into the same ub_write before
    // sapi_deactivate_module finishes the request. With no
    // request in flight (startup warnings before the accept
    // loop, usage) fcgi_ub_write returns false and the plain
    // handling below applies, like C writing to real stdout.
    if FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && crate::cgi::fcgi_ub_write(bytes)
    {
        return;
    }
    if !OUTPUT_ACTIVE.load(std::sync::atomic::Ordering::SeqCst) {
        // Round 50: output layer inactive — see OUTPUT_ACTIVE.
        // Never into the capture: a startup -d warning must not
        // land in a -S response, and a tail-restore warning must
        // not either (C flushes the response at shutdown step 3
        // and restores ini at step 9, after deactivation).
        use std::io::Write;
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        let _ = lock.write_all(bytes);
        let _ = lock.flush();
        return;
    }
    // Round 516: in server mode the ub_write goes to the
    // client socket once the headers are written, like C's
    // sapi_cli_server_ub_write — that is how a disconnected
    // client is noticed (php_handle_aborted_connection) and
    // an infinite echo+flush loop terminates instead of
    // wedging the single-threaded server (see
    // cli_server::server_ub_write). The capture keeps only
    // the unsent remainder.
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && crate::cli_server::server_ub_write(bytes)
    {
        return;
    }
    OUTPUT.lock().unwrap().extend_from_slice(bytes);
    if OUTPUT_STREAMING.load(std::sync::atomic::Ordering::SeqCst) {
        use std::io::Write;
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        let _ = lock.write_all(bytes);
        let _ = lock.flush();
    }
}

/// Round 542: the CLI shell callbacks (sapi/cli/cli.h
/// cli_shell_callbacks_t, php_cli.c:110-114). ext/readline's
/// MINIT installs readline_shell_write/ub_write/run into this
/// struct through dlsym(RTLD_DEFAULT,
/// "php_cli_get_shell_callbacks") — the binary is linked
/// --export-dynamic (build.rs), so the #[no_mangle] getter
/// below is found exactly like C's. Layout mirrors the
/// translated cli_shell_callbacks_t in
/// ext_readline_readline_cli.rs.
#[repr(C)]
pub struct CliShellCallbacks {
    pub cli_shell_write:
        php_zend_layout::OptRustFn2<*const c_char, usize, usize>,
    pub cli_shell_ub_write:
        php_zend_layout::OptRustFn2<*const c_char, usize, usize>,
    pub cli_shell_run: php_zend_layout::OptRustFn0<::core::ffi::c_int>,
}

pub static CLI_SHELL_CALLBACKS: php_zend_helpers::SyncCell<CliShellCallbacks> = php_zend_helpers::SyncCell::new(CliShellCallbacks {
    cli_shell_write: None,
    cli_shell_ub_write: None,
    cli_shell_run: None,
});

pub extern "C" fn php_cli_get_shell_callbacks() -> *mut CliShellCallbacks {
    CLI_SHELL_CALLBACKS.as_ptr()
}

fn capture_write(s: *const c_char, len: usize) -> usize {
    unsafe {
    // Round 542: C's sapi_cli_ub_write / sapi_cli_single_write
    // (php_cli.c:246-290): the ub_write callback runs first
    // (readline's records php_last_char and returns -1, so the
    // write proceeds; a non-(-1) return replaces it), then the
    // write callback runs as a side effect (cli.pager capture /
    // prompt_str capture) before the bytes go to stdout. The
    // callbacks are installed by readline's MINIT on every CLI
    // request, interactive or not (probed: -d cli.pager=...
    // duplicates -r output through the pager on the oracle).
    // Gated off in server mode: C's cli-server ub_write never
    // calls them.
    if !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && crate::zend_type_core::value_is_positive(len)
    {
        if let Some(ub) = (*CLI_SHELL_CALLBACKS.as_ptr()).cli_shell_ub_write {
            let wrote = ub(s, len);
            if wrote != usize::MAX {
                return wrote;
            }
        }
        if let Some(write) = (*CLI_SHELL_CALLBACKS.as_ptr()).cli_shell_write {
            write(s, len);
        }
    }
    let bytes = { php_zend_helpers::c_slice(s as *const u8, len) };
    output_write(bytes);
    len
    }
}

pub fn activate_interned_strings() {
    ACTIVATE_INTERNED.call_once(|| { zend_interned_strings_activate() });
}

// Round 16: the module registry (ReflectionExtension). C keeps a
// process-global `module_registry.get()` HashTable (Zend/zend_API.c), init'd
// by zend_startup (Zend/zend.c:1024, 32 buckets) and filled by
// zend_register_module_ex. The harness never registered modules, so
// the table stayed zero-initialised and `new ReflectionExtension(..)`
// segfaulted in zend_hash_str_find on the NULL arData; and every
// function/class carried EG(current_module) = a zeroed entry with a
// NULL name, so getClasses/getFunctions/getExtensionName could never
// attribute anything. The fix: init the registry once, add the real
// translated module entries (lowercase keys — the ctor lowercases its
// argument), and set EG(current_module) to the matching entry before
// each module's function/class registrations below, so the `.module`
// pointers the engine stores match the registry entries (getFunctions
// compares by pointer; getClasses by name). The standard entry is
// hand-built (basic_functions_module_entry was never translated):
// name "standard", module_number STANDARD_MODULE_NUMBER (7 since
// round 31 — C's standard is 7; 0 is Core's, see the
// round-31 note below). The number matches what the harness passes
// when registering the standard constants/ini entries, so
// getConstants/getINIEntries("standard") find them. The entry is
// created once (OnceLock + Box::leak) so its address is stable across
// requests; the per-request registrations below store that pointer.
// (Core/Zend classes — default classes, stdClass — registered
// under the real Core entry below since round 19.)
// Round 19: module numbers for the reflection partition. In C the
// numbers are assigned by zend_register_module_ex in startup order
// (Core first, so C's Core is 0); the harness never runs it, so the
// translated entries all carry the static 0 and every constant/ini
// entry registered with 0 landed on "standard" — getConstants /
// getINIEntries returned the whole world for every module, and
// getExtensionName() said "standard" for Core classes/functions.
// Round 22 corrected the Core/standard swap (C's Core is 0 — the
// translated TUs hardcode 0 in exactly the two Core places:
// `register_zend_constants_symbols(0)` for the E_* / TRUE / FALSE /
// NULL constants and `zend_register_standard_ini_entries` for the
// 13 Zend ini entries — so both attribute to Core, not
// "standard"); round 31 renumbered the rest to C's (see below).
// Each register_*_symbols / ini-table / MINIT call site passes its
// module's number.
// Round 19: the standard entry's deps (ext/standard/
// basic_functions.c:144, standard_deps): uri Required, session
// Optional — ReflectionExtension('standard')->getDependencies().
// MODULE_DEP_REQUIRED=1, MODULE_DEP_OPTIONAL=3 (Zend/zend_modules.h).
// Round 31: the round-19 note above is wrong a second time —
// the numbers ARE observable: `ReflectionExtension::__toString`
// prints `extension #N`, and the C CLI's `--re` exposes it
// (`--re json` is #5 in C, was #3 here). C assigns them by
// `zend_next_free_module()` in startup order (Zend/zend_API.c:3538),
// so the numbers below are C's, probed with oracle `--re <name>`
// Round 36: the oracle's module numbers after the sqlite3+mbstring
// reconfigure (probed with --re on the rebuilt oracle, 2026-12-03):
// Core 0, date 1, pcre 2, sqlite3 3, ctype 4, hash 5, json 6,
// lexbor 7 (not translated — no constant), mbstring 8, standard 9,
// SPL 10, mysqlnd 11, mysqli 12, Zend OPcache 13, PDO 14,
// pdo_mysql 15, pdo_sqlite 16, random 17, Reflection 18, uri 19.
// sqlite3 slotted in at #3 and mbstring at #8, shifting everything
// after them (round 31's numbers were Core 0, date 1, pcre 2,
// ctype 3, hash 4, json 5, lexbor 6, standard 7, SPL 8, mysqlnd 9,
// mysqli 10, OPcache 11, PDO 12, pdo_mysql 13, pdo_sqlite 14,
// random 15, Reflection 16, uri 17). The stamp sites and every
// register_*_symbols / ini-table call site below take these
// constants, so the renumbering propagates to the constant flags
// (the round-30 module-0 filter only cares 0 vs non-0) and the
// ini attribution (phpinfo resolves numbers to names through the
// stamped entries — the R22 attribution probe was re-run).
const CORE_MODULE_NUMBER: ::core::ffi::c_int = 0;
const STANDARD_MODULE_NUMBER: ::core::ffi::c_int = 30;
const DATE_MODULE_NUMBER: ::core::ffi::c_int = 1;
const JSON_MODULE_NUMBER: ::core::ffi::c_int = 28;
const HASH_MODULE_NUMBER: ::core::ffi::c_int = 25;
const PCRE_MODULE_NUMBER: ::core::ffi::c_int = 4;
const RANDOM_MODULE_NUMBER: ::core::ffi::c_int = 47;
// Round 542: readline #45 (probed oracle --re readline; oracle
// rebuilt --with-readline, GNU readline 8.2, 13 functions,
// 1 constant READLINE_LIB, 2 ini cli.pager/cli.prompt).
// Reflection..zip +1, redis 60 -> 61, cli_server 61 -> 62.
// 62 modules.
const READLINE_MODULE_NUMBER: ::core::ffi::c_int = 48;
const CTYPE_MODULE_NUMBER: ::core::ffi::c_int = 10;
// Round 497: curl #8; hash and everything after renumbered +1
// (probed oracle --re numbers; core..ctype unchanged).
const CURL_MODULE_NUMBER: ::core::ffi::c_int = 11;
const ZLIB_MODULE_NUMBER: ::core::ffi::c_int = 6;
const SPL_MODULE_NUMBER: ::core::ffi::c_int = 31;
const REFLECTION_MODULE_NUMBER: ::core::ffi::c_int = 49;
const OPCACHE_MODULE_NUMBER: ::core::ffi::c_int = 35;
const SESSION_MODULE_NUMBER: ::core::ffi::c_int = 50;
const SIMPLEXML_MODULE_NUMBER: ::core::ffi::c_int = 52;
const SOCKETS_MODULE_NUMBER: ::core::ffi::c_int = 55;
const LIBXML_MODULE_NUMBER: ::core::ffi::c_int = 2;
// Round 496: openssl #3; pcre and everything after renumbered +1
// (probed oracle --re numbers; core/date/libxml unchanged).
const OPENSSL_MODULE_NUMBER: ::core::ffi::c_int = 3;
const XML_MODULE_NUMBER: ::core::ffi::c_int = 63;
const XMLREADER_MODULE_NUMBER: ::core::ffi::c_int = 64;
const XMLWRITER_MODULE_NUMBER: ::core::ffi::c_int = 65;
// Round 498: zip #30 appended last (probed oracle --re numbers;
// cli_server 30 -> 31, everything else unchanged).
const ZIP_MODULE_NUMBER: ::core::ffi::c_int = 67;
// Round 499: dom #10 (probed oracle --re dom; lexbor #9 is the
// one missing module; hash and everything after renumbered +1).
const DOM_MODULE_NUMBER: ::core::ffi::c_int = 14;
// Round 500: lexbor #9 fills the gap dom left (probed oracle
// --re lexbor; no renumbering, cli_server stays 32).
const LEXBOR_MODULE_NUMBER: ::core::ffi::c_int = 13;
// Round 504: gd #11 (probed oracle --re gd; hash and everything
// after renumbered +1, zip 31 -> 32, cli_server 32 -> 33).
const GD_MODULE_NUMBER: ::core::ffi::c_int = 22;
// Round 513: gmp #13 (probed oracle --re gmp; hash and
// everything after renumbered +1, cli_server 37 -> 38).
const GMP_MODULE_NUMBER: ::core::ffi::c_int = 24;
// Round 545: gettext #23 (probed oracle --re gettext;
// oracle rebuilt --with-gettext, glibc libintl in libc,
// 10 functions incl. _ alias, 0 classes, 0 constants,
// 0 ini, no MINIT/RINIT in the C module entry).
// gmp..zip +1, redis 63 -> 64, cli_server 64 -> 65.
// 65 modules.
const GETTEXT_MODULE_NUMBER: ::core::ffi::c_int = 23;
// Round 508: filter #11 (probed oracle --re filter; gd and
// everything after renumbered +1, zip 32 -> 33, cli_server
// 33 -> 34).
const FILTER_MODULE_NUMBER: ::core::ffi::c_int = 20;
// Round 514: fileinfo #11 (probed oracle --re fileinfo; filter
// and everything after renumbered +1, cli_server 38 -> 39).
const FILEINFO_MODULE_NUMBER: ::core::ffi::c_int = 19;
// Round 509: Phar #24 (probed oracle --re phar; random and
// everything after renumbered +1, zip 33 -> 34, cli_server
// 34 -> 35).
const PHAR_MODULE_NUMBER: ::core::ffi::c_int = 45;
// Round 511: iconv #14 (probed oracle --re iconv; json and
// everything after renumbered +1, zip 34 -> 35, cli_server
// 35 -> 36).
const ICONV_MODULE_NUMBER: ::core::ffi::c_int = 26;
// Round 518: intl #17 (probed oracle --re intl; json and
// everything after renumbered +1, cli_server 39 -> 40).
const INTL_MODULE_NUMBER: ::core::ffi::c_int = 27;
// Round 512: tokenizer #31 (probed oracle --re tokenizer;
// uri/xml/xmlreader/xmlwriter/zip renumbered +1, cli_server
// 36 -> 37).
const TOKENIZER_MODULE_NUMBER: ::core::ffi::c_int = 61;
const URI_MODULE_NUMBER: ::core::ffi::c_int = 62;
const MYSQLI_MODULE_NUMBER: ::core::ffi::c_int = 33;
const MYSQLND_MODULE_NUMBER: ::core::ffi::c_int = 32;
const PDO_MODULE_NUMBER: ::core::ffi::c_int = 37;
const PDO_MYSQL_MODULE_NUMBER: ::core::ffi::c_int = 40;
const PDO_SQLITE_MODULE_NUMBER: ::core::ffi::c_int = 43;
const SQLITE3_MODULE_NUMBER: ::core::ffi::c_int = 5;
const MBSTRING_MODULE_NUMBER: ::core::ffi::c_int = 16;
// Round 35: the cli_server module number. C's own number for it is
// unobservable under -S (no --re there; ReflectionExtension never
// prints it), so this takes the next free number after the round-36
// renumbering (0-19 used; 7 is lexbor's). It only has to be
// consistent within the harness: the same number is passed when
// registering the cli_server ini entries, so
// getINIEntries("cli_server") and the phpinfo section find them.
// Round 525: redis #40 (probed oracle --re redis with the shared
// phpredis build loaded; get_loaded_extensions lists redis last,
// after zip). cli_server moves 40 -> 41 (unobservable, see above).
// Round 526: pcntl #25 and posix #30 (probed oracle --re pcntl /
// --re posix; oracle rebuilt --enable-pcntl --enable-posix, posix
// is default-on upstream but --disable-all had turned it off).
// PDO/pdo_mysql/pdo_sqlite/Phar renumber +1, random..zip +2,
// redis 40 -> 42, cli_server 41 -> 43.
#[cfg(unix)]
const PCNTL_MODULE_NUMBER: ::core::ffi::c_int = 36;
#[cfg(unix)]
const POSIX_MODULE_NUMBER: ::core::ffi::c_int = 46;
// Round 527: calendar #7, exif #13, sodium #38 (probed oracle
// --re; oracle rebuilt --with-sodium --enable-calendar
// --enable-exif). Adding exif re-sorted the dependency order:
// mbstring 19 -> 12 (exif's optional mbstring dep), and the
// loaded/MINIT order moved mbstring+SPL before fileinfo and
// libxml before mysqlnd (see the registry/phase moves below).
// redis 42 -> 45, cli_server 43 -> 46.
const CALENDAR_MODULE_NUMBER: ::core::ffi::c_int = 9;
const EXIF_MODULE_NUMBER: ::core::ffi::c_int = 17;
const SODIUM_MODULE_NUMBER: ::core::ffi::c_int = 56;
// Round 528: ldap #22, pdo_pgsql #31, pgsql #33 (probed oracle
// --re; oracle rebuilt --with-pdo-pgsql --with-pgsql --with-ldap
// --with-ldap-sasl, libpq 16.16 + OpenLDAP 2.6.10 both sides).
// standard..mysqli +1 (ldap), pcntl/PDO/pdo_mysql +1,
// pdo_sqlite +2, Phar..zip +3, redis 45 -> 48, cli_server
// 46 -> 49. 49 modules.
const LDAP_MODULE_NUMBER: ::core::ffi::c_int = 29;
const PDO_PGSQL_MODULE_NUMBER: ::core::ffi::c_int = 42;
const PGSQL_MODULE_NUMBER: ::core::ffi::c_int = 44;
const REDIS_MODULE_NUMBER: ::core::ffi::c_int = 68;
// Round 553: apcu #69 (probed oracle --re apcu with the shared
// apcu.so loaded after redis.so; get_loaded_extensions lists
// ...,zip,redis,apcu last). cli_server 69 -> 70 (unobservable).
// In CGI mode cgi-fcgi #68 and redis #69 shift apcu to #70,
// mirroring the oracle load order (SAPI module, then shared
// redis, then shared apcu). 70 modules.
const APCU_MODULE_NUMBER: ::core::ffi::c_int = 69;
// Round 554: imagick #70 (probed oracle --re imagick with the
// shared imagick.so loaded after redis.so + apcu.so;
// get_loaded_extensions lists ...,zip,redis,apcu,imagick last,
// 71 modules). cli_server 70 -> 71 (unobservable). In CGI mode
// cgi-fcgi #68, redis #69 and apcu #70 shift imagick to #71,
// mirroring the oracle load order (SAPI module, then the shared
// extensions in -d extension= order).
const IMAGICK_MODULE_NUMBER: ::core::ffi::c_int = 70;
// Round 610: xdebug #71 (probed oracle --re xdebug with the
// shared xdebug.so loaded as zend_extension after redis/apcu/
// imagick; get_loaded_extensions lists ...,zip,redis,apcu,
// imagick,xdebug last, 72 modules; [Zend Modules] Xdebug
// before Zend OPcache). cli_server 71 -> 72 (unobservable).
// In CGI mode cgi-fcgi #68 shifts xdebug to #72, mirroring
// the oracle load order.
const XDEBUG_MODULE_NUMBER: ::core::ffi::c_int = 71;
// Round 618: event #72 (PECL event 4.0.2, loaded after xdebug
// in the oracle probe order redis/apcu/imagick/xdebug/event;
// get_loaded_extensions lists ...,imagick,xdebug,event last,
// 73 modules). cli_server 72 -> 73 (unobservable). In CGI
// mode cgi-fcgi #68 shifts event to #73.
const EVENT_MODULE_NUMBER: ::core::ffi::c_int = 72;
// Round 622: igbinary #73 + msgpack #74 (PECL serializers,
// loaded after event in the oracle probe order
// redis/apcu/imagick/xdebug/event/igbinary/msgpack;
// get_loaded_extensions lists ...,event,igbinary,msgpack
// last, 75 modules). cli_server 73 -> 75 (unobservable).
// In CGI mode cgi-fcgi #68 shifts igbinary to #74 and
// msgpack to #75.
const IGBINARY_MODULE_NUMBER: ::core::ffi::c_int = 73;
const MSGPACK_MODULE_NUMBER: ::core::ffi::c_int = 74;
const CLI_SERVER_MODULE_NUMBER: ::core::ffi::c_int = 75;
fn xdebug_module_number() -> ::core::ffi::c_int {
    XDEBUG_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
fn event_module_number() -> ::core::ffi::c_int {
    EVENT_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
fn igbinary_module_number() -> ::core::ffi::c_int {
    IGBINARY_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
fn msgpack_module_number() -> ::core::ffi::c_int {
    MSGPACK_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
fn apcu_module_number() -> ::core::ffi::c_int {
    APCU_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
fn imagick_module_number() -> ::core::ffi::c_int {
    IMAGICK_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
// Round 547: cgi-fcgi #68 in CGI mode (probed oracle php-cgi
// get_loaded_extensions: ...,zip,cgi-fcgi,redis — the SAPI module
// registers before the shared redis extension), so redis shifts
// to #69 there; CLI/server keep redis #68 (cli_server #69).
const CGI_MODULE_NUMBER: ::core::ffi::c_int = 68;
fn redis_module_number() -> ::core::ffi::c_int {
    REDIS_MODULE_NUMBER
        + CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) as ::core::ffi::c_int
}
// Round 529: bcmath #7 (probed oracle --re; oracle rebuilt
// --enable-bcmath, 14 functions, BcMath\\Number, 0 constants,
// 1 ini bcmath.scale). calendar..zip +1, redis 48 -> 49,
// cli_server 49 -> 50. 50 modules.
const BCMATH_MODULE_NUMBER: ::core::ffi::c_int = 7;
// Round 543: bz2 #8 (probed oracle --re bz2; oracle rebuilt
// --with-bz2, system libbz2 1.0.8, 10 functions, 0 classes,
// 0 constants, 0 ini, no deps). calendar..zip +1, redis
// 61 -> 62, cli_server 62 -> 63. 63 modules.
const BZ2_MODULE_NUMBER: ::core::ffi::c_int = 8;
// Round 531: soap #41 (probed oracle --re; oracle rebuilt
// --enable-soap, 2 functions, 8 classes, 81 constants, 5 ini).
// sockets..zip +1, redis 49 -> 50, cli_server 50 -> 51.
// 51 modules.
const SOAP_MODULE_NUMBER: ::core::ffi::c_int = 54;
// Round 532: xsl #49 (probed oracle --re; oracle rebuilt
// --with-xsl, 0 functions, XSLTProcessor, 14 constants, 0 ini,
// deps libxml+dom Required). zip 49 -> 50, redis 50 -> 51,
// cli_server 51 -> 52. 52 modules.
const XSL_MODULE_NUMBER: ::core::ffi::c_int = 66;
// Round 533: ftp #17 (probed oracle --re; oracle rebuilt
// --enable-ftp, 36 functions, FTP\Connection, 11 constants,
// 0 ini, FTPS enabled via openssl). gd..zip +1, redis
// 51 -> 52, cli_server 52 -> 53. 53 modules.
const FTP_MODULE_NUMBER: ::core::ffi::c_int = 21;
// Round 534: dba #11 (probed oracle --re; oracle rebuilt
// --enable-dba, 15 functions, Dba\\Connection, 2 constants,
// 1 ini dba.default_handler, handlers gdbm dbm ndbm cdb
// cdb_make db1 db4 inifile flatfile tcadb lmdb).
// lexbor..zip +1, redis 52 -> 53, cli_server 53 -> 54.
// 54 modules.
const DBA_MODULE_NUMBER: ::core::ffi::c_int = 12;
// Round 535: FFI #16 (probed oracle --re FFI; oracle rebuilt
// --with-ffi, 0 functions, 5 classes FFI/Exception/
// ParserException/CData/CType, 0 module constants, 2 ini
// ffi.enable/ffi.preload). fileinfo..zip +1, redis 53 -> 54,
// cli_server 54 -> 55. 55 modules.
const FFI_MODULE_NUMBER: ::core::ffi::c_int = 18;
// Round 536: odbc #31 (probed oracle --re odbc; oracle rebuilt
// --with-unixODBC, unixODBC 2.3.12, 48 functions, 2 classes
// Odbc\Connection + Odbc\Result, 57 constants, 7 ini).
// opcache..zip +1, redis 54 -> 55, cli_server 55 -> 56.
// 56 modules.
const ODBC_MODULE_NUMBER: ::core::ffi::c_int = 34;
// Round 537: tidy #48 (probed oracle --re tidy; oracle rebuilt
// --with-tidy, libtidy 5.6.0, 24 functions, 2 classes
// tidy + tidyNode, 161 constants, 2 ini). tokenizer..zip +1,
// redis 55 -> 56, cli_server 56 -> 57. 57 modules.
const TIDY_MODULE_NUMBER: ::core::ffi::c_int = 60;
// Round 538: PDO_Firebird #35 (probed oracle --re PDO_Firebird;
// oracle rebuilt --with-pdo-firebird, Firebird 3.0.11 client,
// 0 functions, 1 class Pdo\Firebird, 0 module constants, 0 ini,
// dep pdo Required). pdo_mysql..zip +1, redis 56 -> 57,
// cli_server 57 -> 58. 58 modules.
const PDO_FIREBIRD_MODULE_NUMBER: ::core::ffi::c_int = 39;
// Round 539: snmp #46 (probed oracle --re snmp; oracle rebuilt
// --with-snmp, net-snmp 5.9.4.pre2, 24 functions, 2 classes
// SNMP + SNMPException, 21 constants, 0 ini, dep spl Required).
// soap..zip +1, redis 57 -> 58, cli_server 58 -> 59. 59 modules.
const SNMP_MODULE_NUMBER: ::core::ffi::c_int = 53;
// Round 540: enchant #14 (probed oracle --re enchant; oracle
// rebuilt --with-enchant, libenchant 2.3.3, 25 functions,
// 2 classes EnchantBroker + EnchantDictionary, 3 constants,
// 0 ini, no deps). mbstring..zip +1, redis 58 -> 59,
// cli_server 59 -> 60. 60 modules.
const ENCHANT_MODULE_NUMBER: ::core::ffi::c_int = 15;
// Round 541: pdo_dblib #36 (probed oracle --re pdo_dblib;
// oracle rebuilt --with-pdo-dblib, FreeTDS 1.3.17, 0 functions,
// 1 class Pdo\Dblib, 0 module constants, 0 ini, dep pdo
// Required). PDO_Firebird..zip +1, redis 59 -> 60,
// cli_server 60 -> 61. 61 modules.
const PDO_DBLIB_MODULE_NUMBER: ::core::ffi::c_int = 38;
// Round 544: PDO_ODBC #40 (probed oracle --re pdo_odbc;
// oracle rebuilt --with-pdo-odbc=unixODBC, unixODBC 2.3.12
// R536 root, 0 functions, 1 class Pdo\Odbc, 1 constant
// PDO_ODBC_TYPE="unixODBC", 0 ini, dep pdo Required).
// pdo_pgsql..zip +1, redis 62 -> 63, cli_server 63 -> 64.
// 64 modules.
const PDO_ODBC_MODULE_NUMBER: ::core::ffi::c_int = 41;
// Round 546: shmop #51, sysvmsg #57, sysvsem #58,
// sysvshm #59 (probed oracle --re each; oracle rebuilt
// --enable-sysvshm --enable-sysvmsg --enable-shmop
// --enable-sysvsem, SysV IPC in libc). shmop 6 functions
// + Shmop, sysvmsg 7 functions + SysvMessageQueue + 5
// MSG_* constants, sysvsem 4 functions + SysvSemaphore,
// sysvshm 7 functions + SysvSharedMemory; 0 ini each, no
// deps. SimpleXML..sodium +1, tidy..zip +4, redis
// 64 -> 68, cli_server 65 -> 69. 69 modules.
const SHMOP_MODULE_NUMBER: ::core::ffi::c_int = 51;
const SYSVMSG_MODULE_NUMBER: ::core::ffi::c_int = 57;
const SYSVSEM_MODULE_NUMBER: ::core::ffi::c_int = 58;
const SYSVSHM_MODULE_NUMBER: ::core::ffi::c_int = 59;

static MODULE_REGISTRY_INIT: Once = Once::new();

static STANDARD_ENTRY_INIT: Once = Once::new();
static STANDARD_ENTRY: php_zend_helpers::SyncCell<*mut c::_zend_module_entry> = php_zend_helpers::SyncCell::new(std::ptr::null_mut());

fn standard_module_entry() -> *mut c::_zend_module_entry {
    STANDARD_ENTRY_INIT.call_once(|| unsafe {
        let module = Box::leak(Box::new(std::mem::zeroed::<c::_zend_module_entry>()));
        module.type_0 = crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        module.name = b"standard\0".as_ptr() as *mut c_char;
        module.version = mm::PHP_VERSION.as_ptr();
        module.module_number = STANDARD_MODULE_NUMBER;
        // Round 34: the standard entry's info function. C's
        // basic_module_entry has PHP_MINFO_FUNCTION(basic)
        // (ext/standard/basic_functions.c:504), which prints
        // "Dynamic Library Support" (dl submodule) + "Path to
        // sendmail" (mail submodule) + the standard ini entries
        // (assert submodule). Without it php_info_print_module falls
        // back to the plain "Version" row (ext/standard/info.c:152)
        // — the same class of gap round 19 fixed for the Core entry
        // below (cross-module fn pointer, same transmute idiom).
        let info_func: unsafe fn(*mut bf::zend_module_entry) =
            bf::zm_info_basic;
        module.info_func = Some(std::mem::transmute(info_func));
        let deps = Box::leak(Box::new([
            c::_zend_module_dep {
                name: b"uri\0".as_ptr() as *const c_char,
                rel: ::core::ptr::null(),
                version: ::core::ptr::null(),
                type_0: 1,
            },
            c::_zend_module_dep {
                name: b"session\0".as_ptr() as *const c_char,
                rel: ::core::ptr::null(),
                version: ::core::ptr::null(),
                type_0: 3,
            },
            c::_zend_module_dep {
                name: ::core::ptr::null(),
                rel: ::core::ptr::null(),
                version: ::core::ptr::null(),
                type_0: 0,
            },
        ]));
        module.deps = deps.as_ptr();
        STANDARD_ENTRY.set(module as *mut c::_zend_module_entry);
    });
    { STANDARD_ENTRY.get() }
}

// Round 19: the real "Core" module entry (Zend/zend.c,
// core_module_entry, registered first by zend_startup). Hand-built
// like the standard entry above — the Zend TU was never translated
// as a module entry. Its classes are the default-classes sequence
// + stdClass, its functions are the 63 Zend builtins, its constants
// are register_main_symbols + PHP_CLI_PROCESS_TITLE + STDIN/OUT/ERR,
// its ini entries are the main table (mm::ini_entries). The entry
// is created once (Box::leak) so its address is stable; registered
// under "core" in the module registry below.
static CORE_ENTRY_INIT: Once = Once::new();
static CORE_ENTRY: php_zend_helpers::SyncCell<*mut c::_zend_module_entry> = php_zend_helpers::SyncCell::new(std::ptr::null_mut());

fn core_module_entry() -> *mut c::_zend_module_entry {
    CORE_ENTRY_INIT.call_once(|| unsafe {
        let module = Box::leak(Box::new(std::mem::zeroed::<c::_zend_module_entry>()));
        module.type_0 = crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        module.name = b"Core\0".as_ptr() as *mut c_char;
        module.version = mm::PHP_VERSION.as_ptr();
        // Round 19: the Core entry's info function (main/main.c:2414
        // sets it in php_module_startup, which the harness never
        // runs) — the translated zm_info_php_core prints the
        // "PHP Version" row + the Core ini entries. Without it
        // php_info_print_module falls back to the plain "Version"
        // row (ext/standard/info.c:152). Cross-module fn pointer,
        // so it needs the usual transmute (via a typed binding —
        // transmuting the zero-sized fn item directly is rejected).
        let info_func: unsafe fn(*mut mm::zend_module_entry) =
            mm::zm_info_php_core;
        module.info_func = Some(std::mem::transmute(info_func));
        module.module_number = CORE_MODULE_NUMBER;
        CORE_ENTRY.set(module as *mut c::_zend_module_entry);
    });
    { CORE_ENTRY.get() }
}

// Round 35: the "cli_server" module entry (sapi/cli/php_cli_server.c:491).
// C registers it at SAPI startup for the server SAPI only
// (sapi_cli_server_startup → php_module_startup(sapi,
// &cli_server_module_entry)); the plain CLI never has it (no
// cli_server section in `php -i`, ini_get('cli_server.color')
// fails, get_loaded_extensions() lacks it). Its only content is
// the cli_server.color ini entry (php_cli_server.c:469-471) and a
// MINFO that just displays the ini entries (DISPLAY_INI_ENTRIES).
// Registered last in the registry below when SERVER_MODE is on,
// matching the oracle's get_loaded_extensions() order (cli_server
// last). The entry is created once (Box::leak) so its address is
// stable.
static CLI_SERVER_ENTRY_INIT: Once = Once::new();
static CLI_SERVER_ENTRY: php_zend_helpers::SyncCell<*mut c::_zend_module_entry> = php_zend_helpers::SyncCell::new(std::ptr::null_mut());

/// Round 35: cli_server module globals (sapi/cli/php_cli_server.h:26-28):
/// a single `short color` field. OnUpdateBool writes one bool byte
/// at mh_arg1 (offset 0) into this struct, like C's
/// STD_PHP_INI_BOOLEAN.
#[repr(C)]
struct CliServerGlobals {
    color: bool,
}

static CLI_SERVER_GLOBALS: php_zend_helpers::SyncCell<CliServerGlobals> = php_zend_helpers::SyncCell::new(CliServerGlobals { color: false });

/// Round 54: read the cli_server.color ini value for the access log
/// (php_cli_server_log_response colors the line when
/// CLI_SERVER_G(color) is on AND stdout is a tty —
/// sapi/cli/php_cli_server.c:1208).
pub fn cli_server_color() -> bool {
    php_zend_helpers::ptr_ref(CLI_SERVER_GLOBALS.as_ptr()).color
    }

/// Round 35: the cli_server ini table (sapi/cli/php_cli_server.c:469-471):
/// one boolean entry, cli_server.color, default "0" (Off),
/// PHP_INI_ALL, OnUpdateBool into (*CLI_SERVER_GLOBALS.as_ptr()).color, boolean
/// displayer. The trailing all-zero entry is the terminator, like
/// every translated table.
static CLI_SERVER_INI_ENTRIES: php_zend_helpers::SyncStatic<[zi::zend_ini_entry_def; 2]> = php_zend_helpers::SyncStatic([
    zi::zend_ini_entry_def {
        name: b"cli_server.color\0" as *const u8 as *const c_char,
        on_modify: Some(zi::OnUpdateBool),
        mh_arg1: 0 as *mut ::core::ffi::c_void,
        mh_arg2: CLI_SERVER_GLOBALS.as_ptr() as *mut ::core::ffi::c_void,
        mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        value: b"0\0" as *const u8 as *const c_char,
        displayer: Some(zi::zend_ini_boolean_displayer_cb),
        value_length: 1,
        name_length: 16,
        modifiable: 7,
    },
    zi::zend_ini_entry_def {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        on_modify: None,
        mh_arg1: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        mh_arg2: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        mh_arg3: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        value: ::core::ptr::null::<::core::ffi::c_char>(),
        displayer: None,
        value_length: 0,
        name_length: 0,
        modifiable: 0,
    },
]);

/// Round 35: MINFO for cli_server — C's PHP_MINFO_FUNCTION(cli_server)
/// is just DISPLAY_INI_ENTRIES (php_cli_server.c:483-486). Cross-module
/// fn pointer, so it needs the usual transmute (via a typed binding —
/// transmuting the zero-sized fn item directly is rejected).
fn zm_info_cli_server(module: *mut c::_zend_module_entry) {
    unsafe {
    ini::display_ini_entries(std::mem::transmute(module));
    }
}

// Round 547: the cgi-fcgi module entry (cgi_main.c
// cgi_module_entry): MINIT only registers the ini table (done
// Once in INI_INIT below, like cli_server's), MINFO is
// DISPLAY_INI_ENTRIES, functions are the apache_* table
// registered in phase 1. Registered between zip and redis in
// CGI mode only (probed oracle php-cgi get_loaded_extensions).
static CGI_ENTRY_INIT: Once = Once::new();
static CGI_ENTRY: php_zend_helpers::SyncCell<*mut c::_zend_module_entry> = php_zend_helpers::SyncCell::new(std::ptr::null_mut());

use self::zm_info_cli_server as zm_info_cgi;

fn cgi_module_entry() -> *mut c::_zend_module_entry {
    CGI_ENTRY_INIT.call_once(|| unsafe {
        let module = Box::leak(Box::new(std::mem::zeroed::<c::_zend_module_entry>()));
        module.type_0 = crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        module.name = b"cgi-fcgi\0".as_ptr() as *mut c_char;
        module.version = mm::PHP_VERSION.as_ptr();
        let info_func: unsafe fn(*mut c::_zend_module_entry) =
            zm_info_cgi;
        module.info_func = Some(std::mem::transmute(info_func));
        module.module_number = CGI_MODULE_NUMBER;
        CGI_ENTRY.set(module as *mut c::_zend_module_entry);
    });
    { CGI_ENTRY.get() }
}

fn cli_server_module_entry() -> *mut c::_zend_module_entry {
    CLI_SERVER_ENTRY_INIT.call_once(|| unsafe {
        let module = Box::leak(Box::new(std::mem::zeroed::<c::_zend_module_entry>()));
        module.type_0 = crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        module.name = b"cli_server\0".as_ptr() as *mut c_char;
        module.version = mm::PHP_VERSION.as_ptr();
        let info_func: unsafe fn(*mut c::_zend_module_entry) =
            zm_info_cli_server;
        module.info_func = Some(std::mem::transmute(info_func));
        module.module_number = CLI_SERVER_MODULE_NUMBER;
        CLI_SERVER_ENTRY.set(module as *mut c::_zend_module_entry);
    });
    { CLI_SERVER_ENTRY.get() }
}

fn registry_add(name: &str, module: *mut c::_zend_module_entry) {
    unsafe {
    // Mirror zend_hash_str_add_ptr (Zend/zend_API.h): a zval holding
    // the pointer, type IS_PTR.
    let mut tmp = h::_zval_struct {
        value: h::_zend_value { lval: 0 },
        u1: h::C2RustUnnamed_0 { type_info: 0 },
        u2: h::C2RustUnnamed { next: 0 },
    };
    tmp.value.ptr = module as *mut ::core::ffi::c_void;
    tmp.u1.type_info = dt::IS_PTR as u32;
    let ht = std::mem::transmute::<*mut api::HashTable, *mut h::HashTable>(
        api::module_registry.as_ptr(),
    );
    let name_c = CString::new(name).unwrap();
    h::zend_hash_str_add(ht, name_c.as_ptr(), name.len(), &raw mut tmp);
    }
}

fn set_current_module(module: *mut c::_zend_module_entry) {
    unsafe {
    (*ea::executor_globals.as_ptr()).current_module = std::mem::transmute::<
        *mut c::_zend_module_entry,
        *mut ea::_zend_module_entry,
    >(module);
    }
}

/// Minimal request startup: the `zend_activate()` sequence minus the
/// parts that live in not-yet-translated TUs (see the module docs).
/// Each test is one "request": the compiler/executor state is reset
/// per test, the VM handler table is built once per process.
/// Round 17: apply one ini name=value pair via
/// zend_alter_ini_entry_chars_ex at ACTIVATE stage with
/// force_change, returning the zend_result. The stage matters:
/// chars_ex builds the stored value with
/// `zend_string_init(value, len, !(stage & IN_REQUEST))` — at
/// STARTUP stage the value is a PERSISTENT (malloc'd) string, and
/// zif_error_reporting releases a changed error_reporting value
/// with zend_string_release_ex(value, 0) — i.e. efree — which
/// corrupts the MM heap ("zend_mm_heap corrupted" after `-d
/// error_reporting=E_ALL` + a runtime error_reporting() call, 5
/// .phpt tests). At ACTIVATE stage the value is a normal
/// request string and the release matches. C avoids the hazard
/// differently: -d values land in configuration_hash.get() at startup
/// and php_ini_activate_config dups them non-persistent into the
/// entry at request start — ACTIVATE stage here is the same
/// outcome. Used by the CLI HARDCODED_INI below and the -d loop
/// in run_script_inner.
fn apply_ini_entry(name: &str, value: &str) -> zi::zend_result {
    unsafe {
    let n = CString::new(name).unwrap();
    let v = CString::new(value).unwrap();
    let name_zstr = zend_string_init(n.as_ptr(), name.len(), false);
    let rc = zi::zend_alter_ini_entry_chars_ex(
        std::mem::transmute(name_zstr),
        v.as_ptr(),
        value.len(),
        // Round 17 fix: ZEND_INI_USER, not ZEND_INI_SYSTEM. The
        // translated zend_alter_ini_entry_ex (faithful to
        // Zend/zend_ini.c:377) clobbers the entry's modifiable to
        // SYSTEM when stage == ACTIVATE && modify_type == SYSTEM,
        // which made every runtime ini_set() / ignore_user_abort()
        // on a -d or HARDCODED entry fail for the rest of the
        // request (bug72300, ini_set_types, default_charset all
        // regressed). C never hits that clobber for -d values: they
        // are applied once at STARTUP stage (php_init_config), and
        // the ACTIVATE+SYSTEM path is only php_ini_activate_config
        // for per-dir/per-host config, which the CLI has none of.
        // force_change=1 already bypasses the modifiable permission
        // check, so USER vs SYSTEM only gates the clobber here.
        // Stage stays ACTIVATE so the value is non-persistent
        // (the zend_mm_heap fix: STARTUP-stage values are
        // persistent and zif_error_reporting efrees them).
        zi::ZEND_INI_USER,
        zi::ZEND_INI_STAGE_ACTIVATE,
        1,
    );
    zend_string_release(name_zstr);
    rc
    }
}

/// Round 41: set an ini entry's BASE value without marking it
/// modified — the registration-time behaviour
/// (zend_register_ini_entries_ex reads the value from
/// configuration_hash.get() and installs it with modified=0,
/// orig_value=NULL). This replaces the per-request HARDCODED_INI
/// loop that used to live in request_startup and called
/// apply_ini_entry (zend_alter_ini_entry): the alter marks
/// modified=1, and ReflectionExtension::__toString prints a
/// `Default = ...` line for every modified entry, so `--re Core`
/// showed five spurious Default lines on Rust while the oracle
/// shows none. Deleting the loop outright fixed --re but broke 8
/// lib tests: lib-test requests run with an empty
/// configuration_hash.get(), so registration leaves the five at their
/// compiled-in defaults (html_errors=1, implicit_flush=0,
/// max_execution_time=30) and the tests' captured error output
/// came out HTML-formatted (display_errors_gate,
/// date_sunrise_sunset, d_startup_origin, exit_codes,
/// headers_cli, ini_bool_words_lib_path,
/// ini_value_forms_lib_path, mysqli_connect_report_off).
///
/// Mirror registration exactly: look the entry up in
/// EG(ini_directives); if its current value already equals the
/// target, do nothing — this is the CLI path, where the startup
/// buffer already installed the value at registration (and the
/// -S buffer omits the five, so the server keeps the core
/// defaults). Otherwise build an interned copy of the target,
/// fire the entry's on_modify at STARTUP stage (the same call
/// registration makes, so PG(html_errors) / PG(implicit_flush) /
/// EG(timeout_seconds) stay in sync — OnUpdateTimeout at STARTUP
/// stage only sets EG(timeout_seconds), no timer,
/// main/main.c:491), and — only if the handler left
/// entry->value untouched — swap the interned string in as the
/// value, releasing the old one (a no-op for the interned
/// compiled-in default). modified stays 0 and the entry never
/// enters modified_ini_directives, so request_tail's deactivate
/// cannot restore the value away. Guarded to unmodified entries
/// only: a modified entry belongs to deactivate, which restores
/// it to orig_value at request end.
fn set_ini_base_value(name: &str, value: &str) {
    unsafe {
    // The translated modules each re-declare the same C structs, so
    // pointers cross module boundaries only via transmute (the
    // codebase-wide idiom — see print_ini_diff's zstr_bytes calls).
    let entry = h::zend_hash_str_find_ptr(
        std::mem::transmute::<*mut ea::HashTable, *const h::HashTable>(
            (*ea::executor_globals.as_ptr()).ini_directives,
        ),
        name.as_ptr() as *const c_char,
        name.len(),
    ) as *mut zi::zend_ini_entry;
    if crate::zend_type_core::ptr_is_absent(entry.is_null()) || crate::zend_type_core::value_is_nonzero((*entry).modified) {
        return;
    }
    let cur = (*entry).value;
    if crate::zend_type_core::ptr_is_present(cur.is_null())
        && crate::zend_string::zend_string_equals_cstr(
            std::mem::transmute(cur),
            value.as_ptr() as *const c_char,
            value.len(),
        )
    {
        return;
    }
    let new_value = crate::zend_string::zend_string_init_interned_request(
        value.as_ptr() as *const c_char,
        value.len(),
        false,
    );
    let prev = (*entry).value;
    let mut ok = true;
    if let Some(on_modify) = (*entry).on_modify {
        let rc = on_modify(
            entry,
            std::mem::transmute(new_value),
            (*entry).mh_arg1,
            (*entry).mh_arg2,
            (*entry).mh_arg3,
            zi::ZEND_INI_STAGE_STARTUP,
        );
        if rc != zi::SUCCESS as ::core::ffi::c_int {
            ok = false;
        }
    }
    if ok && (*entry).value == prev {
        (*entry).value = std::mem::transmute(new_value);
        if crate::zend_type_core::ptr_is_present(prev.is_null()) {
            zend_string_release(std::mem::transmute(prev));
        }
    } else {
        // Handler failed (leave the entry alone — its compiled-in
        // default stands, as in registration's fallback) or the
        // handler installed its own value; our string is unused.
        zend_string_release(new_value);
    }
    }
}

/// Resolve one `-d name=value` pair to the value C applies (round 25).
/// The CLI parses -d pairs as ini syntax at startup (php_init_config
/// -> configuration_hash.get()): bare bool words become "1"/"" (the ini
/// scanner's BOOL_TRUE/BOOL_FALSE tokens) and bare constants /
/// expressions are evaluated (error_reporting=E_ALL -> "30719"). The
/// per-request loop used to apply the RAW pair, so `-d
/// auto_detect_line_endings=on` left ini_get() at "on" while the
/// oracle says "1" — and the re-apply re-fired the on_modify
/// deprecation and marked the entry modified, so the request-end
/// restore fired it a second time (oracle: 1 deprecation per process,
/// Rust: 2). Returns the resolved value plus whether the pair went
/// through the startup buffer (see the -d loop: pairs that did were
/// already applied at registration, so the loop must not re-apply
/// them — only the lib-test path, where run_script is called with ini
/// pairs but php_init_config ran with NULL entries, falls back to the
/// parser-equivalent path (normalize_ini_value_fallback)).
/// The value is None when the pair must NOT be applied at all: C's
/// ini parser failed on it (a trailing binary operator, an unclosed
/// quote or paren — e.g. `E_ALL&`) and prints a syntax error instead
/// of storing anything, leaving the entry at its compiled-in (or
/// previously set) value.
fn resolve_ini_value(name: &str, raw_value: &str) -> (Option<String>, bool) {
    unsafe {
        let n = CString::new(name).unwrap();
        let name_zstr = zend_string_init(n.as_ptr(), name.len(), false);
        let found = ini::cfg_get_entry_ex(std::mem::transmute(name_zstr));
        zend_string_release(name_zstr);
        if crate::zend_type_core::ptr_is_present(found.is_null()) {
            // configuration_hash.get() holds parsed strings for top-level
            // entries (a `foo[bar]=baz` pair would be an array).
            let zv: *mut z::zval = std::mem::transmute(found);
            if ((*zv).u1.type_info & 0xFF) as i32 == z::IS_STRING {
                let s: *mut z::zend_string = (*zv).value.str_0;
                if crate::zend_type_core::ptr_is_present(s.is_null()) {
                    let bytes =
                        php_zend_helpers::c_slice((*s).val.as_ptr() as *const u8, (*s).len);
                    return (
                        Some(String::from_utf8_lossy(bytes).into_owned()),
                        true,
                    );
                }
            }
        }
    }
    (
        // Round 27: the lib-test path never saw the startup buffer,
        // so the raw pair is normalized by the grammar-faithful
        // fallback (normalize_ini_value_fallback) — the bool-word
        // rule, php_ini_builder's quote rule, and the ini grammar's
        // bitwise-only expressions with ${VAR} expansion. See its
        // doc comment for what C does and what the fallback covers.
        normalize_ini_value_fallback(raw_value),
        false,
    )
}

/// Normalize a bare ini bool word the way the ini scanner does
/// (Zend/zend_ini_scanner.l:490-499): `true|on|yes` -> "1",
/// `false|off|no|none|null` -> "". Case-insensitive (verified
/// against the oracle: ON/On/YES/True all normalize). Only for a
/// whole, unquoted value — the scanner only emits BOOL_TRUE /
/// BOOL_FALSE for a bare word in ST_VALUE state, and leading /
/// trailing whitespace is eaten by the scanner.
fn normalize_ini_bool_word(value: &str) -> Option<String> {
    let v = value.trim();
    if v.contains('"') || v.contains('\'') {
        return None;
    }
    match v.to_ascii_lowercase().as_str() {
        "true" | "on" | "yes" => Some("1".to_string()),
        "false" | "off" | "no" | "none" | "null" => Some(String::new()),
        _ => None,
    }
}

/// Round 17: `cli_register_file_handles` (sapi/cli/php_cli.c:530) —
/// hand-written, mirrors the C: open php://stdin/stdout/stderr via
/// php_stream_open_wrapper_ex, set PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE
/// on each, convert to zvals with the php_stream_to_zval macro
/// (ZVAL_RES + __exposed = 1), and register the STDIN/STDOUT/STDERR
/// constants (flags 0, module 0). Per request, after the constants
/// table is rebuilt — this is what closes the round-16 constants
/// gap (oracle 547 vs Rust 544). C's version runs in do_cli after
/// request_startup; the harness runs it at the end of
/// request_startup for the same effect. One deviation: if an open
/// fails, C closes the other two streams (php_stream_close) and
/// registers nothing; php_stream_close is not translated, so this
/// returns without registering and leaks the opened streams — the
/// path is unreachable in practice (fds 0/1/2 always exist).
/// Round 505: C's static s_in_process (php_cli.c:528,555).
static S_IN_PROCESS: php_zend_helpers::SyncCell<*mut ms::php_stream> = php_zend_helpers::SyncCell::new(std::ptr::null_mut());

/// Round 505: php_auto_globals_create_globals (Zend/zend.c:918) —
/// $GLOBALS is registered as an auto-global but no variable is
/// created for it; access is handled specially by the compiler.
fn php_auto_globals_create_globals(
    _name: *mut c::zend_string,
) -> bool {
    false
}

fn cli_register_file_handles() {
    unsafe {
    let s_in = ms::_php_stream_open_wrapper_ex(
        b"php://stdin\0".as_ptr() as *const c_char,
        b"rb\0".as_ptr() as *const c_char,
        0,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
    );
    let s_out = ms::_php_stream_open_wrapper_ex(
        b"php://stdout\0".as_ptr() as *const c_char,
        b"wb\0".as_ptr() as *const c_char,
        0,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
    );
    let s_err = ms::_php_stream_open_wrapper_ex(
        b"php://stderr\0".as_ptr() as *const c_char,
        b"wb\0".as_ptr() as *const c_char,
        0,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
    );
    // Release stream resources, but don't free the underlying
    // handles (NO_RSCR_DTOR_CLOSE = 0x200).
    if crate::zend_type_core::ptr_is_present(s_in.is_null()) {
        (*s_in).flags |= ms::PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE as u32;
    }
    if crate::zend_type_core::ptr_is_present(s_out.is_null()) {
        (*s_out).flags |= ms::PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE as u32;
    }
    if crate::zend_type_core::ptr_is_present(s_err.is_null()) {
        (*s_err).flags |= ms::PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE as u32;
    }
    if crate::zend_type_core::ptr_is_absent(s_in.is_null()) || crate::zend_type_core::ptr_is_absent(s_out.is_null()) || crate::zend_type_core::ptr_is_absent(s_err.is_null()) {
        return;
    }
    // Round 505: C's s_in_process = s_in (php_cli.c:555) — the
    // PROCESS_STDIN loop reads lines from the SAME php_stream the
    // STDIN constant exposes, so a -F script's fread(STDIN, ...)
    // sees the stream buffer the line reader already filled
    // (sapi/cli/tests/010.phpt). The harness loop used std::io
    // separately, so the script saw EOF and the loop ran per line.
    S_IN_PROCESS.set(s_in);
    // php_stream_to_zval + zend_register_constant, one per handle.
    // The zval/resource/string types are each module's own
    // layout-identical copies — transmute across (established
    // pattern). The flags live in the value zval's u2.constant_flags:
    // ZEND_CONSTANT_SET_FLAGS(c, flags, module_number) puts the
    // module number in the high bits — STDIN/OUT/ERR are Core
    // constants (round 19), so the number is CORE_MODULE_NUMBER,
    // flags 0.
    for (stream, name, name_len) in [
        (
            s_in,
            b"STDIN\0".as_ptr() as *const c_char,
            5usize,
        ),
        (
            s_out,
            b"STDOUT\0".as_ptr() as *const c_char,
            6usize,
        ),
        (
            s_err,
            b"STDERR\0".as_ptr() as *const c_char,
            6usize,
        ),
    ] {
        let mut zv: zc::zval = { ::core::mem::zeroed() };
        zv.u1.type_info = dr::IS_RESOURCE as u32;
        zv.value.res = std::mem::transmute::<
            *mut ms::zend_resource,
            *mut zc::zend_resource,
        >((*stream).res);
        zv.u2.constant_flags = (CORE_MODULE_NUMBER << 8) as u32;
        (*stream).set___exposed(1);
        let name_zstr = crate::zend_string::zend_string_init_interned_request(
            name, name_len, false,
        );
        let mut constant = zc::zend_constant {
            value: zv,
            name: std::mem::transmute::<
                *mut crate::zend_string::zend_string,
                *mut zc::zend_string,
            >(name_zstr),
            filename: ::core::ptr::null_mut(),
            attributes: ::core::ptr::null_mut(),
        };
        zc::zend_register_constant(&raw mut constant);
    }
    }
}

/// Round 17: set the executable path for PHP_BINARY (sapi/cli/php.c
/// do_cli sets (*sapi_module.as_ptr()).executable_location = argv[0], and
/// php_module_startup's php_binary_init resolves it into
/// (*core_globals.as_ptr()).php_binary, from which register_main_symbols builds
/// the PHP_BINARY constant per request). The harness never calls
/// php_module_startup, so the CLI sets both directly here; the
/// CString is leaked. Deviation: php_binary_init resolves a bare
/// argv[0] against $PATH and realpath()s it; the harness stores the
/// raw argv[0] — the .phpt runner always invokes the CLI by absolute
/// path, so this only differs for a bare `php` invocation. For the
/// e2e tests (run_script) it is never called, so PHP_BINARY stays ""
/// as in round 16.
pub fn set_executable_location(path: &str) {
    unsafe {
    let c = CString::new(path).unwrap().into_raw();
    (*shim::sapi_module.as_ptr()).executable_location = c;
    (*mm::core_globals.as_ptr()).php_binary = c;
    }
}

/// Round 19: php.ini wiring (main/php_ini.c `php_init_config`,
/// sapi/cli/php_cli.c `do_cli`). The CLI sets these before
/// `run_script_named`, so they are in place when `request_startup`
/// runs `php_init_config` (once per process, before the ini tables
/// are registered):
/// - `set_ini_file`: `-c <path>` → `(*sapi_module.as_ptr()).php_ini_path_override`
///   (a file, or a directory to look for php.ini in, like C).
/// - `set_no_ini`: `-n` → `(*sapi_module.as_ptr()).php_ini_ignore = 1` (no
///   php.ini file and no scan dir, like C).
/// - `set_ini_entries`: the `(*sapi_module.as_ptr()).ini_entries` buffer C builds
///   from HARDCODED_INI + the `-d` pairs (see `build_ini_entries`);
///   `php_init_config` parses it last into `configuration_hash.get()`, so
///   `-d` overrides php.ini, and `zend_register_ini_entries_ex`
///   picks the values up as the entries' initial (global) values.
///   The CStrings are leaked, like `set_executable_location` above.
///   The e2e tests never call these (no php.ini, no -d at startup),
///   so `php_init_config` runs with a NULL override / NULL entries
///   there and only fills `configuration_hash.get()` if a php.ini happens
///   to be found on the search path (none is, in this tree).
pub fn set_ini_file(path: &str) {
    unsafe {
    let c = CString::new(path).unwrap().into_raw();
    (*shim::sapi_module.as_ptr()).php_ini_path_override = c;
    }
}

pub fn set_no_ini() {
    unsafe {
    (*shim::sapi_module.as_ptr()).php_ini_ignore = 1;
    }
}

pub fn set_ini_entries(entries: &str) {
    unsafe {
    let c = CString::new(entries).unwrap().into_raw();
    (*shim::sapi_module.as_ptr()).ini_entries = c;
    }
}

/// Round 19: format raw `-d` args the way C's `php_ini_builder_define`
/// (main/php_ini_builder.c:63-81) does, so the buffer `php_init_config`
/// parses at startup is byte-identical to the oracle's for the same
/// `-d` args. Rule per arg: split at the first `=`; if the value's
/// first byte is not alphanumeric and not `"`/`'` and the value is
/// non-empty, wrap the value in double quotes (`name="value"\n`);
/// otherwise append the arg verbatim + `\n`. No `=` → `name=1\n`
/// (php_ini_builder_unquoted). No escaping inside the quotes — the
/// builder copies verbatim, the ini scanner unescapes.
/// This takes the RAW args, not the parse_d pairs: parse_d strips one
/// layer of quotes (for the per-request -d loop in run_script_inner,
/// which applies values directly and so must see the parsed value),
/// but the buffer must keep them — the scanner reads a quoted value
/// as one string. With the quotes stripped first, a value like
/// `a=href,area=href,frame=src,form=` reaches the scanner unquoted
/// and it chokes on the `=` inside: bug44394 got a spurious
/// "PHP: syntax error, unexpected '='" on stderr plus a bogus
/// session.trans_sid_tags deprecation (OnUpdateSessionTags fires on
/// the partial value), while the oracle — whose builder kept the
/// quotes — parsed it cleanly. An unquoted -d with the same value
/// errors in the oracle too, and does so here as well (verbatim
/// append, same as C).
pub fn build_ini_entries(args: &[&str]) -> String {
    let mut out = String::new();
    for arg in args {
        match arg.split_once('=') {
            Some((name, value)) => {
                let needs_quotes = match value.chars().next() {
                    None => false,
                    Some(c) => !c.is_ascii_alphanumeric() && c != '"' && c != '\'',
                };
                out.push_str(name);
                out.push('=');
                if needs_quotes {
                    out.push('"');
                    out.push_str(value);
                    out.push('"');
                } else {
                    out.push_str(value);
                }
                out.push('\n');
            }
            None => {
                out.push_str(arg);
                out.push_str("=1\n");
            }
        }
    }
    out
}

static XDEBUG_HOOKS_INSTALLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static XDEBUG_RINIT_DONE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

// Round 620: per-request fixed overhead. The harness re-runs the
// whole MINIT region on every request (fresh function/class/
// constants/auto-globals tables, ~100 zm_startup_* calls
// re-registering thousands of functions/classes/constants).
// Measured on the VPS (R619/R620 profile): a tiny -S script ran
// ~99-110 req/s single-worker (~9-10ms/req) against the oracle's
// ~0.4ms, with interned-string init, page clearing, malloc and
// zend_register_functions dominating the profile — all of it
// re-registration. C runs MINIT once per process and each
// request only activates/deactivates (zend_deactivate discards
// the user entries above the persistent counts).
//
// Long-lived SAPIs only (cli-server -S, php-cgi FastCGI accept
// loop): the module-startup-only pass at process start captures
// a byte snapshot of the four registration tables; every later
// request restores the snapshot into the same table structs
// (undoing user functions/classes/constants, disable_functions
// deletions and opcache handler overrides from the previous
// request) and runs the startup region with FAST_REGISTRATION
// set, which short-circuits the central registration entry
// points (zend_register_functions, internal-class registration,
// class constants/properties, constants, auto-globals) to
// return the already-registered entry. The RINITs interleaved
// in the region still run per request in their original order,
// as do the opcache re-arm and every other per-request reset.
// The flag is cleared at the per-request boundary, so user code
// (define(), class/function declarations, dl()) registers
// normally. CLI and lib-test processes never take the snapshot
// and keep the exact old behaviour (each lib test simulates a
// fresh CLI invocation whose -d values may affect registration).
static FAST_REGISTRATION: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[no_mangle]
pub extern "C" fn fast_registration() -> bool {
    FAST_REGISTRATION.load(std::sync::atomic::Ordering::Relaxed)
}

/// C ABI for extension crates (phar MINIT must not re-capture
/// its own interceptors as the original handlers when the
/// registration snapshot already contains them).
#[no_mangle]
pub extern "C" fn php_c2rust_fast_registration() -> bool {
    fast_registration()
}

struct TableSnapshot {
    table: usize, // *mut h::HashTable, kept alive for the process
    gc_flags: u32,
    n_table_mask: u32,
    n_num_used: u32,
    n_num_of_elements: u32,
    n_table_size: u32,
    n_next_free_element: i64,
    // arHash (n_table_size u32) followed by the bucket array
    // (n_table_size Buckets), exactly the HT allocation layout.
    bytes: Vec<u8>,
}

struct RegistrationSnapshot {
    function_table: TableSnapshot,
    class_table: TableSnapshot,
    constants: TableSnapshot,
    auto_globals: TableSnapshot,
}

static REGISTRATION_SNAPSHOT: Mutex<Option<RegistrationSnapshot>> =
    Mutex::new(None);

fn snapshot_table(table: *mut h::HashTable) -> TableSnapshot {
    unsafe {
    // HT layout (zend_types.h): the union stores arData; the
    // hash array sits before it, HT_HASH_SIZE(nTableMask) =
    // (-nTableMask) * 4 bytes, then nTableSize buckets.
    let n_table_size = (*table).nTableSize;
    let hash_bytes =
        (-((*table).nTableMask as i32) as usize) * std::mem::size_of::<u32>();
    let bucket_bytes =
        n_table_size as usize * std::mem::size_of::<h::Bucket>();
    let mut bytes = vec![0u8; hash_bytes + bucket_bytes];
    php_zend_helpers::c_copy_nonoverlapping(
        ((*table).c2rust_unnamed.arData as *const u8).sub(hash_bytes),
        bytes.as_mut_ptr(),
        hash_bytes + bucket_bytes,
    );
    TableSnapshot {
        table: table as usize,
        gc_flags: (*table).gc.u.type_info,
        n_table_mask: (*table).nTableMask,
        n_num_used: (*table).nNumUsed,
        n_num_of_elements: (*table).nNumOfElements,
        n_table_size,
        n_next_free_element: (*table).nNextFreeElement,
        bytes,
    }
    }
}

fn restore_table(snap: &TableSnapshot) {
    unsafe {
    // Round 625: keep a grown table block instead of leaking it
    // (the old code malloc'd a fresh snapshot-size block on every
    // request whose predecessor grew the table, leaking the grown
    // block each time). The snapshot buckets are copied into the
    // existing block and the hash chains rebuilt for its (larger)
    // mask; only a shrunk table reallocates, freeing the old
    // persistent (malloc) block.
    let table = snap.table as *mut h::HashTable;
    let hash_bytes =
        (-(snap.n_table_mask as i32) as usize) * std::mem::size_of::<u32>();
    let cur_size = (*table).nTableSize;
    let cur_mask = (*table).nTableMask;
    if (*table).c2rust_unnamed.arData.is_null() || cur_size < snap.n_table_size {
        let old = if (*table).c2rust_unnamed.arData.is_null() {
            std::ptr::null_mut()
        } else {
            ((*table).c2rust_unnamed.arData as *mut u8)
                .sub((-(cur_mask as i32) as usize) * std::mem::size_of::<u32>())
        };
        let block = libc::malloc(snap.bytes.len()) as *mut u8;
        php_zend_helpers::c_copy_nonoverlapping(
            snap.bytes.as_ptr(),
            block,
            snap.bytes.len(),
        );
        (*table).c2rust_unnamed.arData =
            block.add(hash_bytes) as *mut h::Bucket;
        if !old.is_null() {
            libc::free(old as *mut std::ffi::c_void);
        }
        (*table).nTableMask = snap.n_table_mask;
        (*table).nTableSize = snap.n_table_size;
    } else if cur_size == snap.n_table_size {
        php_zend_helpers::c_copy_nonoverlapping(
            snap.bytes.as_ptr(),
            ((*table).c2rust_unnamed.arData as *mut u8).sub(hash_bytes),
            snap.bytes.len(),
        );
        (*table).nTableMask = snap.n_table_mask;
        (*table).nTableSize = snap.n_table_size;
    } else {
        // Grown block: copy only the snapshot buckets, rebuild
        // arHash for the grown mask (HT_INVALID_IDX = -1 fill,
        // then prepend each live bucket to its chain).
        let ar_data = (*table).c2rust_unnamed.arData;
        php_zend_helpers::c_copy_nonoverlapping(
            snap.bytes.as_ptr().add(hash_bytes),
            ar_data as *mut u8,
            snap.n_num_used as usize * std::mem::size_of::<h::Bucket>(),
        );
        let hash_count = (-(cur_mask as i32)) as usize;
        std::ptr::write_bytes(
            (ar_data as *mut u32).sub(hash_count),
            0xff,
            hash_count,
        );
        for i in 0..snap.n_num_used {
            let bucket = ar_data.add(i as usize);
            if (*bucket).val.u1.type_info & 0xff == 0 {
                continue;
            }
            let idx = ((*bucket).h | cur_mask as u64) as i32;
            (*bucket).val.u2.next =
                *(ar_data as *mut u32).offset(idx as isize);
            *(ar_data as *mut u32).offset(idx as isize) = i;
        }
        // nTableMask / nTableSize keep the grown values.
    }
    (*table).gc.refcount = 1;
    (*table).gc.u.type_info = snap.gc_flags;
    (*table).nNumUsed = snap.n_num_used;
    (*table).nNumOfElements = snap.n_num_of_elements;
    (*table).nInternalPointer = 0;
    (*table).nNextFreeElement = snap.n_next_free_element;
    }
}

/// Round 625: destroy the user entries a request added above the
/// registration snapshot (classes / functions / constants), the
/// non-fast path of C's shutdown_executor +
/// zend_shutdown_executor_values (Zend/zend_execute_API.c)
/// adapted to the snapshot counts. The harness never shut the MM
/// down, so restore_table's memcpy simply discarded these
/// entries and every served request leaked its whole user
/// symbol surface (Laravel: ~6.3MB/request no-opcache, death at
/// ~44 requests under 256M). OPcache SHM entries are not
/// destroyed: immutable classes return inside destroy_zend_class,
/// persistent constants are skipped by flag, and internal
/// functions (dl() temporaries, already unloaded by the tail)
/// are skipped by type. Runs in request_tail (long-lived SAPIs
/// only) after shutdown functions, destructors and the symbol
/// table destroy, before the arena free.
/// Round 625: zend_hash_release (zend_types.h inline, no
/// exported symbol) for constant attributes.
fn hash_release(ht: *mut h::HashTable) {
    unsafe {
    if ht.is_null() {
        return;
    }
    // IS_ARRAY_IMMUTABLE (GC_IMMUTABLE) in the gc flags byte.
    if (*ht).gc.u.type_info & (1 << 6) != 0 {
        return;
    }
    (*ht).gc.refcount -= 1;
    if (*ht).gc.refcount == 0 {
        zend_hash_destroy(std::mem::transmute(ht));
        if (*ht).gc.u.type_info & (1 << 7) != 0 {
            libc::free(ht as *mut std::ffi::c_void);
        } else {
            crate::zend_alloc::_efree(ht as *mut std::ffi::c_void);
        }
    }
    }
}

fn destroy_user_entries_above_snapshot() {
    unsafe {
    if !long_lived_sapi() {
        return;
    }
    let (fn_used, class_used, const_used) = {
        let slot = REGISTRATION_SNAPSHOT.lock().unwrap();
        let Some(snap) = slot.as_ref() else {
            return;
        };
        (
            snap.function_table.n_num_used,
            snap.class_table.n_num_used,
            snap.constants.n_num_used,
        )
    };
    // Constants (reverse, like C): non-persistent only.
    {
        let ht = (*ea::executor_globals.as_ptr()).zend_constants as *mut h::HashTable;
        if !ht.is_null() && !(*ht).c2rust_unnamed.arData.is_null() {
            let mut idx = (*ht).nNumUsed;
            while idx > const_used {
                idx -= 1;
                let bucket = (*ht).c2rust_unnamed.arData.add(idx as usize);
                if (*bucket).val.u1.type_info & 0xff == 0 {
                    continue;
                }
                let cst = (*bucket).val.value.ptr as *mut zc::zend_constant;
                if cst.is_null()
                    || (*cst).value.u2.constant_flags & 0xff & 1 != 0
                {
                    // CONST_PERSISTENT: OPcache/preload entry.
                    continue;
                }
                crate::zend_variables::zval_ptr_dtor(std::mem::transmute(
                    &raw mut (*cst).value,
                ));
                if !(*cst).name.is_null() {
                    crate::zend_hash::zend_string_release_ex(
                        std::mem::transmute((*cst).name),
                        false,
                    );
                }
                if !(*cst).filename.is_null() {
                    crate::zend_hash::zend_string_release_ex(
                        std::mem::transmute((*cst).filename),
                        false,
                    );
                }
                if !(*cst).attributes.is_null() {
                    hash_release(std::mem::transmute((*cst).attributes));
                }
                crate::zend_alloc::_efree(cst as *mut std::ffi::c_void);
                if !(*bucket).key.is_null() {
                    crate::zend_hash::zend_string_release_ex(
                        std::mem::transmute((*bucket).key),
                        false,
                    );
                }
            }
        }
    }
    // Functions: user op_arrays only (internal = dl() temporary
    // or a re-registered handler, not ours to free).
    {
        let ht = (*c::compiler_globals.as_ptr()).function_table as *mut h::HashTable;
        if !ht.is_null() && !(*ht).c2rust_unnamed.arData.is_null() {
            let mut idx = (*ht).nNumUsed;
            while idx > fn_used {
                idx -= 1;
                let bucket = (*ht).c2rust_unnamed.arData.add(idx as usize);
                if (*bucket).val.u1.type_info & 0xff == 0 {
                    continue;
                }
                let func = (*bucket).val.value.ptr as *mut c::zend_op_array;
                if func.is_null()
                    || (*func).type_0 as i32 != c::ZEND_USER_FUNCTION
                {
                    continue;
                }
                crate::zend_opcode::zend_destroy_static_vars(
                    std::mem::transmute(func),
                );
                crate::zend_opcode::destroy_op_array(std::mem::transmute(
                    func,
                ));
                // No efree(func): user function op_arrays are
                // arena-allocated (zend_compile_func_decl_ex),
                // freed with the arena in the tail.
                if !(*bucket).key.is_null() {
                    crate::zend_hash::zend_string_release_ex(
                        std::mem::transmute((*bucket).key),
                        false,
                    );
                }
            }
        }
    }
    // Classes: first the per-request cleanup C runs over the
    // whole table (mutable data / internal static members /
    // method statics), then destroy the user classes above the
    // snapshot. Aliases share a ce: the cleanup helpers null
    // their map_ptr slots, so a second visit is a no-op, and
    // destroy_zend_class is refcounted per bucket like C.
    {
        let ht = (*c::compiler_globals.as_ptr()).class_table as *mut h::HashTable;
        if !ht.is_null() && !(*ht).c2rust_unnamed.arData.is_null() {
            let used = (*ht).nNumUsed;
            for idx in (0..used).rev() {
                let bucket = (*ht).c2rust_unnamed.arData.add(idx as usize);
                if (*bucket).val.u1.type_info & 0xff == 0 {
                    continue;
                }
                let ce =
                    (*bucket).val.value.ptr as *mut c::zend_class_entry;
                if ce.is_null() {
                    continue;
                }
                if (*ce).default_static_members_count != 0 {
                    crate::zend_opcode::zend_cleanup_internal_class_data(
                        std::mem::transmute(ce),
                    );
                }
                if !(*ce).mutable_data__ptr.is_null() {
                    crate::zend_opcode::zend_cleanup_mutable_class_data(
                        std::mem::transmute(ce),
                    );
                }
                // C zend_shutdown_executor_values releases the
                // backed enum table (case objects) and nulls
                // the field before destroy_zend_class runs.
                if (*ce).type_0 as i32 == c::ZEND_USER_CLASS
                    && !(*ce).backed_enum_table.is_null()
                {
                    hash_release(std::mem::transmute(
                        (*ce).backed_enum_table,
                    ));
                    (*ce).backed_enum_table = std::ptr::null_mut();
                }
                if idx < class_used {
                    continue;
                }
                if (*ce).type_0 as i32 != c::ZEND_USER_CLASS {
                    continue;
                }
                // Method statics (C: ZEND_HAS_STATIC_IN_METHODS
                // loop in zend_shutdown_executor_values).
                let ft = &raw mut (*ce).function_table as *mut h::HashTable;
                if !(*ft).c2rust_unnamed.arData.is_null() {
                    for mi in 0..(*ft).nNumUsed {
                        let mb = (*ft).c2rust_unnamed.arData.add(mi as usize);
                        if (*mb).val.u1.type_info & 0xff == 0 {
                            continue;
                        }
                        let m = (*mb).val.value.ptr as *mut c::zend_op_array;
                        if !m.is_null()
                            && (*m).type_0 as i32 == c::ZEND_USER_FUNCTION
                        {
                            crate::zend_opcode::zend_destroy_static_vars(
                                std::mem::transmute(m),
                            );
                        }
                    }
                }
                crate::zend_opcode::destroy_zend_class(std::mem::transmute(
                    &raw mut (*bucket).val,
                ));
                if !(*bucket).key.is_null() {
                    crate::zend_hash::zend_string_release_ex(
                        std::mem::transmute((*bucket).key),
                        false,
                    );
                }
            }
        }
    }
    }
}

/// Round 625: main-script op_arrays of the current request,
/// destroyed in request_tail (C destroys in zend_execute_script
/// right after execution; the harness defers to the tail so
/// shutdown functions/destructors can still call closures from
/// the main script, and a fatal bailout still frees it). The
/// old code never destroyed it at all.
static MAIN_OP_ARRAYS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn destroy_main_op_arrays() {
    unsafe {
    let ops: Vec<usize> = std::mem::take(&mut *MAIN_OP_ARRAYS.lock().unwrap());
    for op in ops {
        let op = op as *mut c::zend_op_array;
        if op.is_null() {
            continue;
        }
        crate::zend_opcode::zend_destroy_static_vars(std::mem::transmute(op));
        crate::zend_opcode::destroy_op_array(std::mem::transmute(op));
        crate::zend_alloc::_efree(op as *mut std::ffi::c_void);
    }
    }
}


/// Round 625: tracked CString leaks. The argv threading and
/// set_server_request used to into_raw() fresh CStrings every
/// request and leak them (~hundreds of bytes/request under -S).
/// Each registry is freed at the start of the next request of
/// the same kind, when nothing can still reference it.
static ARGV_CSTRINGS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static ARGV_VEC: Mutex<Option<(usize, usize, usize)>> = Mutex::new(None);
static SERVER_CSTRINGS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn tracked_cstring(
    registry: &Mutex<Vec<usize>>,
    cs: CString,
) -> *mut c_char {
    let ptr = cs.into_raw();
    registry.lock().unwrap().push(ptr as usize);
    ptr
}

fn free_tracked_cstrings(registry: &Mutex<Vec<usize>>) {
    unsafe {
    let ptrs: Vec<usize> = std::mem::take(&mut *registry.lock().unwrap());
    for ptr in ptrs {
        drop(CString::from_raw(ptr as *mut c_char));
    }
    }
}

fn long_lived_sapi() -> bool {
    SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
}

/// Round 620: capture the registration snapshot at the end of
/// the module-startup-only pass (see above). No-op outside the
/// long-lived SAPIs or when already captured.
fn capture_registration_snapshot() {
    unsafe {
    if !long_lived_sapi() {
        return;
    }
    let mut slot = REGISTRATION_SNAPSHOT.lock().unwrap();
    if slot.is_some() {
        return;
    }
    *slot = Some(RegistrationSnapshot {
        function_table: snapshot_table(
            (*c::compiler_globals.as_ptr()).function_table as *mut h::HashTable,
        ),
        class_table: snapshot_table(
            (*c::compiler_globals.as_ptr()).class_table as *mut h::HashTable,
        ),
        constants: snapshot_table(
            (*ea::executor_globals.as_ptr()).zend_constants as *mut h::HashTable,
        ),
        auto_globals: snapshot_table(
            (*c::compiler_globals.as_ptr()).auto_globals as *mut h::HashTable,
        ),
    });
    }
}

/// Round 620: restore the snapshot tables for a fast request.
/// Returns true when the snapshot exists (the caller then skips
/// the fresh-table allocation and the standard-constants
/// registration, and sets FAST_REGISTRATION for the region).
fn restore_registration_snapshot() -> bool {
    unsafe {
    if !long_lived_sapi() {
        return false;
    }
    let slot = REGISTRATION_SNAPSHOT.lock().unwrap();
    let Some(snap) = slot.as_ref() else {
        return false;
    };
    restore_table(&snap.function_table);
    restore_table(&snap.class_table);
    restore_table(&snap.constants);
    restore_table(&snap.auto_globals);
    (*c::compiler_globals.as_ptr()).function_table =
        snap.function_table.table as *mut c::_zend_array;
    (*c::compiler_globals.as_ptr()).class_table =
        snap.class_table.table as *mut c::_zend_array;
    (*c::compiler_globals.as_ptr()).auto_globals =
        snap.auto_globals.table as *mut c::_zend_array;
    (*ea::executor_globals.as_ptr()).zend_constants =
        snap.constants.table as *mut ea::HashTable;
    FAST_REGISTRATION.store(true, std::sync::atomic::Ordering::Relaxed);
    true
    }
}

pub fn request_startup() {
    unsafe {
    // Pure-rust r218: dl_test temporary-module provider (dl assess-12).
    php_c2rust_standard::ext_standard_dl::register_dl_test_provider(dl_test::get_module);
    // Round 605: the harness re-runs the MINIT region every
    // request; C runs MINIT under permanent interned storage
    // and switches to request storage at RINIT. A preload
    // cycle left the request (accel) handlers installed, so
    // the second request's MINIT interned through
    // accel_new_interned_string_for_php with counted=false
    // and got refcounted strings back (preload_restart_
    // hot_counters fatal). Switch to permanent here, back to
    // request before the OPcache re-arm below.
    crate::zend_string::zend_interned_strings_switch_storage(false);
    // Round 60: save the real thread errno for the server-mode
    // restore after the startup Onces below (see there).
    let saved_errno = { *libc::__errno_location() };
    // Round 54: clear the previous request's last error (see
    // clear_last_error) before anything in this request can raise
    // one — C clears it at the previous request's shutdown, so a
    // fatal/parse error must not leak into this request's access-log
    // line or error_get_last().
    clear_last_error();
    // Round 16: the harness IS the CLI SAPI (the C oracle is
    // sapi/cli/php) — set (*sapi_module.as_ptr()).name up front, before anything
    // reads it. `register_main_symbols` (below) registers PHP_SAPI
    // from (*sapi_module.as_ptr()).name and strlen(NULL) segfaults if this runs
    // later (it used to live in OUTPUT_INIT, after the constant
    // registrations). Idempotent; the zeroed static starts NULL.
    // Round 35: under -S the SAPI is the cli-server one, not the
    // plain CLI — C's cli_server_sapi_module
    // (sapi/cli/php_cli_server.c:807) has name "cli-server" and
    // pretty name "Built-in HTTP server", and the server sets
    // phpinfo_as_text = 0 (php_cli_server.c:2914) while the plain
    // CLI sets it to 1 (php_cli.c:1336). The harness served every
    // request as SAPI "cli" with text phpinfo() — probed: PHP_SAPI
    // and php_sapi_name() were "cli" (oracle: "cli-server") and a
    // served phpinfo() was plain text (oracle: HTML). SERVER_MODE
    // is set before the first served request and never set for the
    // -S -i/-v/-m immediates (they run as the plain CLI), so the
    // branch is exact on both paths.
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        (*shim::sapi_module.as_ptr()).name = b"cli-server\0".as_ptr() as *mut c_char;
        (*shim::sapi_module.as_ptr()).pretty_name = b"Built-in HTTP server\0".as_ptr() as *mut c_char;
        (*shim::sapi_module.as_ptr()).phpinfo_as_text = 0;
    } else if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        // Round 547: the CGI SAPI (sapi/cgi/cgi_main.c
        // sapi_cgi_module): name "cgi-fcgi", pretty "CGI/FastCGI",
        // HTML phpinfo (phpinfo_as_text stays 0).
        (*shim::sapi_module.as_ptr()).name = b"cgi-fcgi\0".as_ptr() as *mut c_char;
        (*shim::sapi_module.as_ptr()).pretty_name = b"CGI/FastCGI\0".as_ptr() as *mut c_char;
        (*shim::sapi_module.as_ptr()).phpinfo_as_text = 0;
    } else {
        (*shim::sapi_module.as_ptr()).name = b"cli\0".as_ptr() as *mut c_char;
        // Round 19: the CLI's pretty name (sapi/cli/php_cli.c) — phpinfo()
        // prints it as the "Server API" row; with it NULL the row is missing.
        (*shim::sapi_module.as_ptr()).pretty_name = b"Command Line Interface\0".as_ptr() as *mut c_char;
        // Round 17: phpinfo_as_text = 1 makes phpinfo() plain text like
        // the oracle CLI (php_cli.c:1336 — without it phpinfo() prints HTML).
        (*shim::sapi_module.as_ptr()).phpinfo_as_text = 1;
    }
    // Round 17: the rest of the CLI SAPI wiring (sapi/cli/php_cli.c).
    // The header_handler / send_headers are the CLI's own (the handler
    // discards every header, so headers_list() stays empty, like the
    // oracle); log_message gives the log_errors path somewhere to go
    // (php_log_err_with_severity calls it when set); and
    // register_server_variables fills $_SERVER (php_cli.c:317).
    // Idempotent assignments; the zeroed static starts NULL.
    // Round 19: in server mode there is no header handler (see
    // SERVER_MODE below) — C's cli-server SAPI has none, so
    // sapi_header_add_op stores every header in SG(sapi_headers)
    // for the server to send. The CLI handler
    // (sapi_cli_header_handler, returns 0) would free them instead,
    // and Location / Content-Length / X-* headers would never reach
    // the client. (One-line conditional in request_startup; the
    // current_module reset at the end of this function is untouched.)
    (*shim::sapi_module.as_ptr()).header_handler = if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 547: the CGI SAPI has no header handler either
        // (cgi_main.c sapi_cgi_module), so headers store in
        // SG(sapi_headers) for sapi_cgi_send_headers.
        None
    } else {
        Some(crate::zend_alloc_shim::sapi_cli_header_handler)
    };
    // Round 506: in server mode send_headers is the cli-server
    // one (sapi_cli_server_send_headers, php_cli_server.c:551):
    // it writes the header block to the client socket at the
    // first output/flush and returns SAPI_HEADER_SEND_FAILED
    // when the write fails, so headers_sent() goes back to
    // false on a reset connection (gh23425). The CLI no-op
    // reported success without writing anything. The current
    // client is registered by cli_server.rs per script dispatch
    // (begin_script_response); with none registered (static /
    // error dispatch never calls this) it reports success like
    // C's NULL-client branch.
    (*shim::sapi_module.as_ptr()).send_headers =
        if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            Some(crate::cli_server::sapi_cli_server_send_headers)
        } else if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            // Round 547: sapi_cgi_send_headers (cgi_main.c:371).
            Some(crate::cgi::sapi_cgi_send_headers)
        } else {
            Some(crate::zend_alloc_shim::sapi_cli_send_headers)
        };
    // Round 44: the SAPI flush fn, server mode only (see
    // sapi_server_flush in zend_alloc_shim.rs) — C's cli-server
    // SAPI flushes headers on flush() (sapi_cli_server_flush,
    // sapi/cli/php_cli_server.c:527), while the plain CLI SAPI
    // has no flush fn, so CLI flush() is a no-op there. The
    // harness never set one, so a served script's flush() never
    // sent its headers — observable when a router flush()es and
    // then declines to a static file (the oracle sends the
    // router's header block first, probed).
    (*shim::sapi_module.as_ptr()).flush = if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        Some(crate::zend_alloc_shim::sapi_server_flush)
    } else if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        // Round 547: sapi_cgi_flush (cgi_main.c:351).
        Some(crate::cgi::sapi_cgi_flush)
    } else {
        None
    };
    // Round 67: in server mode the log_message is the server's
    // (sapi_cli_server_log_message, sapi/cli/php_cli_server.c:800)
    // — it writes "[date] msg" through the server log, while the
    // CLI's writes the bare message. Without this a -S
    // display_startup_errors=0 startup warning logged as "PHP
    // Warning: ..." with no [date] prefix (round 66 gap); the
    // same switch covers request-time log lines (log_errors=1),
    // which C prefixes the same way.
    (*shim::sapi_module.as_ptr()).log_message = if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        Some(crate::cli_server::sapi_cli_server_log_message)
    } else if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        // Round 547: sapi_cgi_log_message (cgi_main.c:755).
        Some(crate::cgi::sapi_cgi_log_message)
    } else {
        Some(crate::zend_alloc_shim::sapi_cli_log_message)
    };
    // Round 35: in server mode the register function is the
    // cli-server one (sapi_cli_server_register_variables,
    // sapi/cli/php_cli_server.c:687) — C registers exactly the
    // server variables into $_SERVER, no environment import, no
    // argv/argc, no PATH_TRANSLATED. The CLI function is wrong
    // for the server: it imports the whole process environment
    // into $_SERVER, registers DOCUMENT_ROOT as "" and
    // SCRIPT_NAME/PHP_SELF from the filesystem path. SERVER_MODE
    // is set before the first served request and never set for
    // the -S -i/-v/-m immediates (plain CLI), so the branch is
    // exact on both paths.
    (*shim::sapi_module.as_ptr()).register_server_variables = if SERVER_MODE
        .load(std::sync::atomic::Ordering::SeqCst)
    {
        Some(crate::zend_alloc_shim::sapi_cli_server_register_variables)
    } else if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        // Round 547: sapi_cgi_register_variables (cgi_main.c:649)
        // — environment import + PHP_SELF.
        Some(crate::cgi::sapi_cgi_register_variables)
    } else {
        Some(crate::zend_alloc_shim::sapi_cli_register_variables)
    };
    // Round 547: the rest of the CGI SAPI wiring
    // (cgi_main.c sapi_cgi_module): activate/deactivate
    // (per-host/per-dir/user.ini), getenv, read_post (stdin,
    // content_length-bounded) and read_cookies (HTTP_COOKIE).
    // Explicitly cleared outside CGI mode so a lib-test process
    // can never inherit them.
    if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        (*shim::sapi_module.as_ptr()).activate = Some(crate::cgi::sapi_cgi_activate);
        (*shim::sapi_module.as_ptr()).deactivate = Some(crate::cgi::sapi_cgi_deactivate);
        // Round 552: cgi_main.c:1860-1867 overrides flush /
        // read_post / getenv / read_cookies with the sapi_fcgi_*
        // arms when fastcgi || bindpath (ub_write is the harness
        // capture, routed to fcgi_write in output_write). The
        // flush override lands on (*sapi_module.as_ptr()).flush here because
        // the generic CGI flush assignment above already ran.
        if FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            (*shim::sapi_module.as_ptr()).flush =
                Some(crate::cgi::sapi_fcgi_flush);
            (*shim::sapi_module.as_ptr()).getenv =
                Some(crate::cgi::sapi_fcgi_getenv);
            (*shim::sapi_module.as_ptr()).read_post =
                Some(crate::cgi::sapi_fcgi_read_post);
            (*shim::sapi_module.as_ptr()).read_cookies =
                Some(crate::cgi::sapi_fcgi_read_cookies);
        } else {
            (*shim::sapi_module.as_ptr()).getenv = Some(crate::cgi::sapi_cgi_getenv);
            (*shim::sapi_module.as_ptr()).read_post = Some(crate::cgi::sapi_cgi_read_post);
            (*shim::sapi_module.as_ptr()).read_cookies = Some(crate::cgi::sapi_cgi_read_cookies);
        }
    } else if !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        (*shim::sapi_module.as_ptr()).activate = None;
        (*shim::sapi_module.as_ptr()).deactivate = None;
        (*shim::sapi_module.as_ptr()).getenv = None;
        (*shim::sapi_module.as_ptr()).read_post = None;
        (*shim::sapi_module.as_ptr()).read_cookies = None;
    } else {
        // Server mode: read_post is set per request by
        // set_server_request (server_read_post over the socket
        // body) before run_script_file — do not clear it here
        // (round 547 first final run: 8 cli_server POST tests
        // saw empty $_POST).
        (*shim::sapi_module.as_ptr()).activate = None;
        (*shim::sapi_module.as_ptr()).deactivate = None;
        (*shim::sapi_module.as_ptr()).getenv = None;
        (*shim::sapi_module.as_ptr()).read_cookies = None;
    }
    // Round 17: reset EG(exit_status) per request. C zeroes the
    // executor globals at request start (init_executor); the
    // harness's translated init_executor doesn't touch it, so an
    // exit(3) in one request leaked its status into the next
    // request's die()/exit() (which never sets it — it stays 0
    // unless exit(N) sets it).
    (*ea::executor_globals.as_ptr()).exit_status = 0;
    // Round 516: reset PG(connection_status) per request
    // (php_request_startup, main/main.c:1927:
    // PG(connection_status) = PHP_CONNECTION_NORMAL). Without
    // it an aborted connection (see cli_server::server_ub_write)
    // would leave connection_aborted() true for every later
    // request in the long-lived server.
    (*mm::core_globals.as_ptr()).connection_status = mm::PHP_CONNECTION_NORMAL as i16;
    // Round 14 (rest): truncate CG(map_ptr_last) to the saved
    // post-startup value (see MAP_PTR_LAST_BASE below) — this is
    // C's zend_deactivate restoring the zend_activate-saved value,
    // and it is what invalidates previous requests' user-class
    // ce-cache entries (ZSTR_VALID_CE_CACHE checks the index
    // against map_ptr_last).
    // Round 510: the base is captured ONCE, when the first
    // module-startup region ends (see the capture at the
    // per-request boundary below), and never re-saved. The old
    // save-at-end-of-every-request_startup let it grow by the
    // per-startup map_ptr allocations (internal classes'
    // static-members/mutable-data slots, re-allocated by the
    // re-run MINITs) on every request: measured +6/request under
    // -S, from a first-request base of 6 — because the server's
    // module-startup pass had already allocated 270 slots
    // (Countable's ce-cache slot is index 6) before the first
    // request truncated map_ptr_last back to the unsaved base 0
    // and the user's class then took slot 6 itself. Request 2
    // still worked (Countable's refresh was skipped as invalid,
    // 6 !< 6, and the stale user entry was returned); by request
    // 3 the grown base (12) made slot 6 valid again, Countable's
    // re-registration refreshed it, and `new Benchmark` resolved
    // to Countable. C never has this: MINIT runs once,
    // global_map_ptr_last is fixed at zend_post_startup, and
    // zend_deactivate resets to it. The memset is zend_activate's
    // (Zend/zend.c:1335): every permanent slot (ce-cache,
    // static-members and mutable-data pointers) starts each
    // request cleared; the re-run MINITs below refresh the
    // internal ce-cache slots and re-allocate the rest above the
    // base, exactly where the previous request's user-class
    // slots are truncated away.
    let map_ptr_base = *MAP_PTR_LAST_BASE.lock().unwrap();
    (*c::compiler_globals.as_ptr()).map_ptr_last = map_ptr_base;
    if crate::zend_type_core::value_is_nonzero(map_ptr_base) && crate::zend_type_core::ptr_is_present((*c::compiler_globals.as_ptr()).map_ptr_real_base.is_null()) {
        std::ptr::write_bytes(
            ((*c::compiler_globals.as_ptr()).map_ptr_real_base as *mut *mut std::ffi::c_void)
                .add(z::zend_map_ptr_static_size.get()),
            0u8,
            map_ptr_base,
        );
    }
    gc_reset();
    c::init_compiler();
    // Mirror zend_startup (Zend/zend.c:1014-1021): malloc the global
    // function/class/auto-globals tables. Dtors are NULL here — the
    // real ZEND_FUNCTION_DTOR / ZEND_CLASS_DTOR now live in
    // zend_opcode.rs, but the tables are never destroyed in tests,
    // so NULL is fine. Without this, init_executor() segfaults on
    // EG(function_table)->nNumUsed.
    // Round 620: fast request in a long-lived SAPI — restore
    // the registration snapshot instead of fresh tables (see
    // capture_registration_snapshot). The region below then
    // runs with FAST_REGISTRATION set: registration entry
    // points return the existing entries, RINITs still run.
    let fast_request = restore_registration_snapshot();
    if !fast_request {
        let ft = libc::malloc(std::mem::size_of::<h::HashTable>()) as *mut h::HashTable;
        h::_zend_hash_init(ft, 1024, None, true);
        let ct = libc::malloc(std::mem::size_of::<h::HashTable>()) as *mut h::HashTable;
        h::_zend_hash_init(ct, 64, None, true);
        let ag = libc::malloc(std::mem::size_of::<h::HashTable>()) as *mut h::HashTable;
        h::_zend_hash_init(ag, 8, None, true);
        (*c::compiler_globals.as_ptr()).function_table = ft as *mut c::_zend_array;
        (*c::compiler_globals.as_ptr()).class_table = ct as *mut c::_zend_array;
        (*c::compiler_globals.as_ptr()).auto_globals = ag as *mut c::_zend_array;
    }
    // Mirror php_module_startup (main/main.c:2268): init the observer
    // lists and set both observer extensions to -1. Without this the
    // extension stays 0 (its C zero-initial value) and zend_execute
    // takes the observer path with a garbage handler pointer.
    // Round 549: Once-guarded — C runs it once at module startup;
    // re-running it per request wiped the fcall observer list a
    // shared extension's MINIT registered (ext/zend_test) and reset
    // the extension handles zend_observer_post_startup froze.
    static OBSERVER_STARTUP: Once = Once::new();
    OBSERVER_STARTUP.call_once(|| {
        ob::zend_observer_startup();
    });
    // Round 549: zend_activate's observer steps (Zend/zend.c:1338):
    // clear the internal run_time_cache (observer handler slots
    // start NULL each request; the block pemalloc'd by
    // zend_init_internal_run_time_cache is not zeroed) and reset
    // the current observed frame. Both no-ops until an observer
    // registers.
    {
        ze::zend_reset_internal_run_time_cache();
        ob::zend_observer_activate();
    }
    // Mirror zend_startup (Zend/zend.c:1017-1065): malloc + init the
    // global constants table, register TRUE/FALSE/NULL etc. Without
    // this, init_executor() segfaults on EG(zend_constants)->nNumUsed.
    if !fast_request {
        zc::zend_startup_constants();
        zc::zend_register_standard_constants();
    }
    // Round 21: mirror php_module_startup (main/main.c:2289-2290):
    // right after zend_startup, C calls zend_reset_lc_ctype_locale()
    // (LC_CTYPE -> "C.UTF-8", so mblen/mbrlen understand UTF-8) and
    // zend_update_current_locale(). The harness never ran either, so
    // the process stayed in the "C" locale and php_escape_shell_arg
    // (via libc mblen) dropped every non-ASCII byte — escapeshellarg
    // mangled UTF-8 paths and bug74589_utf8 failed. Once-guarded:
    // C runs it once at module startup, not per request.
    static LOCALE_INIT: std::sync::Once = std::sync::Once::new();
    LOCALE_INIT.call_once(|| {
        zo::zend_reset_lc_ctype_locale();
        zo::zend_update_current_locale();
    });
    // Round 12: mirror zend_startup (Zend/zend.c:3651):
    // `zend_version_info.set(strdup(ZEND_CORE_VERSION_INFO)`.
    // The harness never calls zend_startup, so get_zend_version()
    // returns NULL and phpinfo()'s Zend Engine section segfaults
    // on strlen(zend_version). The base is strdup'd (round 22),
    // so zend_append_version_info can realloc it); length is 57.
    static ZEND_VERSION_INIT: std::sync::Once = std::sync::Once::new();
    ZEND_VERSION_INIT.call_once(|| {
        // Round 22: strdup the base string (like C) instead of
        // pointing at the const: zend_append_version_info below
        // reallocs it, and realloc on the static const would
        // crash. Nothing frees it in tests (process lifetime).
        z::zend_version_info.set(libc::strdup(z::ZEND_CORE_VERSION_INFO.as_ptr()));
        z::zend_version_info_length.set(57);
        // Round 517: the OPcache Zend-extension entry is the real
        // translated one now. C registers it in the module MINIT
        // (zm_startup_zend_accelerator -> start_accel_extension) and
        // zend_startup_extensions() then runs accel_startup +
        // zend_append_version_info; the harness does both in the
        // OPCACHE_STARTUP Once at the end of the module-startup
        // region below (it needs the module registry, the ini
        // system and the compile/resolve/stream pointers wired).
        // Rounds 22/31 hand-built a hook-less entry here because
        // accel_startup would have called the zend_jit_init abort
        // stub; the JIT lifecycle entry points are faithful no-ops
        // now (zend_alloc_shim.rs), so only the list mechanism
        // (zend_startup, Zend/zend.c:959) is set up here.
        ze::zend_startup_extensions_mechanism();
    });
    // Round 19: main/main.c:2365 sets zuv.html_errors = 1
    // unconditionally in php_module_startup (it is never synced
    // with the html_errors ini, which the CLI forces to 0 via
    // HARDCODED_INI) and passes the table to
    // zend_set_utility_values. The harness never runs
    // php_module_startup, so (*zend_uv.as_ptr()).html_errors stayed false and
    // the highlight.* ini displayer (zend_ini_color_displayer_cb)
    // printed the bare values instead of the oracle's
    // `<span style="color: ...">...</span>` in phpinfo().
    (*z::zend_uv.as_ptr()).html_errors = true;
    // Round 19 (reflection agent — unblocks verification): the
    // `zend_printf_to_smart_str` / `zend_printf_to_smart_string`
    // wiring (round 8, moved up from the zend_startup wiring
    // section below) MUST run before the php_init_config Once
    // below: php_init_config formats ini values through
    // zend_spprintf_unchecked, which panics on the None expect
    // when zend_printf_to_smart_string is still unwired — every
    // request aborted at startup. In C the pointer is wired in
    // zend_startup (Zend/zend.c:972), before php_module_startup
    // runs php_init_config, so this move mirrors C order; the
    // assignment is idempotent, and the ini agent owns the final
    // placement. Mirror main/main.c:2282-2283 (`php_module_startup`
    // fills the `zend_utility_functions` table): wire both to
    // spprintf.c's implementations. Without this
    // `zend_vstrpprintf` / `zend_vspprintf` panic on the None
    // expect — which is what `zend_strpprintf` (number_format's
    // "%.*F") and the var_dump `%.*H` floats call. Cross-module fn
    // pointers need a transmute: each module has its own
    // layout-identical `smart_str` / `smart_string` types.
    let printf_to_smart_str_fn: unsafe extern "C" fn(
        *mut sp::smart_str,
        *const c_char,
        ::core::ffi::VaList,
    ) = sp::php_printf_to_smart_str;
    z::zend_printf_to_smart_str = Some(std::mem::transmute(printf_to_smart_str_fn));
    let printf_to_smart_string_fn: unsafe extern "C" fn(
        *mut sp::smart_string,
        *const c_char,
        ::core::ffi::VaList,
    ) = sp::php_printf_to_smart_string;
    z::zend_printf_to_smart_string = Some(std::mem::transmute(printf_to_smart_string_fn));
    // Round 19: wire `zend_get_configuration_directive_p.get()` (the
    // zend_startup equivalent, Zend/zend.c:968 — the harness never
    // calls zend_startup). `zend_register_ini_entries_ex` reads each
    // entry's initial value from `configuration_hash.get()` through this
    // pointer (zend.rs:4010); with it NULL every entry registered
    // with its compiled-in default, so `-d include_path=.` was lost
    // on `ini_restore()` and `ini_get("date.timezone")` ignored the
    // scanned ini file. The wrapper calls `ini::cfg_get_entry_ex`,
    // exactly what `php_get_configuration_directive_for_zend`
    // (main_main.rs:5876) does; the transmutes bridge the per-module
    // layout-identical `zend_string` / `zval` types. Must run before
    // PHP_INIT_CONFIG below (C wires it in zend_startup, before
    // php_module_startup runs php_init_config).
    fn get_configuration_directive_for_zend(
        name: *mut z::zend_string,
    ) -> *mut z::zval {
        unsafe {
        std::mem::transmute(ini::cfg_get_entry_ex(std::mem::transmute(name)))
            }
    }
    z::zend_get_configuration_directive_p.set(Some(get_configuration_directive_for_zend));
    // Round 27 (moved up from below, where round 25 put it):
    // `zend_startup` (Zend/zend.c:974) sets `zend_getenv.get()` from the
    // utility table (`zuf.getenv_function = sapi_getenv`,
    // main/main.c:2284) — before php_module_startup runs
    // php_init_config. The round-25 placement was AFTER the
    // php_init_config Once below, so a `-d` pair (or a php.ini
    // line) containing `${VAR}` aborted the process at startup:
    // php_init_config parses -d pairs through the real ini
    // parser, which expands `${VAR}` via `zend_ini_get_var` ->
    // `(*zend_getenv.as_ptr()).expect("non-null function pointer")` while the
    // pointer was still NULL (e.g. `-d
    // default_charset=${HOME}` -> exit 134, panic in a function
    // that cannot unwind). Same class as the round-19
    // zend_printf_to_smart_str move: php_init_config needs the
    // pointer wired first. Faithful as-is: the CLI SAPI never
    // sets (*sapi_module.as_ptr()).getenv (php_cli.c:438), so the hand-written
    // sapi_getenv returns NULL and the libc `getenv` fallback in
    // zend_ini_get_var resolves the variable — exactly like the
    // oracle. Same signature, no transmute needed. Idempotent
    // assignment, safe to run on every request_startup.
    z::zend_getenv.set(Some(crate::zend_alloc_shim::sapi_getenv));
    // Round 30: the main constants (`register_main_symbols`,
    // main/main_arginfo.h — PHP_VERSION/PHP_EOL/PHP_INT_MAX/PHP_OS/
    // PHP_OUTPUT_HANDLER_*/UPLOAD_ERR_* and 73 in all, plus PHP_SAPI
    // / PHP_BINARY from (*sapi_module.as_ptr()).name / (*core_globals.as_ptr()).php_binary).
    // Moved up from the MINIT block below: in C, php_module_startup
    // calls register_main_symbols (main/main.c:2321) BEFORE
    // php_init_config (main/main.c:2327), so a bare main constant in
    // a -d pair resolves at startup (`-d error_reporting=PHP_VERSION`
    // -> "8.5.14-dev", `-d error_reporting=PHP_SAPI` -> "cli")
    // instead of staying literal. Per request like the basic/file
    // symbols (the constants table is rebuilt per request); the call
    // needs only EG(zend_constants) (init'd above) + (*sapi_module.as_ptr()).name
    // (set to "cli" at the top of this function) + php_binary (set by
    // the CLI bin before the first request, NULL in lib tests — same
    // as before the move).
    // (STDIN/STDOUT/STDERR are NOT here: the CLI SAPI builds them
    // from the stdio streams with php_stream_to_zval, which is not
    // translated — recorded gap.)
    if !fast_request {
    mm::register_main_symbols(CORE_MODULE_NUMBER);
    }
    // Round 19: run the translated `php_init_config` (main/php_ini.c)
    // — the round-9 hash-only init above is subsumed by it: it does
    // the same `zend_hash_init(&*configuration_hash.as_ptr(), 8, NULL,
    // config_zval_dtor, true)` first (main/php_ini.c:418), which is
    // what keeps `cfg_get_entry("date.timezone")` (called by
    // `guess_timezone()` whenever no default timezone was set) from
    // segfaulting on the zero-initialized static — the round-9
    // diagnosis (HT_HASH_EX reading `((uint32_t*)NULL)[hash]`, wild
    // address 0xd2974ff0) still applies if the hash is never init'd.
    // Then it fills the hash, in C order: the php.ini file (`-c`
    // override via `(*sapi_module.as_ptr()).php_ini_path_override`, else the
    // PHPRC / "." / binary-dir / PHP_CONFIG_FILE_PATH search),
    // the `PHP_INI_SCAN_DIR` scan dir (in alphabetical order,
    // later files overriding earlier ones, building
    // `php_ini_scanned_files.get()`), and finally `(*sapi_module.as_ptr()).ini_entries`
    // (HARDCODED_INI + `-d` pairs, so `-d` overrides php.ini) —
    // plus `cfg_file_path` and `php_ini_opened_path.get()`. MUST run
    // before INI_INIT below: `zend_register_ini_entries_ex` reads
    // each entry's initial value from `configuration_hash.get()` via
    // `zend_get_configuration_directive`, so only values present
    // here become the entries' global values (that is what makes
    // `-d include_path=.` survive `ini_restore()`, and what
    // `get_cfg_var()` / `cfg_get_long()` read). Once-only, like C's
    // one `php_module_startup` per process: re-running would re-init
    // the hash and leak the old bucket array. The CLI sets the
    // override / ignore / entries before the first request (see the
    // `set_ini_*` setters); the e2e tests never do, so here it runs
    // with NULLs and finds no php.ini on the search path.
    // NOTE: `(*sapi_module.as_ptr()).ini_defaults` (the CLI's display_errors=1)
    // is deliberately NOT set: the runner always passes
    // `-d display_errors=1`, so it lands in `configuration_hash.get()`
    // via `ini_entries` anyway; a bare `php -n` would report
    // `get_cfg_var("display_errors")` as false instead of "1".
    static PHP_INIT_CONFIG: std::sync::Once = std::sync::Once::new();
    PHP_INIT_CONFIG.call_once(|| {
        ini::php_init_config();
    });
    // Round 12: wire the real ini system. Mirror php_module_startup
    // (main/main.c:2327-2334): `zend_ini_startup()` mallocs + inits
    // EG(ini_directives), then the core 86-entry table (main/main.c)
    // and Zend's own 14-entry table (Zend/zend.c) are registered,
    // then the file module's 5-entry table (ext/standard/file.c
    // MINIT's REGISTER_INI_ENTRIES).
    // `zend_register_ini_entries_ex` calls each entry's on_modify
    // handler with its default value (ZEND_INI_STAGE_STARTUP), so
    // EG(precision), PG(serialize_precision),
    // PG(allow_url_fopen/include) and FG(default_socket_timeout)
    // land on their C defaults — which is what lets the four
    // hand-set mirrors below go away. `zend_get_configuration_directive`
    // reads `configuration_hash.get()`, filled just above by
    // `php_init_config` (round 19), so php.ini / `-d` values override
    // the defaults here. Once-only: re-registering would fail —
    // zend_hash_add_ptr rejects the duplicate name and unregisters
    // the module's entries. The values persist across requests (NTS
    // globals). NOTE: the full php_module_startup is NOT called —
    // its extension-loading step runs separately (round 66:
    // php_ini_register_extensions between phase 1 and phase 2 below);
    // `php_init_config` is the only other part of it the harness runs.
    // And allow_url_include's C default is
    // "0", not "1" — the round-11 note said "1" for both; the
    // harness had been hand-setting it to true.
    // Round 36: init SG(known_post_content_types) BEFORE INI_INIT.
    // In C, sapi_startup() (main/SAPI.c:55) inits this hash before
    // php_module_startup() runs php_init_config() (main/main.c:2327),
    // and ini registration fires mbstring's
    // OnUpdate_mbstring_encoding_translation, which calls
    // sapi_unregister_post_entry() on the hash. The harness had the
    // init inside SAPI_CONTENT_TYPES_INIT below, AFTER INI_INIT —
    // zend_hash_str_del on the zeroed hash segfaulted at startup
    // (gdb: OnUpdate -> zend_hash_str_del, before any script
    // output). Once: request_startup runs per request in lib tests,
    // and re-initing would wipe the post entries registered by
    // SAPI_CONTENT_TYPES_INIT (which runs Once). The post-entry
    // registration itself stays in SAPI_CONTENT_TYPES_INIT (C
    // registers the entries in php_startup_sapi_content_types,
    // main.c:2368, after php_init_config).
    static KNOWN_POST_CONTENT_TYPES_INIT: Once = Once::new();
    KNOWN_POST_CONTENT_TYPES_INIT.call_once(|| {
        h::_zend_hash_init(
            std::mem::transmute(&raw mut (*shim::sapi_globals.as_ptr()).known_post_content_types),
            8,
            None,
            true,
        );
    });
    // Round 9: output buffering (main/output.c). Mirror
    // php_module_startup (main/main.c:2255, 2275): php_output_startup()
    // once, then route echo through php_output_write. The SAPI write
    // ((*sapi_module.as_ptr()).ub_write) is the harness capture.
    // php_output_direct.get() is pointed at the capture too (it is the
    // fallback for unbuffered/disabled writes).
    // Round 52: this Once runs BEFORE INI_INIT, not after it. C's
    // php_module_startup calls php_output_startup() before the
    // module MINITs, and php_output_startup() is what flips
    // php_output_direct.get() from its stderr default (main/output.c:98)
    // to stdout (output.c:142). The harness had it after INI_INIT,
    // so the round-52 cli_error_cb routing (display via
    // mo::php_output_write) sent startup warnings — the browscap
    // MINIT failure, the -d auto_detect_line_endings deprecation —
    // to real stderr instead of real stdout, failing the round-43
    // browscap and round-50 server-stdout tests. ((*sapi_module.as_ptr()).name
    // is set at the top of request_startup — register_main_symbols
    // needs it before this Once runs — and register_main_symbols
    // is above.)
    static OUTPUT_INIT: Once = Once::new();
    OUTPUT_INIT.call_once(|| {
        mo::php_output_startup();
        (*shim::sapi_module.as_ptr()).ub_write = Some(capture_write);
        mo::php_output_direct.set(Some(capture_write));
    });
    static INI_INIT: std::sync::Once = std::sync::Once::new();
    INI_INIT.call_once(|| {
        // Round 70: mirror zend_startup (Zend/zend.c:1059) — C sets
        // EG(error_reporting) = E_ALL & ~E_NOTICE before
        // php_init_config and before any ini registration, so a
        // core-table on_modify that warns at STARTUP stage
        // (OnChangeMemoryLimit for `-d memory_limit=0`,
        // OnChangeMaxMemoryLimit for `-d max_memory_limit=1`) is
        // not swallowed by cli_error_cb's error_reporting gate.
        // The harness never runs zend_startup, so
        // EG(error_reporting) was 0 here: the warning (and the
        // E_ERROR) never displayed, while the date.timezone
        // warning did — ext/date's MINIT registers after the Zend
        // table's error_reporting entry has already set E_ALL
        // (the core table registers before the Zend table, like
        // C's php_module_startup: core first, then
        // zend_register_standard_ini_entries). The Round 17
        // per-request reset below still governs runtime values;
        // this only covers the registration window, like C.
        (*ea::executor_globals.as_ptr()).error_reporting = z::E_ALL & !z::E_NOTICE;
        // Round 526 (H10): gc_globals_ctor (main/main.c:2266,
        // php_module_startup, before zend_startup and any ini
        // registration). The harness never called it, so the
        // translated static's zero-init stood in for the ctor:
        // gc_protected=false instead of true. With the default
        // zend.enable_gc=1 the ini on_modify gc_enable(true)
        // allocated the root buffer and gc_reset cleared
        // protected, masking it. With zend.enable_gc=0 (Psalm's
        // restart dumps gc_disable()'s state into its tmp ini, so
        // the restarted process starts that way) buf stayed NULL
        // with protected=false: gc_collect_cycles.get()() -> gc_compact
        // set first_unused=1, and the next gc_possible_root wrote
        // the root into buf[1] of a perealloc(NULL, 0) allocation
        // — heap corruption (free(): invalid size, exit 6) in
        // Psalm's EndToEnd subprocesses. C keeps gc_protected=1
        // while buf is NULL, so possible roots return early.
        crate::zend_gc::gc_globals_ctor();
        // Round 33: mysqlnd + mysqli GINITs run FIRST, before any
        // ini registration below. C runs GINITs at module startup,
        // before MINIT registers the ini entries — and registration
        // fires each entry's on_modify with its default value
        // (ZEND_INI_STAGE_STARTUP), so the ini defaults win over
        // the GINIT values. The harness had it backwards: INI_INIT
        // registered the tables first, then the GINITs ran later in
        // request_startup and clobbered the defaults — mysqlnd
        // net_read_timeout 31536000 (GINIT) over 86400 (ini default;
        // phpinfo "Read timeout" + real connection timeouts) and
        // mysqli default_port 0 over 3306 / default_socket NULL over
        // "" (the ini defaults). The GINITs MUST live in this Once,
        // not per-request: registration runs Once, so a per-request
        // GINIT would re-clobber the defaults on every request
        // after the first. (pcre precedent: its GINIT runs in the
        // same Once before its MINIT registers the ini entries.)
        // The first attempt hoisted the GINITs just before this
        // Once but left the later Once-block calls in place, so the
        // clobber survived — the later calls are removed below.
        mn::zm_globals_ctor_mysqlnd(mn::mysqlnd_globals.as_ptr());
        mi::zm_globals_ctor_mysqli(mi::mysqli_globals.as_ptr());
        // Round 36: sqlite3 (memset-zero) + mbstring GINITs, same
        // round-33 rule — before any ini registration below, since
        // registration fires each entry's on_modify with its
        // default. mbstring's GINIT sets the real defaults
        // (language, internal_encoding NULL, http_output pass,
        // filter_illegal_mode/substchar) that the on_modify
        // handlers then refine.
        sq::zm_globals_ctor_sqlite3(sq::sqlite3_globals.as_ptr());
        // Round 488: zlib GINIT, same round-33 rule.
        zb::zm_globals_ctor_zlib(zb::zlib_globals.as_ptr());
        // Round 489: session GINIT (zm_globals_ctor_ps), same rule.
        sess::zm_globals_ctor_ps(sess::ps_globals.as_ptr());
        // Round 490: sockets GINIT, same rule.
        sock::zm_globals_ctor_sockets(sock::sockets_globals.as_ptr());
        // Round 491: libxml GINIT, same rule.
        lx::zm_globals_ctor_libxml(lx::libxml_globals.as_ptr());
        // Round 492: xml GINIT (default_encoding = "UTF-8"), same rule.
        xm::zm_globals_ctor_xml(xm::xml_globals.as_ptr());
        mb::zm_globals_ctor_mbstring(mb::mbstring_globals.as_ptr());
        // Round 496: openssl GINIT, same round-33 rule (creates the
        // custom libctx; openssl.libctx on_modify reads it).
        ossl::zm_globals_ctor_openssl(ossl::openssl_globals.as_ptr());
        // Round 497: curl GINIT, same round-33 rule (inits the
        // persistent_curlsh hash for CurlSharePersistentHandle).
        cu::zm_globals_ctor_curl(cu::curl_globals.as_ptr());
        // Round 499: dom GINIT (suppress_warnings = false), same rule.
        dom::zm_globals_ctor_dom(dom::dom_globals.as_ptr());
        // Round 508: filter globals ctor (php_filter_init_globals,
        // called from ZEND_INIT_MODULE_GLOBALS in the C MINIT;
        // stripped from the per-request MINIT), same round-33
        // rule — before ini registration, whose on_modify handlers
        // write default_filter/default_filter_flags.
        filt::php_filter_init_globals(&mut *filt::filter_globals.as_ptr());
        // Round 509: phar GINIT (zm_globals_ctor_phar), same
        // round-33 rule — before ini registration, whose
        // phar.cache_list on_modify writes phar_globals.get(); also
        // builds the persistent mime_types hash and restores the
        // saved orig function handlers (zero on first run).
        phar::zm_globals_ctor_phar(phar::phar_globals.as_ptr());
        // Round 511: iconv GINIT (zm_globals_ctor_iconv), same
        // round-33 rule — NULLs input/output/internal_encoding
        // before ini registration, whose on_modify handlers
        // write them.
        icv::zm_globals_ctor_iconv(icv::iconv_globals.as_ptr());
        // Round 513: gmp GINIT (zm_globals_ctor_gmp), same
        // round-33 rule — mpz_init the three zpp_arg slots;
        // no ini entries read them, but the functions do.
        gmp::zm_globals_ctor_gmp(gmp::gmp_globals.as_ptr());
        // Round 518: intl GINIT (zm_globals_ctor_intl, memset 0),
        // same round-33 rule — before ini registration, whose
        // on_modify handlers write default_locale/error_level/
        // use_exceptions.
        intl::zm_globals_ctor_intl(intl::intl_globals.as_ptr());
        // Round 525: json GINIT (zm_globals_ctor_json), same
        // round-33 rule. It was never called before: json_encode()
        // passes its depth explicitly, so encode_max_depth
        // staying 0 was invisible until phpredis's JSON serializer
        // called php_json_encode() (which reads
        // JSON_G(encode_max_depth)) and every array/object lost
        // its closing bracket to the depth check.
        js::zm_globals_ctor_json(js::json_globals.as_ptr());
        // Round 526: pcntl GINIT (memset 0) + posix GINIT
        // (last_error = 0), same round-33 rule. Neither module
        // has ini entries (probed --ri: support row only).
        #[cfg(unix)]
        {
            pcntl::zm_globals_ctor_pcntl(pcntl::pcntl_globals.as_ptr());
            posix::zm_globals_ctor_posix(posix::posix_globals.as_ptr());
        }
        // Round 527: exif GINIT (NULLs the six encoding pointers +
        // tag_table_cache), same round-33 rule — before ini
        // registration, whose OnUpdateEncode/Decode handlers write
        // the defaults. calendar/sodium have no globals/ini.
        exif::zm_globals_ctor_exif(exif::exif_globals.as_ptr());
        // Round 528: ldap GINIT (num_links = 0) + pgsql GINIT
        // (memset, persistent connections hash, 10 type-regex
        // strings), same round-33 rule — before ini registration,
        // whose on_modify handlers write max_links/allow_persistent
        // etc. pdo_pgsql has no globals/ini.
        ldap::zm_globals_ctor_ldap(ldap::ldap_globals.as_ptr());
        pgsql::zm_globals_ctor_pgsql(pgsql::pgsql_globals.as_ptr());
        // Round 529: bcmath GINIT (bc_precision = 0, arena NULL,
        // bc_init_numbers() allocates the persistent _zero_/
        // _one_/_two_ bc_nums), same round-33 rule — before ini
        // registration, whose OnUpdateScale handler writes
        // bc_precision. Once only: re-running it would leak and
        // replace the persistent numbers.
        bcmath::zm_globals_ctor_bcmath(bcmath::bcmath_globals.as_ptr());
        // Round 531: soap GINIT (php_soap_init_globals: typemap/
        // error_code/sdl/encoding NULL, soap_version SOAP_1_1,
        // mem_cache NULL, decode_depth 0), same round-33 rule —
        // before ini registration, whose OnUpdate handlers write
        // cache_enabled/cache_dir/cache_ttl/cache_mode/cache_limit.
        soap::php_soap_init_globals(soap::soap_globals.as_ptr());
        // Round 534: dba GINIT (default_handler = "",
        // default_hptr NULL, persistent connections hash),
        // same round-33 rule — before ini registration, whose
        // OnUpdateDefaultHandler writes default_handler/
        // default_hptr.
        dba::zm_globals_ctor_dba(dba::dba_globals.as_ptr());
        // Round 535: ffi GINIT (memset + persistent predefined-
        // types hash), same round-33 rule — before ini
        // registration, whose OnUpdateFFIEnable/OnUpdateString
        // write restriction/preload. Once only: re-running it
        // would re-init the types hash.
        ffi::zm_globals_ctor_ffi(ffi::ffi_globals.as_ptr());
        // Round 536: odbc GINIT (num_persistent = 0, persistent
        // connections hash), same round-33 rule — before ini
        // registration, whose OnUpdateBool/OnUpdateLong write
        // allow_persistent/max_persistent/max_links/defaultlrl/
        // defaultbinmode/check_persistent/default_cursortype.
        // Once only: re-running it would re-init the hash and
        // drop live persistent connections.
        odbc::zm_globals_ctor_odbc(odbc::odbc_globals.as_ptr());
        // Round 539: snmp GINIT (valueretrieval =
        // SNMP_VALUE_LIBRARY), same round-33 rule. No ini
        // entries (probed --ri: NET-SNMP support/version rows
        // only). Once only: C has no RINIT, so a value set by
        // snmp_set_valueretrieval persists across requests.
        snmp::zm_globals_ctor_snmp(snmp::snmp_globals.as_ptr());
        // Round 541: pdo_dblib GINIT (memset 0 + err.sqlstate
        // points at the globals sqlstate buffer), same round-33
        // rule. No ini entries (probed --ri: PDO Driver for
        // FreeTDS/Sybase DB-lib + Flavour freetds rows only).
        // Once only: re-running it would orphan the error
        // strings RSHUTDOWN frees.
        pdodblib::zm_globals_ctor_dblib(pdodblib::dblib_globals.as_ptr());
        zi::zend_ini_startup();
        // Core table: main_main.rs's `ini_entries` (made pub by
        // fixup-main_main.py, round 12). The def struct is
        // layout-identical but distinct per module, so the pointer
        // is cast — same pattern as the ext_functions tables.
        let core = &raw const mm::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            core,
            CORE_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Zend's own table (Zend/zend.c:1090).
        z::zend_register_standard_ini_entries();
        // Round 22: var table moved up here, before the file
        // table — C's PHP_MINIT_FUNCTION(basic) runs the
        // sub-MINITs in order var (:304) then file (:305), and
        // EG(ini_directives) iterates in insertion order, so
        // getINIEntries("standard") lists unserialize_max_depth
        // first. (ext/standard/var.c, zm_startup_var — registers
        // unserialize_max_depth, default 4096; without it the ini
        // is unregistered and depth-limited unserialize never
        // warns. The fn only registers ini entries, so Once is
        // safe.)
        let result = ev::zm_startup_var(
            crate::zend::MODULE_PERSISTENT,
            STANDARD_MODULE_NUMBER,
        );
        assert_eq!(result, ev::SUCCESS);
        // File table: ext_standard_file.rs's `ini_entries` (made
        // pub by fixup-ext_standard_file.py, round 12).
        let file = &raw const ef::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            file,
            STANDARD_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 517: the opcache ini table is NOT registered here
        // any more. In C, accel_startup registers it
        // (zend_accel_register_ini_entries) after accel_globals_ctor
        // + zend_jit_init, so the on_modify handlers write into
        // freshly-constructed globals and read php.ini/-d values
        // from (*configuration_hash.as_ptr()). Registering it here (round 15)
        // left accel_globals.get() zeroed-but-written and, worse, the
        // accelerator itself never started: opcache.enable_cli=1
        // still reported "has not been properly started" (ecosystem
        // sweep H1, Twig). The OPCACHE_STARTUP Once below runs the
        // real sequence; nothing between here and there reads an
        // opcache.* entry.
        // Round 16: date table (ext/date/php_date.c, 5 entries +
        // terminator: date.timezone/date.default_latitude/
        // date.default_longitude/date.sunset_zenith/
        // date.sunrise_zenith).
        // The full MINIT (zm_startup_date) is NOT called — it would
        // also re-run date_register_classes + register_php_date_symbols,
        // which the harness already runs per request below. Without
        // this table `-d date.timezone=...` fails ("cannot set ini")
        // and .phpt --INI-- date.timezone lines are dropped.
        let dt_ini = &raw const dt::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            dt_ini,
            DATE_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 20: mysqli/mysqlnd/pdo_mysql ini tables — the
        // MINITs are NOT called for their ini registration (same
        // opcache/date pattern: the fixups strip the
        // REGISTER_INI_ENTRIES call from each MINIT). mysqli.* (12
        // entries), mysqlnd.* (11), pdo_mysql.* (2). PDO itself
        // has no ini entries.
        let mi_ini = &raw const mi::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            mi_ini,
            MYSQLI_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        let mn_ini = &raw const mn::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            mn_ini,
            MYSQLND_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        let pm_ini = &raw const pm::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            pm_ini,
            PDO_MYSQL_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 36: sqlite3 table (2 entries:
        // sqlite3.extension_dir, sqlite3.defensive) + mbstring
        // table (11 entries: language, detect_order, http_input,
        // http_output, internal_encoding, substitute_character,
        // encoding_translation, http_output_conv_mimetypes,
        // strict_detection, regex_stack_limit, regex_retry_limit).
        // The MINITs do NOT register them (stripped by the round-36
        // fixups, round-20 pattern); the tables register here, Once.
        let sq_ini = &raw const sq::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            sq_ini,
            SQLITE3_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 488: zlib table (3 entries: output_compression,
        // output_compression_level, output_handler), Once.
        let zl_ini = &raw const zb::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            zl_ini,
            ZLIB_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 489: session table (31 entries), Once.
        let sess_ini = &raw const sess::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            sess_ini,
            SESSION_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        let mb_ini = &raw const mb::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            mb_ini,
            MBSTRING_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 496: openssl table (3 entries: cafile, capath,
        // libctx), Once; stripped from the per-request MINIT.
        let ossl_ini = &raw const ossl::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            ossl_ini,
            OPENSSL_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 497: curl table (1 entry: curl.cainfo), Once;
        // stripped from the per-request MINIT.
        let cu_ini = &raw const cu::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            cu_ini,
            CURL_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 504: gd table (1 entry: gd.jpeg_ignore_warning),
        // Once; stripped from the per-request MINIT.
        let gd_ini = &raw const gd::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            gd_ini,
            GD_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 508: filter table (2 entries: filter.default,
        // filter.default_flags), Once; stripped from the
        // per-request MINIT.
        let filt_ini = &raw const filt::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            filt_ini,
            FILTER_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 511: iconv table (3 entries:
        // iconv.input_encoding, iconv.output_encoding,
        // iconv.internal_encoding), Once; stripped from the
        // per-request MINIT.
        let ic_ini = &raw const icv::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            ic_ini,
            ICONV_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 518: intl table (3 entries: intl.default_locale,
        // intl.error_level, intl.use_exceptions), Once; stripped
        // from the per-request MINIT.
        let intl_ini = &raw const intl::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            intl_ini,
            INTL_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 534: dba table (1 entry: dba.default_handler),
        // Once; stripped from the per-request MINIT.
        let dba_ini = &raw const dba::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            dba_ini,
            DBA_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 535: ffi table (2 entries: ffi.enable,
        // ffi.preload), Once; stripped from the per-request
        // MINIT.
        let ffi_ini = &raw const ffi::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            ffi_ini,
            FFI_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 536: odbc table (7 entries: odbc.allow_persistent,
        // max_persistent, max_links, defaultlrl, defaultbinmode,
        // check_persistent, default_cursortype), Once; stripped
        // from the per-request MINIT.
        let odbc_ini = &raw const odbc::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            odbc_ini,
            ODBC_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 537: tidy table (2 entries: tidy.default_config,
        // tidy.clean_output), Once; stripped from the
        // per-request MINIT. No GINIT in C (globals zero-init:
        // default_config NULL, clean_output false).
        let tidy_ini = &raw const tidy::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            tidy_ini,
            TIDY_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 525: redis table (36 entries: redis.arrays.*,
        // redis.clusters.*, redis.pconnect.*, redis.session.*),
        // Once; stripped from the per-request MINIT. No GINIT in
        // the C module entry (globals are the salt buffer only,
        // filled by MINIT) and no on_modify handlers.
        // Round 527: exif table (6 entries: exif.encode_unicode,
        // decode_unicode_motorola/intel, encode_jis,
        // decode_jis_motorola/intel), Once; stripped from the
        // per-request MINIT.
        let exif_ini = &raw const exif::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            exif_ini,
            EXIF_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 528: ldap table (1 entry: ldap.max_links) +
        // pgsql table (6 entries: pgsql.allow_persistent,
        // max_persistent, max_links, auto_reset_persistent,
        // ignore_notice, log_notice), Once; stripped from the
        // per-request MINITs.
        let ldap_ini = &raw const ldap::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            ldap_ini,
            LDAP_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        let pgsql_ini = &raw const pgsql::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            pgsql_ini,
            PGSQL_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 529: bcmath table (1 entry: bcmath.scale), Once;
        // stripped from the per-request MINIT.
        let bcmath_ini = &raw const bcmath::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            bcmath_ini,
            BCMATH_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 531: soap table (5 entries: soap.wsdl_cache_*),
        // Once; stripped from the per-request MINIT.
        let soap_ini = &raw const soap::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            soap_ini,
            SOAP_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        let redis_ini = &raw const redis::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            redis_ini,
            redis_module_number(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 553: apcu table (14 entries: apc.enabled,
        // shm_size, entries_hint, gc_ttl, ttl,
        // expunge_threshold, mmap_file_mask,
        // mmap_hugepage_size, enable_cli, slam_defense,
        // preload_path, coredump_unmap, use_request_time,
        // serializer), Once; stripped from the per-request
        // MINIT. php_apc_init_globals runs first (C's
        // ZEND_INIT_MODULE_GLOBALS in the MINIT) so the
        // OnUpdate* handlers write into initialised globals
        // and -d apc.* values survive into the first MINIT's
        // shm setup.
        apcu::php_apc_init_globals(apcu::apcu_globals.as_ptr());
        let apcu_ini = &raw const apcu::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            apcu_ini,
            apcu_module_number(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 554: imagick table (6 entries: imagick.locale_fix,
        // skip_version_check, progress_monitor, set_single_thread,
        // shutdown_sleep_count, allow_zero_dimension_images),
        // Once; stripped from the per-request MINIT.
        // php_imagick_init_globals runs first (C's
        // ZEND_INIT_MODULE_GLOBALS in the MINIT) so the
        // OnUpdateBool/OnUpdateLong handlers write into
        // initialised globals and -d imagick.* values survive
        // into the first MINIT's version check.
        imagick::php_imagick_init_globals(&mut imagick::imagick_globals.get());
        let imagick_ini =
            &raw const imagick::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            imagick_ini,
            imagick_module_number(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 622: igbinary table (2 entries:
        // compact_strings, unserialize_max_depth) + msgpack
        // table (6 entries: error_display, php_only, assoc,
        // illegal_key_insert, use_str8_serialization,
        // force_f32), Once; stripped from the per-request
        // MINITs. init_globals first (apcu pattern) so -d
        // values survive; msgpack_init_globals reads
        // PG(display_errors) like C's MINIT.
        igbinary::php_igbinary_init_globals(&mut igbinary::igbinary_globals.get());
        let igbinary_ini =
            &raw const igbinary::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            igbinary_ini,
            igbinary_module_number(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        msgpack::msgpack_init_globals(msgpack::msgpack_globals.as_ptr());
        let msgpack_ini =
            &raw const msgpack::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            msgpack_ini,
            msgpack_module_number(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 542: readline table (2 entries: cli.pager,
        // cli.prompt), Once; stripped from the per-request
        // MINIT. cli_readline_init_globals runs first (C's
        // ZEND_INIT_MODULE_GLOBALS in the cli_readline MINIT)
        // so the OnUpdateString handlers write into
        // initialised globals.
        readline_cli::cli_readline_init_globals(
            readline_cli::cli_readline_globals.as_ptr(),
        );
        let readline_ini =
            &raw const readline_cli::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            readline_ini,
            READLINE_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 509: the phar ini table is NOT registered here:
        // phar.cache_list's on_modify (phar_split_cache_list)
        // loads cached archives at STARTUP stage, which needs
        // the module registry and stream wrappers — both set up
        // after INI_INIT in the harness, while in C they precede
        // the phar MINIT. Registering here segfaulted on
        // -d phar.cache_list=... (zend_hash_str_exists on the
        // zeroed module_registry.get()). The table registers Once at
        // the phar MINIT position in phase 2 instead, exactly
        // where C's REGISTER_INI_ENTRIES runs.
        // Round 35: cli_server table (sapi/cli/php_cli_server.c:469-471) —
        // one boolean entry, cli_server.color, default "0" (Off).
        // C registers it in PHP_MINIT_FUNCTION(cli_server), which
        // runs at SAPI startup for the server SAPI only; the plain
        // CLI never has the entry (its phpinfo has no cli_server
        // section and ini_get('cli_server.color') fails there).
        // SERVER_MODE is set before the first served request, so
        // the gate is exact; the Once runs once per process, and a
        // process never serves after running a CLI mode.
        if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            let result = zi::zend_register_ini_entries_ex(
                &raw const CLI_SERVER_INI_ENTRIES as *const zi::zend_ini_entry_def,
                CLI_SERVER_MODULE_NUMBER,
                crate::zend::MODULE_PERSISTENT,
            );
            assert_eq!(result, zi::SUCCESS);
        }
        // Round 547: cgi-fcgi table (cgi_main.c:1569-1583, 8
        // entries: cgi.rfc2616_headers/nph/check_shebang_line/
        // force_redirect/redirect_status_env/fix_pathinfo/
        // discard_path + fastcgi.logging), CGI mode only — the
        // plain CLI never has them. The globals ctor runs first
        // (C's ZEND_INIT_MODULE_GLOBALS in the cgi MINIT) so the
        // OnUpdate handlers write into initialised globals.
        if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            crate::cgi::cgi_globals_ctor();
            let result = zi::zend_register_ini_entries_ex(
                &raw const crate::cgi::CGI_INI_ENTRIES
                    as *const zi::zend_ini_entry_def,
                CGI_MODULE_NUMBER,
                crate::zend::MODULE_PERSISTENT,
            );
            assert_eq!(result, zi::SUCCESS);
        }
        // Round 22: url_scanner_ex moved out of this block —
        // C runs it at basic_functions.c:336, after assert (:335),
        // so its ini entries register after the assert table;
        // the call now sits right after the ASSERT_INIT block
        // below.
    });
    // Round 17: the CLI's HARDCODED_INI (sapi/cli/php_cli.c:116,
    // applied at :1346): html_errors=0, implicit_flush=1,
    // output_buffering=0, max_execution_time=0, max_input_time=-1.
    // The core defaults differ only for html_errors (1),
    // implicit_flush (0) and max_execution_time (30); the other
    // two are no-ops but applied for fidelity. html_errors=0 is
    // the visible one: with the core default 1, php_verror
    // HTML-escapes error text (the .phpt baseline's
    // `&quot;file&quot;` wrappers), while the oracle CLI prints
    // it raw.
    // Round 34: the list belongs to the plain CLI SAPI only
    // (sapi/cli/php_cli.c:116-121); the cli-server SAPI has no
    // hardcoded ini list, so under -S the core defaults stand:
    // html_errors=1 (the oracle server HTML-formats errors),
    // implicit_flush=0 and max_execution_time=30. Probed oracle
    // -S ini_get: html_errors=1, implicit_flush=0,
    // max_execution_time=30 (vs the CLI's 0/1/0). The bin bakes
    // the five into the startup buffer only for the plain CLI
    // (src/bin/php.rs, round 34), and the server's buffer omits
    // them — that is where the -S difference comes from, not
    // from this function.
    // Round 41: re-establish the CLI's HARDCODED_INI base values
    // per request — but WITHOUT marking the entries modified (see
    // set_ini_base_value above). The plain loop used to call
    // apply_ini_entry (zend_alter_ini_entry), which marks
    // modified=1 and left five spurious `Default = ...` lines in
    // `--re Core`; deleting it outright broke 8 lib tests (they
    // run with an empty configuration_hash.get(), so registration
    // leaves the compiled-in defaults and error output came out
    // HTML-formatted). The CLI path is a no-op here: the startup
    // buffer already installed the values at registration. Gated
    // to the plain CLI only (round 34): under -S the core
    // defaults stand, as on the oracle.
    if !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        for (name, value) in [
            ("html_errors", "0"),
            ("implicit_flush", "1"),
            ("output_buffering", "0"),
            ("max_execution_time", "0"),
            ("max_input_time", "-1"),
        ] {
            set_ini_base_value(name, value);
        }
    }
    // Round 17: reset EG(error_reporting) per request from the ini
    // entry — mirror OnUpdateErrorReporting (Zend/zend.c:111): NULL
    // value -> E_ALL, else atoi(value). C restores it via the ini
    // activate/deactivate cycle; the harness never runs that, so a
    // runtime error_reporting() call in one request leaked into the
    // next (it masked E_DEPRECATED and killed the d_startup_origin
    // test after the assert_options test, which calls
    // error_reporting(E_ALL & ~E_DEPRECATED)). The -d loop in
    // run_script_inner re-applies -d values afterwards, so a -d
    // error_reporting still wins for its request. -d values from a
    // previous request persist in the entry (like C, where -d is
    // process-wide), so EG follows them too. Note the harness
    // stores the entry's NULL default as an empty string (the
    // oracle's ini_get("error_reporting") is "" too, with
    // error_reporting() = E_ALL), so "" counts as "no value" here.
    let er = zi::zend_ini_string(
        b"error_reporting\0".as_ptr() as *const c_char,
        15,
        0,
    );
    (*ea::executor_globals.as_ptr()).error_reporting =
        if crate::zend_type_core::ptr_is_absent(er.is_null()) || *er == 0 { z::E_ALL } else { libc::atoi(er) };
    // Round 18: url_rewriter RINIT (basic_functions.c:501,
    // zm_activate_basic calls zm_activate_url_scanner_ex, which
    // calls php_url_scanner_early_rinit) — zeroes both adapt
    // contexts per request. The tags must then be re-applied: the
    // ini on_modify (php_ini_on_update_tags) is what parses the
    // tag strings into ctx->tags, and the memset above wipes them
    // (without the re-apply the first output_add_rewrite_var
    // flush segfaults on NULL tags, bug44394/bug76643). The -d
    // loop in run_script_inner re-applies -d tag values the same
    // way afterwards, so a -d url_rewriter.tags still wins.
    us::php_url_scanner_early_rinit();
    for name in ["url_rewriter.tags", "session.trans_sid_tags"] {
        let v = zi::zend_ini_string(name.as_ptr() as *const c_char, name.len(), 0);
        if crate::zend_type_core::ptr_is_present(v.is_null()) {
            let s = { php_zend_helpers::c_cstr_from_ptr(v) }.to_str().unwrap_or("");
            apply_ini_entry(name, s);
        }
    }
    // Round 18: zend_call_stack_init() lives in run_script_inner,
    // after the -d loop (see there) — C applies -d at module startup,
    // before zend_activate computes the limit, and the harness
    // applies -d after request_startup.
    // Round 17: php_startup_sapi_content_types (main/main.c:2368,
    // php_module_startup) — registers the SAPI content types and
    // installs php_default_treat_data / php_default_input_filter /
    // the default post reader via the (now hand-written)
    // sapi_register_* shims. Once: re-running would re-register
    // the post entries. Without it the first $_GET access panics:
    // php_auto_globals_create_get calls (*sapi_module.as_ptr()).treat_data,
    // which is None in the zeroed (*sapi_module.as_ptr()).
    static SAPI_CONTENT_TYPES_INIT: Once = Once::new();
    SAPI_CONTENT_TYPES_INIT.call_once(|| {
        mct::php_startup_sapi_content_types();
        // Round 19: register the post entries (urlencoded +
        // multipart) via php_setup_sapi_content_types. Without it
        // sapi_read_post_data finds no handler and POST bodies are
        // never parsed (gh11274). Once: re-registering would fail
        // on duplicates. (Round 36: the SG(known_post_content_types)
        // hash init itself moved before INI_INIT above — C's
        // sapi_startup inits it before php_init_config, and mbstring's
        // ini on_modify handler deletes from it during registration.)
        mct::php_setup_sapi_content_types();
    });
    // Round 17: php_startup_auto_globals (main/main.c:2366) —
    // registers the $_GET/$_POST/$_COOKIE/$_SERVER/$_ENV/$_REQUEST/
    // $_FILES auto-global handlers. Per request, not Once:
    // request_startup mallocs a fresh CG(auto_globals) table at the
    // top (like C's zend_activate, which copies the global table
    // into a fresh one), so a Once registration would be lost on
    // the next request.
    if !fast_request {
    mv::php_startup_auto_globals();
    }
    // Round 505: zend_startup also registers $GLOBALS as an
    // auto-global (Zend/zend.c:1068, jit=1, callback above). The
    // harness's fresh per-request CG(auto_globals) table lost it,
    // so zend_is_auto_global("GLOBALS") was false and
    // `function () use ($GLOBALS)` compiled instead of the
    // "Cannot use auto-global as lexical variable" compile error
    // (Zend/tests/closures/closure_use_auto_global.phpt).
    if !fast_request {
    c::zend_register_auto_global(
            std::mem::transmute::<
                *mut crate::zend_string::zend_string,
                *mut c::zend_string,
            >(crate::zend_string::zend_string_init_interned_request(
                b"GLOBALS\0".as_ptr() as *const c_char,
                7,
                false,
            )),
            true,
            Some(php_auto_globals_create_globals),
        );
    }
    // Round 12: the 19 math constants (M_E/M_PI/.../INF/NAN) are
    // now registered by `bf::register_basic_functions_symbols(STANDARD_MODULE_NUMBER)` (round 22: was 0, which is Core's)
    // below (the standard extension's generated constants
    // registration); the hand-registered loop that used to live
    // here was removed — it duplicated exactly those 19 names and
    // each request printed 19 "Constant already defined" warnings
    // once the full registration landed.
    // Mirror main/main.c:893: the `precision` ini defaults to "14"
    // (OnSetPrecision). Echo of a double goes through
    // `zend_gcvt(num, EG(precision) ? EG(precision) : 1, ...)`
    // (Zend/zend_operators.c); with the ini system never started the
    // field stays 0, so every double printed with 1 significant
    // digit (log(100) -> "5", round(2.567, 2) -> "3").
    // Round 12: REMOVED — the real ini system (INI_INIT above)
    // now sets EG(precision)=14 via OnSetPrecision at registration.
    // Proven by end_to_end_ini_defaults (log(100) line) +
    // end_to_end_math_trig_log, which still pass without it.
    // Mirror main/main.c:847: the `serialize_precision` ini defaults
    // to "-1". var_dump formats doubles with "%.*H" and
    // PG(serialize_precision); zend_gcvt treats ndigit < 0 as
    // shortest-round-trip (mode 0, 17 digits) and ndigit == 0 as 0
    // significant digits — with the field at its zero value, 1.5
    // printed as "float(2)". (The `core_globals` static is the real
    // one from main/main.c since round 8, not the gen-shim zeroed
    // static it used to be.)
    // Round 12: REMOVED — the real ini system (INI_INIT above)
    // now sets PG(serialize_precision)=-1 via OnSetSerializePrecision.
    // Proven by end_to_end_ini_defaults (var_dump(1.5) line) +
    // end_to_end_var_dump_scalars, which still pass without it.
    // Round 11: mirror main/main.c:901/905 — the `allow_url_fopen`
    // / `allow_url_include` ini defaults are "1", but with the ini
    // system never started the fields stay false and
    // `_php_stream_open_wrapper_ex` refuses every http/ftp URL
    // ("wrapper is disabled in the server configuration by
    // allow_url_fopen=0"). Same hand-set mirror as precision above,
    // until zend_ini_startup is wired in (round 11, step 3).
    // Round 12: REMOVED — the real ini system (INI_INIT above)
    // now sets them via OnUpdateBool. NOTE the round-11 comment
    // above was wrong about allow_url_include: its C default is
    // "0", not "1" (main/main.c:902), so the harness had been
    // hand-setting it to true. After removal it is false, the C
    // default. Proven by end_to_end_http_fopen_wrapper +
    // end_to_end_ftp_fopen_wrapper, which still pass without it
    // (they need allow_url_fopen only), and end_to_end_ini_defaults
    // (ini_get shows 1|0).
    // Round 11: mirror file.c:154 — the `default_socket_timeout`
    // ini default is "60", but with the ini system never started
    // the field stays 0, and `php_sockop_read` (xp_socket.c:172)
    // treats a {0,0} timeout as "don't wait": it does a single
    // MSG_DONTWAIT recv instead of polling. The ftp wrapper's first
    // GET_FTP_RESULT (the 220 greeting) then races the server
    // thread and usually loses — the ftp e2e test failed 5/5
    // alone with "Failed to open stream" (it passed once only
    // because the server thread won the race that time). Setting
    // 60 makes socket reads poll for data like real PHP. Same
    // hand-set mirror as above, until zend_ini_startup is wired.
    // Round 12: REMOVED — the real ini system (INI_INIT above)
    // now sets FG(default_socket_timeout)=60 via OnUpdateLong at
    // registration of the file table. Proven by
    // end_to_end_ftp_fopen_wrapper (the race that caught this in
    // round 11) + end_to_end_ini_defaults, which still pass
    // without it — run 3x to be sure the race is really gone.
    // Mirror zend_startup (Zend/zend.c:1025) + php_module_startup
    // (main/main.c:2360): init the resource-destructor table and
    // register the stream resource types ("stream", "persistent
    // stream", "stream filter") + the wrapper/filter/xport hashes.
    // Without this, the first `fopen` segfaults: `is_resource($h)`
    // compiles to ZEND_TYPE_CHECK, which calls
    // `zend_rsrc_list_get_rsrc_type` -> `zend_hash_index_find_ptr`
    // on the never-initialized `list_destructors` table (NULL arData).
    // `php_init_stream_wrappers` also registers the tcp/udp/unix/udg
    // xport factories (transports.c, round 7) — passing the
    // `php_stream_generic_socket_factory` pointer only; xp_socket.c
    // is still untranslated, so sockets can't actually connect.
    // Both calls run on every request_startup (as do the other
    // once-only inits here): the dtors table is re-init'd and the
    // stream types re-registered with the same ids (1/2/3), so the
    // state stays consistent across tests.
    if !fast_request {
    zl::zend_init_rsrc_list_dtors();
    }
    // Round 19: register the stream-context resource type (the
    // `zend_register_list_destructors_ex` half of zm_startup_file).
    // The dtors table above is re-init'd every request, so this
    // must run per request, after it — a Once registration would be
    // wiped by the next request's re-init. Without it
    // stream_context_create() returns a resource of type "Unknown"
    // (stream_supports_lock). The ini-entries half of
    // zm_startup_file is NOT repeated here: the file ini table is
    // already registered once in the INI_INIT block, and
    // re-registering would fail.
    if !fast_request {
    ef::php_register_stream_context_dtor();
    }
    // Round 18 note: EG(regular_list) is re-init'd per request by
    // init_compiler above (Zend/zend_compile.c:460 calls
    // zend_init_rsrc_list) — that is what makes the tail's
    // close+destroy safe: the next request starts with a fresh
    // table instead of registering resources into the destroyed
    // one (which corrupted the MM heap before this was understood).
    if !fast_request {
    ms::php_init_stream_wrappers(0);
    }
    // Round 13: `zend_init_rsrc_plist()` — inits EG(persistent_list).
    // In C it runs once in zend_startup (Zend/zend.c:1153 area);
    // the harness never called it, so the table stayed zeroed and
    // the first pfsockopen() segfaulted: php_stream_xport_create
    // with a non-NULL hashkey does zend_hash_str_find_ptr on the
    // never-initialized persistent_list (NULL arData). Once-only:
    // the persistent list is process-lifetime by design (that is
    // what makes pfsockopen persistent across requests), unlike
    // the dtors table above which the harness re-inits per request.
    static PLIST_INIT: Once = Once::new();
    PLIST_INIT.call_once(|| {
        zl::zend_init_rsrc_plist();
    });
    // Round 18: image MINIT (ext/standard/image.c,
    // PHP_MINIT_FUNCTION(image)) — inits the php_image_handlers
    // table (persistent, MSHUTDOWN-destroyed in C, so Once here).
    // Without it image_type_to_mime_type/extension segfault on the
    // default branch's zend_hash_index_find_ptr for types with no
    // switch case (11/12/999/0) — the table is empty (no handler
    // is ever registered by the harness) but must be initialized.
    // (Round 76: the old "must run before zend_optimize_script"
    // note is gone with the optimizer call — SCCP no longer
    // evaluates @compile-time-eval calls at compile time here.)
    static IMAGE_INIT: Once = Once::new();
    IMAGE_INIT.call_once(|| {
        let result = ei::zm_startup_image(0, STANDARD_MODULE_NUMBER);
        assert_eq!(result, ei::SUCCESS);
    });
    // Round 18: url_adapt hosts tables (ext/standard/
    // basic_functions.c:228-229, basic_globals_ctor = GINIT) —
    // url_adapt_session_hosts_ht / url_adapt_output_hosts_ht,
    // init once, persistent. check_host_whitelist (url_scanner_ex.c,
    // called for every <form> with an absolute action URL) does
    // zend_hash_num_elements on them; never-initialized tables
    // segfault there (bug76643: <form action="http://...">). The
    // url_rewriter.hosts / session.trans_sid_hosts on_modify
    // handlers (in the table registered above) populate them.
    static URL_HOSTS_INIT: Once = Once::new();
    URL_HOSTS_INIT.call_once(|| {
        _zend_hash_init(
            &raw mut (*bf::basic_globals.as_ptr()).url_adapt_session_hosts_ht,
            0,
            None,
            true,
        );
        _zend_hash_init(
            &raw mut (*bf::basic_globals.as_ptr()).url_adapt_output_hosts_ht,
            0,
            None,
            true,
        );
    });
    // Round 12: proc_open MINIT (ext/standard/proc_open.c) —
    // registers the "process" resource destructor. Per request,
    // not Once: the harness re-inits the destructors table above,
    // so the registration must be redone each request, same as
    // php_init_stream_wrappers re-registering the stream types
    // with stable ids (1/2/3 for streams, then "process").
    if !fast_request {
    po::zm_startup_proc_open(0, STANDARD_MODULE_NUMBER);
    }
    // Round 18: putenv_ht RINIT (ext/standard/basic_functions.c,
    // PHP_RINIT_FUNCTION(basic): zend_hash_init(&BG(putenv_ht), 1,
    // php_putenv_destructor)). The harness never runs
    // zm_startup_basic, so the table stayed zeroed and the first
    // putenv() segfaulted in zend_hash_del on NULL arHash (15
    // tests). Per request, matching C's RINIT/RSHUTDOWN pair — the
    // destroy in request_tail runs the destructors, restoring each
    // var's previous value (so a test's putenv('TZ=...') does not
    // leak into the next test in the same process).
    _zend_hash_init(
        &raw mut (*bf::basic_globals.as_ptr()).putenv_ht,
        1,
        Some(bf::php_putenv_destructor),
        false,
    );
    // Round 496: "https"/"ftps" first. In C the sorted MINIT order
    // runs ext/openssl before ext/zlib/ext/standard, so
    // stream_get_wrappers() lists https,ftps ahead of compress.zlib
    // and php/file/glob/data/http/ftp (oracle-probed). Hand-register
    // here like compress.zlib below; the per-request openssl MINIT's
    // own registration then finds them present and is ignored.
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"https\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const hfw::php_stream_http_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"ftps\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const ffw::php_stream_ftp_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Round 488: "compress.zlib" first. In C the sorted MINIT order
    // runs ext/zlib before ext/standard, so stream_get_wrappers()
    // lists compress.zlib ahead of php/file/glob/data/http/ftp
    // (oracle-probed). The harness registers the standard wrappers
    // by hand here, before the phase-2 zlib MINIT, so register the
    // gzip wrapper here too; the MINIT's own registration then
    // finds it already present and is ignored, like a duplicate
    // zend_hash_add.
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"compress.zlib\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const zw::php_stream_gzip_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Round 543: "compress.bzip2" right after compress.zlib
    // (probed oracle stream_get_wrappers: https,ftps,
    // compress.zlib,compress.bzip2,php,file,...). Same
    // hand-registration pattern as compress.zlib above; the
    // per-request bz2 MINIT's own registration then finds it
    // already present and is ignored.
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"compress.bzip2\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const bz2::php_stream_bzip2_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Mirror `zm_startup_basic` (ext/standard/basic_functions.c:344):
    // register the "php" URL wrapper. The full MINIT is not called,
    // so the harness registers it directly — same pattern as the
    // `ext_functions` table below. Without this `fopen('php://memory')`
    // fails: `php_stream_locate_url_wrapper` finds no "php" scheme.
    // The wrapper struct type is layout-identical but distinct per
    // module, so the pointer is transmuted.
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"php\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const fw::php_stream_php_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Round 17: same for "file" (ext/standard/
    // basic_functions.c `zm_startup_basic` :345). The "file"
    // (plain) wrapper is what plain-path fopen() falls back on —
    // and, once ANY userspace wrapper is registered
    // (FG(stream_wrappers) set), php_stream_locate_url_wrapper
    // looks it up in the hash and warns "file:// wrapper is
    // disabled in the server configuration" when it is missing
    // (that is what broke every userspace-wrapper test in the
    // .phpt baseline, e.g. bug27508, and stream_wrapper_unregister
    // ("file")). Per request like php/http/ftp above.
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"file\0".as_ptr() as *const c_char,
        std::mem::transmute((mpw::php_plain_files_wrapper.as_ptr() as *const _)),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Round 18: same for "glob" (ext/standard/basic_functions.c
    // `zm_startup_basic` :346 — the harness registers the wrappers
    // by hand and glob was the one left out). The implementation TU
    // (main/streams/glob_wrapper.c) landed this round; the wrapper
    // struct is transmuted like the others. Without it every
    // glob:// use warns "Unable to find the wrapper".
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"glob\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const mgw::php_glob_stream_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Round 17: same for "data" (ext/standard/
    // basic_functions.c `zm_startup_basic` :347) — the "data"
    // wrapper is php_stream_rfc2397_wrapper (main/streams/memory.c).
    // Registered here, after "glob", for C's order (see above).
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"data\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const msm::php_stream_rfc2397_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Round 19: "http" and "ftp" last (ext/standard/
    // http_fopen_wrapper.c + ftp_fopen_wrapper.c) — C registers the
    // six wrappers in `zm_startup_basic` (basic_functions.c:344-349)
    // order php, file, glob, data, http, ftp, and phpinfo() /
    // stream_get_wrappers() list them in registration order, so the
    // harness must register in the same order (they were registered
    // second here until round 19, giving php, http, ftp, file,
    // data, glob). Same transmute as "php" above.
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"http\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const hfw::php_stream_http_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    let result = if fast_request { ms::SUCCESS } else { ms::php_register_url_stream_wrapper(
        b"ftp\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const ffw::php_stream_ftp_wrapper),
    ) };
    assert_eq!(result, ms::SUCCESS);
    // Mirror `file_globals_ctor` (ext/standard/file.c): the file
    // module's globals ctor sets `def_chunk_size =
    // PHP_SOCK_CHUNK_SIZE` (8192). `_php_stream_alloc` copies it
    // into every stream's `chunk_size`, and the buffered read path
    // (`_php_stream_fill_read_buffer`) reads at most `chunk_size`
    // bytes per fill. With the ctor never run the field stays 0, so
    // `fread`/`fgets` read 0 bytes and report EOF, while
    // `file_get_contents` still works — it sets NO_BUFFER and reads
    // directly. (The ctor also memsets the struct, which is a no-op
    // here: the Rust static is already zero-initialized.)
    (*ef::file_globals.as_ptr()).def_chunk_size = 8192;
    // Round 18: RINIT reset (ext/standard/basic_functions.c:421,
    // zm_activate_basic: FG(default_context) = NULL). The default
    // context is allocated lazily by php_stream_context_alloc —
    // which REGISTERS it as a resource — so the tail's rsrc destroy
    // frees it at request end. Without this reset FG keeps
    // dangling at the freed context and the next request's
    // stream_socket_server segfaults in php_stream_context_get_option
    // (the tcp_loopback_socket scanner test). C resets it every
    // RINIT for exactly this reason.
    (*ef::file_globals.as_ptr()).default_context = ::core::ptr::null_mut();
    // Round 25: browscap MINIT (ext/standard/basic_functions.c:306,
    // BASIC_MINIT_SUBMODULE(browscap) in zm_startup_basic — C order
    // is var, file, browscap; the harness mirrors basic's MINIT
    // piecemeal and never called this one, so a `--INI--
    // browscap=...` path was never opened at startup: the oracle
    // warns `Cannot open "..." for reading` and fatals `Unable to
    // start standard module` (7 get_browser tests), while Rust
    // started fine and get_browser() only warned `browscap ini
    // directive not set`. The entry itself IS registered (core
    // table, main/main.c:887), so zend_ini_string_ex reads the
    // -d/php.ini value; browscap_read_file warns on open failure
    // and the MINIT returns FAILURE. Placed here (after the
    // putenv_ht init and the wrapper registrations) rather than in
    // C order so the fatal catch-branch's request_tail runs on
    // initialized state. On failure, mirror
    // zend_startup_module_ex (Zend/zend_API.c:2490): E_CORE_ERROR
    // "Unable to start standard module" — the cli_error_cb bailout
    // turns it into exit 255, as in C.
    if !fast_request && bc::zm_startup_browscap(0, STANDARD_MODULE_NUMBER) as ::core::ffi::c_int
        != bc::SUCCESS as ::core::ffi::c_int
    {
        z::zend_error(
            z::E_CORE_ERROR,
            b"Unable to start %s module\0".as_ptr() as *const c_char,
            b"standard\0".as_ptr() as *const c_char,
        );
    }
    // Mirror ZEND_MINIT_FUNCTION(core) (main/main.c:2402): class
    // registration runs with EG(current_module) = the core module
    // entry. do_register_internal_class derefs it (->type, to decide
    // whether the lowercase name is persistent); with it NULL the
    // registrars segfault on NULL+0x8c. Round 16: the entry is the
    // hand-built standard entry (see standard_module_entry above),
    // and the module registry is init'd + filled here, once —
    // without it `new ReflectionExtension(..)` segfaults in
    // zend_hash_str_find on the zero-initialised table.
    MODULE_REGISTRY_INIT.call_once(|| {
        h::_zend_hash_init(
            std::mem::transmute::<*mut api::HashTable, *mut h::HashTable>(
                api::module_registry.as_ptr(),
            ),
            32,
            None,
            true,
        );
        // Round 19: the translated entries carry the static
        // `type = 0, module_number = 0` from their C initializers
        // (zend_register_module_ex, which assigns both, never runs
        // in the harness). Without this, isPersistent() is false
        // for every translated module, and every un-stamped entry
        // (module_number 0) would match Core's constants/ini in
        // getConstants/getINIEntries/reflection_constant_find_ext.
        // Stamp each entry once, before registering it: persistent
        // + its round-19 number from the constants above.
        (*rf::reflection_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*rf::reflection_module_entry.as_ptr()).module_number = REFLECTION_MODULE_NUMBER;
        (*spl::spl_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*spl::spl_module_entry.as_ptr()).module_number = SPL_MODULE_NUMBER;
        (*dt::date_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*dt::date_module_entry.as_ptr()).module_number = DATE_MODULE_NUMBER;
        (*js::json_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*js::json_module_entry.as_ptr()).module_number = JSON_MODULE_NUMBER;
        (*hh::hash_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*hh::hash_module_entry.as_ptr()).module_number = HASH_MODULE_NUMBER;
        (*pc::pcre_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pc::pcre_module_entry.as_ptr()).module_number = PCRE_MODULE_NUMBER;
        (*rr::random_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*rr::random_module_entry.as_ptr()).module_number = RANDOM_MODULE_NUMBER;
        // Round 542: readline entry (#45), stamped like the others.
        (*readline::readline_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*readline::readline_module_entry.as_ptr()).module_number = READLINE_MODULE_NUMBER;
        (*ct::ctype_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*ct::ctype_module_entry.as_ptr()).module_number = CTYPE_MODULE_NUMBER;
        // Round 497: curl entry (#8), stamped like the others.
        (*cu::curl_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*cu::curl_module_entry.as_ptr()).module_number = CURL_MODULE_NUMBER;
        // Round 534: dba entry (#11), stamped like the others.
        (*dba::dba_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*dba::dba_module_entry.as_ptr()).module_number = DBA_MODULE_NUMBER;
        (*oc::opcache_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*oc::opcache_module_entry.as_ptr()).module_number = OPCACHE_MODULE_NUMBER;
        (*uri::uri_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*uri::uri_module_entry.as_ptr()).module_number = URI_MODULE_NUMBER;
        (*mn::mysqlnd_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*mn::mysqlnd_module_entry.as_ptr()).module_number = MYSQLND_MODULE_NUMBER;
        (*mi::mysqli_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*mi::mysqli_module_entry.as_ptr()).module_number = MYSQLI_MODULE_NUMBER;
        (*pd::pdo_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pd::pdo_module_entry.as_ptr()).module_number = PDO_MODULE_NUMBER;
        (*pm::pdo_mysql_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pm::pdo_mysql_module_entry.as_ptr()).module_number = PDO_MYSQL_MODULE_NUMBER;
        // Round 541: pdo_dblib entry (#36), stamped like the others.
        (*pdodblib::pdo_dblib_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pdodblib::pdo_dblib_module_entry.as_ptr()).module_number = PDO_DBLIB_MODULE_NUMBER;
        // Round 538: PDO_Firebird entry (#35), stamped like the others.
        (*pdofb::pdo_firebird_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pdofb::pdo_firebird_module_entry.as_ptr()).module_number = PDO_FIREBIRD_MODULE_NUMBER;
        // Round 544: PDO_ODBC entry (#40), stamped like the others.
        (*pdoodbc::pdo_odbc_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pdoodbc::pdo_odbc_module_entry.as_ptr()).module_number = PDO_ODBC_MODULE_NUMBER;
        (*ps::pdo_sqlite_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*ps::pdo_sqlite_module_entry.as_ptr()).module_number = PDO_SQLITE_MODULE_NUMBER;
        // Round 36: sqlite3 (#3) + mbstring (#8) entries, stamped
        // like the others above (see the round-19 note).
        (*sq::sqlite3_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sq::sqlite3_module_entry.as_ptr()).module_number = SQLITE3_MODULE_NUMBER;
        (*zb::php_zlib_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*zb::php_zlib_module_entry.as_ptr()).module_number = ZLIB_MODULE_NUMBER;
        (*mb::mbstring_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*mb::mbstring_module_entry.as_ptr()).module_number = MBSTRING_MODULE_NUMBER;
        // Round 489: session entry (#20), stamped like the others.
        (*sess::session_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sess::session_module_entry.as_ptr()).module_number = SESSION_MODULE_NUMBER;
        // Round 490: sockets entry (#21), stamped like the others.
        (*sock::sockets_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sock::sockets_module_entry.as_ptr()).module_number = SOCKETS_MODULE_NUMBER;
        // Round 491: libxml entry (#2), stamped like the others.
        (*lx::libxml_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*lx::libxml_module_entry.as_ptr()).module_number = LIBXML_MODULE_NUMBER;
        // Round 492: xml entry (#24), stamped like the others.
        (*xm::xml_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*xm::xml_module_entry.as_ptr()).module_number = XML_MODULE_NUMBER;
        // Round 493: SimpleXML entry (#22), stamped like the others.
        (*sx::simplexml_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sx::simplexml_module_entry.as_ptr()).module_number = SIMPLEXML_MODULE_NUMBER;
        // Round 531: soap entry (#41), stamped like the others.
        (*soap::soap_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*soap::soap_module_entry.as_ptr()).module_number = SOAP_MODULE_NUMBER;
        // Round 539: snmp entry (#46), stamped like the others.
        (*snmp::snmp_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*snmp::snmp_module_entry.as_ptr()).module_number = SNMP_MODULE_NUMBER;
        // Round 540: enchant entry (#14), stamped like the others.
        (*enchant::enchant_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*enchant::enchant_module_entry.as_ptr()).module_number = ENCHANT_MODULE_NUMBER;
        // Round 494: xmlreader entry (#26), stamped like the others.
        (*xr::xmlreader_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*xr::xmlreader_module_entry.as_ptr()).module_number = XMLREADER_MODULE_NUMBER;
        // Round 495: xmlwriter entry (#27), stamped like the others.
        (*xw::xmlwriter_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*xw::xmlwriter_module_entry.as_ptr()).module_number = XMLWRITER_MODULE_NUMBER;
        // Round 532: xsl entry (#49), stamped like the others.
        (*xsl::xsl_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*xsl::xsl_module_entry.as_ptr()).module_number = XSL_MODULE_NUMBER;
        // Round 498: zip entry (#30), stamped like the others.
        (*zp::zip_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*zp::zip_module_entry.as_ptr()).module_number = ZIP_MODULE_NUMBER;
        // Round 525: redis entry (#42 since round 526), stamped
        // like the others.
        (*redis::redis_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*redis::redis_module_entry.as_ptr()).module_number = redis_module_number();
        // Round 553: apcu entry (#69, #70 in CGI), stamped like
        // the others.
        (*apcu::apcu_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*apcu::apcu_module_entry.as_ptr()).module_number = apcu_module_number();
        // Round 554: imagick entry (#70, #71 in CGI), stamped
        // like the others.
        (*imagick::imagick_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*imagick::imagick_module_entry.as_ptr()).module_number = imagick_module_number();
        // Round 610: xdebug entry (#71, #72 in CGI), stamped
        // like the others.
        (*xdebug::xdebug_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*xdebug::xdebug_module_entry.as_ptr()).module_number = xdebug_module_number();
        // Round 618: event entry (#72, #73 in CGI), stamped
        // like the others.
        (*event::event_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*event::event_module_entry.as_ptr()).module_number = event_module_number();
        // Round 622: igbinary (#73) + msgpack (#74) entries,
        // stamped like the others.
        (*igbinary::igbinary_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*igbinary::igbinary_module_entry.as_ptr()).module_number = igbinary_module_number();
        (*msgpack::msgpack_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*msgpack::msgpack_module_entry.as_ptr()).module_number = msgpack_module_number();
        // Round 526: pcntl (#25) + posix (#30) entries, stamped
        // like the others.
        #[cfg(unix)]
        {
            (*pcntl::pcntl_module_entry.as_ptr()).type_0 =
                crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
            (*pcntl::pcntl_module_entry.as_ptr()).module_number = PCNTL_MODULE_NUMBER;
            (*posix::posix_module_entry.as_ptr()).type_0 =
                crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
            (*posix::posix_module_entry.as_ptr()).module_number = POSIX_MODULE_NUMBER;
        }
        // Round 527: calendar (#7) + exif (#13) + sodium (#38)
        // entries, stamped like the others.
        (*cal::calendar_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*cal::calendar_module_entry.as_ptr()).module_number = CALENDAR_MODULE_NUMBER;
        (*exif::exif_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*exif::exif_module_entry.as_ptr()).module_number = EXIF_MODULE_NUMBER;
        (*sodium::sodium_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sodium::sodium_module_entry.as_ptr()).module_number = SODIUM_MODULE_NUMBER;
        // Round 528: ldap (#22) + pdo_pgsql (#31) + pgsql (#33)
        // entries, stamped like the others.
        (*ldap::ldap_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*ldap::ldap_module_entry.as_ptr()).module_number = LDAP_MODULE_NUMBER;
        (*pdopg::pdo_pgsql_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pdopg::pdo_pgsql_module_entry.as_ptr()).module_number = PDO_PGSQL_MODULE_NUMBER;
        (*pgsql::pgsql_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*pgsql::pgsql_module_entry.as_ptr()).module_number = PGSQL_MODULE_NUMBER;
        // Round 529: bcmath entry (#7), stamped like the others.
        (*bcmath::bcmath_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*bcmath::bcmath_module_entry.as_ptr()).module_number = BCMATH_MODULE_NUMBER;
        // Round 543: bz2 entry (#8), stamped like the others.
        (*bz2::bz2_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*bz2::bz2_module_entry.as_ptr()).module_number = BZ2_MODULE_NUMBER;
        // Round 499: dom entry (#10), stamped like the others.
        (*dom::dom_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*dom::dom_module_entry.as_ptr()).module_number = DOM_MODULE_NUMBER;
        // Round 500: lexbor entry (#9), stamped like the others.
        (*lexb::lexbor_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*lexb::lexbor_module_entry.as_ptr()).module_number = LEXBOR_MODULE_NUMBER;
        // Round 504: gd entry (#11), stamped like the others.
        (*gd::gd_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*gd::gd_module_entry.as_ptr()).module_number = GD_MODULE_NUMBER;
        // Round 545: gettext entry (#23), stamped like the others.
        (*gettext::php_gettext_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*gettext::php_gettext_module_entry.as_ptr()).module_number = GETTEXT_MODULE_NUMBER;
        // Round 513: gmp entry (#13), stamped like the others.
        (*gmp::gmp_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*gmp::gmp_module_entry.as_ptr()).module_number = GMP_MODULE_NUMBER;
        // Round 508: filter entry (#11), stamped like the others.
        (*filt::filter_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*filt::filter_module_entry.as_ptr()).module_number = FILTER_MODULE_NUMBER;
        // Round 533: ftp entry (#17), stamped like the others.
        (*ftp::php_ftp_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*ftp::php_ftp_module_entry.as_ptr()).module_number = FTP_MODULE_NUMBER;
        // Round 514: fileinfo entry (#11), stamped like the others.
        (*finfo::fileinfo_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*finfo::fileinfo_module_entry.as_ptr()).module_number = FILEINFO_MODULE_NUMBER;
        // Round 535: ffi entry (#16), stamped like the others.
        (*ffi::ffi_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*ffi::ffi_module_entry.as_ptr()).module_number = FFI_MODULE_NUMBER;
        // Round 536: odbc entry (#31), stamped like the others
        // (the MINIT itself writes type = type_0, as ldap's does).
        (*odbc::odbc_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*odbc::odbc_module_entry.as_ptr()).module_number = ODBC_MODULE_NUMBER;
        // Round 546: shmop (#51) + sysvmsg (#57) + sysvsem
        // (#58) + sysvshm (#59) entries, stamped like the
        // others.
        (*shmop::shmop_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*shmop::shmop_module_entry.as_ptr()).module_number = SHMOP_MODULE_NUMBER;
        (*sysvmsg::sysvmsg_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sysvmsg::sysvmsg_module_entry.as_ptr()).module_number = SYSVMSG_MODULE_NUMBER;
        (*sysvsem::sysvsem_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sysvsem::sysvsem_module_entry.as_ptr()).module_number = SYSVSEM_MODULE_NUMBER;
        (*sysvshm::sysvshm_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*sysvshm::sysvshm_module_entry.as_ptr()).module_number = SYSVSHM_MODULE_NUMBER;
        // Round 537: tidy entry (#48), stamped like the others.
        (*tidy::tidy_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*tidy::tidy_module_entry.as_ptr()).module_number = TIDY_MODULE_NUMBER;
        // Round 509: Phar entry (#24), stamped like the others.
        (*phar::phar_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*phar::phar_module_entry.as_ptr()).module_number = PHAR_MODULE_NUMBER;
        // Round 511: iconv entry (#14), stamped like the others.
        (*icv::iconv_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*icv::iconv_module_entry.as_ptr()).module_number = ICONV_MODULE_NUMBER;
        // Round 512: tokenizer entry (#31), stamped like the others.
        (*tok::tokenizer_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*tok::tokenizer_module_entry.as_ptr()).module_number = TOKENIZER_MODULE_NUMBER;
        // Round 518: intl entry (#17), stamped like the others.
        (*intl::intl_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*intl::intl_module_entry.as_ptr()).module_number = INTL_MODULE_NUMBER;
        // Round 496: openssl entry (#3), stamped like the others.
        (*ossl::openssl_module_entry.as_ptr()).type_0 =
            crate::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
        (*ossl::openssl_module_entry.as_ptr()).module_number = OPENSSL_MODULE_NUMBER;
        // Round 491: basic_functions_module.get() (ext/standard) carries
        // module_number 0 statically; ext/standard/image.c registers
        // IMAGETYPE_* handler constants with it, so stamp the real
        // standard number or IMAGETYPE_SVG (registered from the
        // libxml MINIT via the SVG handler) lands in Core.
        (*bf::basic_functions_module.as_ptr()).module_number = STANDARD_MODULE_NUMBER;
        // Round 39: registry insertion order is observable through
        // get_loaded_extensions() (the translated zif iterates
        // EG(module_registry.get()) in hash order). C registers in the
        // php_modules[] order, probed on the rebuilt oracle
        // (2026-12-03): Core, date, pcre, sqlite3, ctype, hash,
        // json, lexbor, mbstring, uri, SPL, standard, mysqlnd,
        // Zend OPcache, PDO, pdo_mysql, pdo_sqlite, random,
        // Reflection, mysqli, cli_server (last, -S only). lexbor
        // has no Rust module (the bundled library is untranslated),
        // so it is the one entry that cannot match; everything
        // else is in this order now. phpinfo is unaffected — it
        // sorts modules by name (probed: identical section order
        // before and after). Module NUMBERS are stamped above and
        // do not come from this order.
        // Round 499: registry follows probed oracle
        // get_loaded_extensions minus lexbor (adding dom re-sorted:
        // uri before json/hash, SPL before mbstring, mysqli before
        // OPcache, SimpleXML before sockets, dom before xml).
        registry_add("core", core_module_entry());
        registry_add(
            "date",
            std::mem::transmute(dt::date_module_entry.as_ptr()),
        );
        // Round 500: lexbor after date (probed oracle
        // get_loaded_extensions: Core,date,lexbor,openssl,...).
        registry_add(
            "lexbor",
            std::mem::transmute(lexb::lexbor_module_entry.as_ptr()),
        );
        registry_add(
            "openssl",
            std::mem::transmute(ossl::openssl_module_entry.as_ptr()),
        );
        registry_add(
            "pcre",
            std::mem::transmute(pc::pcre_module_entry.as_ptr()),
        );
        registry_add(
            "sqlite3",
            std::mem::transmute(sq::sqlite3_module_entry.as_ptr()),
        );
        registry_add(
            "zlib",
            std::mem::transmute(zb::php_zlib_module_entry.as_ptr()),
        );
        // Round 529: bcmath between zlib and calendar (probed
        // oracle get_loaded_extensions: ...,zlib,bcmath,
        // calendar,ctype,...).
        registry_add(
            "bcmath",
            std::mem::transmute(bcmath::bcmath_module_entry.as_ptr()),
        );
        // Round 543: bz2 between bcmath and calendar (probed
        // oracle get_loaded_extensions: ...,zlib,bcmath,bz2,
        // calendar,ctype,...).
        registry_add(
            "bz2",
            std::mem::transmute(bz2::bz2_module_entry.as_ptr()),
        );
        // Round 527: calendar between zlib and ctype (probed
        // oracle get_loaded_extensions).
        registry_add(
            "calendar",
            std::mem::transmute(cal::calendar_module_entry.as_ptr()),
        );
        registry_add(
            "ctype",
            std::mem::transmute(ct::ctype_module_entry.as_ptr()),
        );
        registry_add(
            "curl",
            std::mem::transmute(cu::curl_module_entry.as_ptr()),
        );
        // Round 534: dba between curl and uri (probed oracle
        // get_loaded_extensions: ...,curl,dba,uri,...).
        registry_add(
            "dba",
            std::mem::transmute(dba::dba_module_entry.as_ptr()),
        );
        registry_add(
            "uri",
            std::mem::transmute(uri::uri_module_entry.as_ptr()),
        );
        registry_add(
            "json",
            std::mem::transmute(js::json_module_entry.as_ptr()),
        );
        // Round 540: enchant between json and mbstring (probed
        // oracle get_loaded_extensions: ...,uri,json,enchant,
        // mbstring,SPL,...; php -m same order).
        registry_add(
            "enchant",
            std::mem::transmute(enchant::enchant_module_entry.as_ptr()),
        );
        // Round 527: mbstring + SPL between json and fileinfo
        // (adding exif re-sorted the dependency order; probed
        // oracle get_loaded_extensions: ...,json,mbstring,SPL,
        // fileinfo,...).
        registry_add(
            "mbstring",
            std::mem::transmute(mb::mbstring_module_entry.as_ptr()),
        );
        registry_add(
            "spl",
            std::mem::transmute(spl::spl_module_entry.as_ptr()),
        );
        // Round 535: FFI between SPL and fileinfo (probed
        // oracle get_loaded_extensions: ...,mbstring,SPL,FFI,
        // fileinfo,...).
        registry_add(
            "ffi",
            std::mem::transmute(ffi::ffi_module_entry.as_ptr()),
        );
        // Round 514: fileinfo between json and filter (probed
        // oracle get_loaded_extensions: ...,json,fileinfo,
        // filter,gd,...).
        registry_add(
            "fileinfo",
            std::mem::transmute(finfo::fileinfo_module_entry.as_ptr()),
        );
        // Round 508: filter between json and gd (probed oracle
        // get_loaded_extensions: ...,json,filter,gd,hash,...).
        registry_add(
            "filter",
            std::mem::transmute(filt::filter_module_entry.as_ptr()),
        );
        // Round 533: ftp between filter and gd (probed oracle
        // get_loaded_extensions: ...,filter,ftp,gd,...).
        registry_add(
            "ftp",
            std::mem::transmute(ftp::php_ftp_module_entry.as_ptr()),
        );
        // Round 504: gd after json (probed oracle
        // get_loaded_extensions: ...,json,gd,hash,...).
        registry_add(
            "gd",
            std::mem::transmute(gd::gd_module_entry.as_ptr()),
        );
        // Round 545: gettext between gd and gmp (probed oracle
        // get_loaded_extensions: ...,gd,gettext,gmp,...;
        // php -m same).
        registry_add(
            "gettext",
            std::mem::transmute(gettext::php_gettext_module_entry.as_ptr()),
        );
        // Round 513: gmp between gd and hash (probed oracle
        // get_loaded_extensions: ...,gd,gmp,hash,iconv,...).
        registry_add(
            "gmp",
            std::mem::transmute(gmp::gmp_module_entry.as_ptr()),
        );
        registry_add(
            "hash",
            std::mem::transmute(hh::hash_module_entry.as_ptr()),
        );
        // Round 511: iconv between hash and SPL (probed oracle
        // get_loaded_extensions: ...,gd,hash,iconv,SPL,
        // mbstring,...).
        registry_add(
            "iconv",
            std::mem::transmute(icv::iconv_module_entry.as_ptr()),
        );
        // Round 518: intl between iconv and SPL (probed oracle
        // get_loaded_extensions: ...,iconv,intl,SPL,mbstring,...).
        registry_add(
            "intl",
            std::mem::transmute(intl::intl_module_entry.as_ptr()),
        );
        registry_add(
            "session",
            std::mem::transmute(sess::session_module_entry.as_ptr()),
        );
        // Round 528: ldap between session and standard (probed
        // oracle get_loaded_extensions).
        registry_add(
            "ldap",
            std::mem::transmute(ldap::ldap_module_entry.as_ptr()),
        );
        registry_add("standard", standard_module_entry());
        // Round 527: libxml between standard and mysqlnd (the
        // exif re-sort; probed oracle get_loaded_extensions).
        registry_add(
            "libxml",
            std::mem::transmute(lx::libxml_module_entry.as_ptr()),
        );
        registry_add(
            "mysqlnd",
            std::mem::transmute(mn::mysqlnd_module_entry.as_ptr()),
        );
        registry_add(
            "mysqli",
            std::mem::transmute(mi::mysqli_module_entry.as_ptr()),
        );
        // Round 536: odbc between mysqli and Zend OPcache
        // (probed oracle get_loaded_extensions: ...,mysqli,odbc,
        // Zend OPcache,pcntl,...).
        registry_add(
            "odbc",
            std::mem::transmute(odbc::odbc_module_entry.as_ptr()),
        );
        registry_add(
            "zend opcache",
            std::mem::transmute(oc::opcache_module_entry.as_ptr()),
        );
        // Round 526: pcntl between Zend OPcache and PDO (probed
        // oracle get_loaded_extensions: ...,Zend OPcache,pcntl,
        // PDO,...; 43 modules with redis last).
        #[cfg(unix)]
        registry_add(
            "pcntl",
            std::mem::transmute(pcntl::pcntl_module_entry.as_ptr()),
        );
        registry_add(
            "pdo",
            std::mem::transmute(pd::pdo_module_entry.as_ptr()),
        );
        // Round 541: pdo_dblib between PDO and PDO_Firebird
        // (probed oracle get_loaded_extensions: ...,PDO,
        // pdo_dblib,PDO_Firebird,pdo_mysql,...; php -m same).
        registry_add(
            "pdo_dblib",
            std::mem::transmute(pdodblib::pdo_dblib_module_entry.as_ptr()),
        );
        // Round 538: PDO_Firebird between PDO and pdo_mysql
        // (probed oracle get_loaded_extensions: ...,PDO,
        // PDO_Firebird,pdo_mysql,...; php -m same order).
        registry_add(
            "pdo_firebird",
            std::mem::transmute(pdofb::pdo_firebird_module_entry.as_ptr()),
        );
        registry_add(
            "pdo_mysql",
            std::mem::transmute(pm::pdo_mysql_module_entry.as_ptr()),
        );
        // Round 544: PDO_ODBC between pdo_mysql and pdo_pgsql
        // (probed oracle get_loaded_extensions: ...,pdo_mysql,
        // PDO_ODBC,pdo_pgsql,...; php -m same).
        registry_add(
            "pdo_odbc",
            std::mem::transmute(pdoodbc::pdo_odbc_module_entry.as_ptr()),
        );
        // Round 528: pdo_pgsql between pdo_mysql and pdo_sqlite,
        // pgsql between pdo_sqlite and Phar (probed oracle
        // get_loaded_extensions).
        registry_add(
            "pdo_pgsql",
            std::mem::transmute(pdopg::pdo_pgsql_module_entry.as_ptr()),
        );
        registry_add(
            "pdo_sqlite",
            std::mem::transmute(ps::pdo_sqlite_module_entry.as_ptr()),
        );
        registry_add(
            "pgsql",
            std::mem::transmute(pgsql::pgsql_module_entry.as_ptr()),
        );
        // Round 509: Phar between pdo_sqlite and random (probed
        // oracle get_loaded_extensions: ...,pdo_sqlite,Phar,
        // random,Reflection,...).
        registry_add(
            "phar",
            std::mem::transmute(phar::phar_module_entry.as_ptr()),
        );
        // Round 526: posix between Phar and random (probed oracle
        // get_loaded_extensions: ...,Phar,posix,random,...).
        #[cfg(unix)]
        registry_add(
            "posix",
            std::mem::transmute(posix::posix_module_entry.as_ptr()),
        );
        registry_add(
            "random",
            std::mem::transmute(rr::random_module_entry.as_ptr()),
        );
        // Round 542: readline between random and Reflection
        // (probed oracle get_loaded_extensions: ...,random,
        // readline,Reflection,...; php -m same).
        registry_add(
            "readline",
            std::mem::transmute(readline::readline_module_entry.as_ptr()),
        );
        registry_add(
            "reflection",
            std::mem::transmute(rf::reflection_module_entry.as_ptr()),
        );
        // Round 527: exif between Reflection and SimpleXML
        // (probed oracle get_loaded_extensions).
        registry_add(
            "exif",
            std::mem::transmute(exif::exif_module_entry.as_ptr()),
        );
        // Round 546: shmop between exif and SimpleXML (probed
        // oracle get_loaded_extensions: ...,exif,shmop,
        // SimpleXML,...).
        registry_add(
            "shmop",
            std::mem::transmute(shmop::shmop_module_entry.as_ptr()),
        );
        registry_add(
            "simplexml",
            std::mem::transmute(sx::simplexml_module_entry.as_ptr()),
        );
        // Round 539: snmp between SimpleXML and soap (probed
        // oracle get_loaded_extensions: ...,SimpleXML,snmp,soap,
        // sockets,...; php -m same order).
        registry_add(
            "snmp",
            std::mem::transmute(snmp::snmp_module_entry.as_ptr()),
        );
        // Round 531: soap between SimpleXML and sockets (probed
        // oracle get_loaded_extensions).
        registry_add(
            "soap",
            std::mem::transmute(soap::soap_module_entry.as_ptr()),
        );
        registry_add(
            "sockets",
            std::mem::transmute(sock::sockets_module_entry.as_ptr()),
        );
        // Round 527: sodium between sockets and tokenizer
        // (probed oracle get_loaded_extensions).
        registry_add(
            "sodium",
            std::mem::transmute(sodium::sodium_module_entry.as_ptr()),
        );
        // Round 546: sysvmsg/sysvsem/sysvshm between sodium
        // and tidy (probed oracle get_loaded_extensions:
        // ...,sodium,sysvmsg,sysvsem,sysvshm,tidy,...).
        registry_add(
            "sysvmsg",
            std::mem::transmute(sysvmsg::sysvmsg_module_entry.as_ptr()),
        );
        registry_add(
            "sysvsem",
            std::mem::transmute(sysvsem::sysvsem_module_entry.as_ptr()),
        );
        registry_add(
            "sysvshm",
            std::mem::transmute(sysvshm::sysvshm_module_entry.as_ptr()),
        );
        // Round 537: tidy between sodium and tokenizer
        // (probed oracle get_loaded_extensions: ...,sodium,tidy,
        // tokenizer,dom,...).
        registry_add(
            "tidy",
            std::mem::transmute(tidy::tidy_module_entry.as_ptr()),
        );
        // Round 512: tokenizer between sockets and dom (probed
        // oracle get_loaded_extensions: ...,sockets,tokenizer,
        // dom,xml,...).
        registry_add(
            "tokenizer",
            std::mem::transmute(tok::tokenizer_module_entry.as_ptr()),
        );
        registry_add(
            "dom",
            std::mem::transmute(dom::dom_module_entry.as_ptr()),
        );
        registry_add(
            "xml",
            std::mem::transmute(xm::xml_module_entry.as_ptr()),
        );
        registry_add(
            "xmlreader",
            std::mem::transmute(xr::xmlreader_module_entry.as_ptr()),
        );
        registry_add(
            "xmlwriter",
            std::mem::transmute(xw::xmlwriter_module_entry.as_ptr()),
        );
        // Round 532: xsl between xmlwriter and zip (probed
        // oracle get_loaded_extensions).
        registry_add(
            "xsl",
            std::mem::transmute(xsl::xsl_module_entry.as_ptr()),
        );
        registry_add(
            "zip",
            std::mem::transmute(zp::zip_module_entry.as_ptr()),
        );
        // Round 547: cgi-fcgi between zip and redis in CGI
        // mode (probed oracle php-cgi get_loaded_extensions).
        if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            registry_add("cgi-fcgi", cgi_module_entry());
        }
        // Round 525: redis last (probed oracle-with-phpredis
        // get_loaded_extensions: ...,zip,redis; the shared
        // extension loads after every static module).
        registry_add(
            "redis",
            std::mem::transmute(redis::redis_module_entry.as_ptr()),
        );
        // Round 553: apcu after redis, last before cli_server
        // (probed oracle get_loaded_extensions:
        // ...,zip,redis,apcu; in CGI ...,zip,cgi-fcgi,redis,
        // apcu — the shared extensions load after the SAPI
        // module in -d extension= order).
        registry_add(
            "apcu",
            std::mem::transmute(apcu::apcu_module_entry.as_ptr()),
        );
        // Round 554: imagick after apcu, last before cli_server
        // (probed oracle get_loaded_extensions:
        // ...,zip,redis,apcu,imagick; in CGI ...,zip,cgi-fcgi,
        // redis,apcu,imagick — the shared extensions load after
        // the SAPI module in -d extension= order).
        registry_add(
            "imagick",
            std::mem::transmute(imagick::imagick_module_entry.as_ptr()),
        );
        // Round 610: xdebug after imagick, last before
        // cli_server (probed oracle get_loaded_extensions:
        // ...,zip,redis,apcu,imagick,xdebug).
        registry_add(
            "xdebug",
            std::mem::transmute(xdebug::xdebug_module_entry.as_ptr()),
        );
        // Round 618: event after xdebug, last before
        // cli_server (oracle probe order ...,imagick,xdebug,
        // event).
        registry_add(
            "event",
            std::mem::transmute(event::event_module_entry.as_ptr()),
        );
        // Round 622: igbinary + msgpack after event, last
        // before cli_server (oracle probe order
        // ...,xdebug,event,igbinary,msgpack).
        registry_add(
            "igbinary",
            std::mem::transmute(igbinary::igbinary_module_entry.as_ptr()),
        );
        registry_add(
            "msgpack",
            std::mem::transmute(msgpack::msgpack_module_entry.as_ptr()),
        );
        // Round 35: the cli_server module, registered LAST and
        // only in server mode — C registers it at SAPI startup
        // for the server SAPI only, and the oracle's
        // get_loaded_extensions() lists it last. SERVER_MODE is
        // set before the first served request; the Once runs once
        // per process, and a process never serves after running a
        // CLI mode, so the gate is exact. The key is the
        // lowercased name (see the "zend opcache" note above).
        if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
            registry_add("cli_server", cli_server_module_entry());
        }
    });
    set_current_module(standard_module_entry());
    // Round 45: the standard-filters + user-filters MINITs used
    // to run here (round 13), but that put the PSFS_* constants
    // FIRST in `--re standard`, while C registers them after the
    // file symbols (BASIC_MINIT_SUBMODULE order in
    // basic_functions.c: var, file, browscap, standard_filters,
    // user_filters, password, ..., dir, ..., user_streams). They
    // now run down with the other standard symbols, after
    // `register_basic_functions_symbols` + `register_file_symbols`
    // (the R13 constraint still holds there: current_module is
    // standard, and php_init_stream_wrappers at startup already
    // re-inited the filters hash, so the per-request factories
    // still re-register after it).
    // Round 13: mirror PHP_RINIT_FUNCTION(basic)
    // (ext/standard/basic_functions.c:404-407) — each request
    // resets the page-stat globals to -1 so `php_statpage()`
    // (pageinfo.c) re-stats on first use. The harness never
    // runs RINIT basic, so without this the zero-initialized
    // statics make getmyinode()/getlastmod() return 0 instead
    // of false (page_inode/page_mtime stay 0, never -1): with
    // sapi_get_stat() returning NULL (no script file) the
    // statpage fills only uid/gid from getuid()/getgid(), and
    // inode/mtime stay -1, so both functions return false —
    // the same as the C oracle run with `-r`.
    (*bf::basic_globals.as_ptr()).page_uid = -1;
    (*bf::basic_globals.as_ptr()).page_gid = -1;
    (*bf::basic_globals.as_ptr()).page_inode = -1;
    (*bf::basic_globals.as_ptr()).page_mtime = -1;
    // Round 14: the real `zend_register_default_classes`
    // (Zend/zend_default_classes.c) — in C order: interfaces,
    // exception, iterator wrapper, closure, generator, weakref,
    // attribute, enum, fiber. It replaces the nine individual
    // registrar calls the harness used to make here.
    // Round 19: the default classes are Core classes (Zend/zend.c
    // ZEND_MINIT_FUNCTION(core) runs with EG(current_module) = the
    // Core entry) — register them under Core, not standard, so
    // getClassNames("standard") no longer lists them and their
    // getExtensionName() is "Core". stdClass is likewise Core
    // (zm_startup_core). Restored to standard below for the
    // standard-module classes (AssertionError, __PHP_Incomplete_Class,
    // RoundingMode).
    set_current_module(core_module_entry());
    if !fast_request {
    dc::zend_register_default_classes();
    }
    // Round 9: stdClass (`register_class_stdClass`, from
    // `zm_startup_core` in zend_builtin_functions.c) — sets
    // `zend_standard_class_def.get()`, which `object_init`/`object_finit`
    // and object-mode `json_decode()` read. The harness never called
    // `zm_startup_core` (it would also run
    // `zend_register_default_classes`, now the real function,
    // called above), so stdClass
    // was never registered and the first object-mode json_decode
    // segfaulted in `zend_objects_fnew` (NULL ce + 0x20). Note the
    // assignment lives in `zm_startup_core`, not in
    // `register_class_stdClass` itself, so it is done here. The
    // two modules define their own (layout-identical)
    // `_zend_class_entry`, so the pointer is transmuted — the same
    // pattern as the `ext_functions` tables below.
    if !fast_request {
    z::zend_standard_class_def.set(std::mem::transmute(zbf::register_class_stdClass()));
    }
    // Round 19: back to standard — the classes below are standard's
    // (see the Core note above).
    set_current_module(standard_module_entry());
    // Round 46: the date/pcre symbols, the sqlite3 MINIT and the
    // hash classes now run in the early region of phase 2 below,
    // right after the date table (phase 1 above), in
    // C's sorted MINIT order — date, pcre, sqlite3, hash. They
    // cannot run here: the date symbols add #[Deprecated]
    // attributes to strftime/gmstrftime/date_sunrise/date_sunset,
    // which needs the date table registered first (running them
    // here segfaulted the first R46 verification run).
    // Round 9: ext/date (php_date.c) — `date_register_classes()`
    // (php_date_arginfo.h) registers DateTime/DateTimeImmutable/
    // DateTimeZone/DateInterval/DatePeriod and the Date* exception
    // classes. Same spot as the core registrars above: it needs
    // EG(current_module) (set above) and zend_ce_exception.get() (registered
    // above) for the Date*Exception parents. Round 16: current_module
    // is the date entry for this call, so the classes carry
    // module "date" (ReflectionExtension::getClasses("date")).
    set_current_module(std::mem::transmute(dt::date_module_entry.as_ptr()));
    if !fast_request {
    dt::date_register_classes();
    }
    set_current_module(standard_module_entry());
    ea::init_executor();
    // Round 47: PHASE 1 — function tables, in C's php_modules[]
    // insertion order. C registers each module's `ext_functions`
    // table in `zend_register_module_ex` when the module is first
    // registered (php_register_extensions over
    // php_builtin_extensions[], main/internal_functions.c: date,
    // pcre, sqlite3, ctype, hash, json, lexbor, mbstring, standard,
    // spl, mysqlnd, mysqli, opcache, pdo, pdo_mysql, pdo_sqlite,
    // random, reflection, uri), while MINITs run later in sorted
    // order (zend_startup_modules, Zend/zend_API.c:2624) — so
    // function order follows insertion while constants/classes
    // follow sorted order (round 46). The oracle's
    // get_defined_functions blocks are exactly this order: Core
    // (zend builtins, registered by zend_startup before the modules),
    // date, pcre, ctype, hash, json, mbstring, standard, SPL,
    // mysqli, Zend OPcache, PDO, random, then the SAPI
    // additional_functions (dl, cli_set_process_title,
    // cli_get_process_title — main/main.c:2400, after
    // zend_startup_modules, under the standard entry) last.
    // Modules with no function table (sqlite3, lexbor, mysqlnd,
    // pdo_mysql, pdo_sqlite, reflection, uri) contribute nothing
    // here. All MINITs/symbols/classes stay in phase 2 below, in
    // the round-46 sorted order — every table is registered here
    // first, so the round-46 symbols dependencies (attribute
    // lookups need the table; PCRE_VERSION/MB_ONIGURUMA_VERSION
    // need their MINITs, which still run before the symbols in
    // phase 2) keep holding.
    // Same for the Zend builtin functions (zend_builtin_functions.c,
    // round 5): `strlen`, `strcmp`, `func_get_args` and friends live
    // in this TU's own `ext_functions` table (63 entries), NOT in the
    // standard table. Registering it mirrors
    // `zend_register_module_ex` for the Core module — but NOT
    // `zend_startup_builtin_functions()` itself, which would also
    // call `zm_startup_core` -> `zend_register_default_classes`
    // (the harness calls the real one directly above instead).
    // Round 19: registered under the Core
    // entry (they are Zend builtins — strlen's extension is "Core"),
    // restored to standard afterwards.
    set_current_module(core_module_entry());
    let btable = &raw const zbf::ext_functions as *const zbf::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(btable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // date table (49 entries) — insertion order #2.
    set_current_module(std::mem::transmute(dt::date_module_entry.as_ptr()));
    let dtable = &raw const dt::ext_functions as *const dt::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(dtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // libxml table (8 entries) — insertion order after date
    // (round 491; php_builtin_extensions order date, libxml, pcre).
    set_current_module(std::mem::transmute(lx::libxml_module_entry.as_ptr()));
    let lxtable = &raw const lx::ext_functions as *const lx::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(lxtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // openssl table (64 entries) — insertion order after libxml
    // (round 496; php_builtin_extensions order date, libxml,
    // openssl, pcre; probed openssl_* after libxml_*, before preg_*).
    set_current_module(std::mem::transmute(ossl::openssl_module_entry.as_ptr()));
    let ossltable = &raw const ossl::ext_functions as *const ossl::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ossltable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // pcre table (11 entries) — insertion order #3.
    set_current_module(std::mem::transmute(pc::pcre_module_entry.as_ptr()));
    let ptable = &raw const pc::ext_functions as *const pc::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // zlib table (30 entries) — insertion order after sqlite3
    // (round 488; oracle rebuilt with --with-zlib, php_builtin_extensions
    // order date, pcre, sqlite3, zlib, ctype, ...).
    set_current_module(std::mem::transmute(zb::php_zlib_module_entry.as_ptr()));
    let zltable = &raw const zb::ext_functions as *const zb::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(zltable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 529: bcmath table (14 entries) — insertion order
    // after zlib, before calendar (probed get_defined_functions:
    // inflate_get_read_len, bcadd..bcround, cal_days_in_month).
    set_current_module(std::mem::transmute(bcmath::bcmath_module_entry.as_ptr()));
    let bcmathtable = &raw const bcmath::ext_functions as *const bcmath::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(bcmathtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 543: bz2 table (10 entries) — insertion order
    // after bcmath, before calendar (probed
    // get_defined_functions: bcround, bzopen..bzdecompress,
    // cal_days_in_month; 2,128 internal functions).
    set_current_module(std::mem::transmute(bz2::bz2_module_entry.as_ptr()));
    let bz2table = &raw const bz2::ext_functions as *const bz2::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(bz2table),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 527: calendar table (18 entries) — insertion order
    // after zlib, before ctype (probed get_defined_functions:
    // inflate_get_read_len, cal_days_in_month..unixtojd,
    // ctype_alnum).
    set_current_module(std::mem::transmute(cal::calendar_module_entry.as_ptr()));
    let caltable = &raw const cal::ext_functions as *const cal::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(caltable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // ctype table (11 entries) — insertion order #4; the table IS the registration (no MINIT).
    set_current_module(std::mem::transmute(ct::ctype_module_entry.as_ptr()));
    let ctable = &raw const ct::ext_functions as *const ct::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ctable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // curl table (35 entries) — insertion order after ctype
    // (round 497; probed curl_* after ctype_*, before hash_*).
    set_current_module(std::mem::transmute(cu::curl_module_entry.as_ptr()));
    let cutable = &raw const cu::ext_functions as *const cu::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(cutable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 534: dba table (15 entries) — insertion order
    // after curl, before dom (probed get_defined_functions:
    // curl_version, dba_popen..dba_list, dom_import_simplexml).
    set_current_module(std::mem::transmute(dba::dba_module_entry.as_ptr()));
    let dbatable = &raw const dba::ext_functions as *const dba::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(dbatable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // dom table (2 entries: dom_import_simplexml +
    // Dom\import_simplexml) — insertion order after curl, before
    // hash (round 499; probed get_defined_functions).
    set_current_module(std::mem::transmute(dom::dom_module_entry.as_ptr()));
    let domtable = &raw const dom::ext_functions as *const dom::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(domtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 540: enchant table (25 entries) — insertion order
    // after dom, before mbstring (probed get_defined_functions:
    // enchant_broker_init..enchant_dict_describe between
    // dom\\import_simplexml and mb_language).
    set_current_module(std::mem::transmute(enchant::enchant_module_entry.as_ptr()));
    let enchanttable = &raw const enchant::ext_functions as *const enchant::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(enchanttable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 527: mbstring table (65 entries) moved here, after
    // dom and before exif/fileinfo (the exif re-sort; probed
    // get_defined_functions: dom\\import_simplexml, mb_language..
    // mb_regex_set_options, exif_tagname). The MINIT + symbols
    // run in phase 2 below.
    set_current_module(std::mem::transmute(mb::mbstring_module_entry.as_ptr()));
    let mbtable = &raw const mb::ext_functions as *const mb::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(mbtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 527: exif table (4 entries) — insertion order after
    // mbstring, before fileinfo (probed get_defined_functions:
    // mb_regex_set_options, exif_tagname, exif_read_data,
    // exif_thumbnail, exif_imagetype, finfo_open).
    set_current_module(std::mem::transmute(exif::exif_module_entry.as_ptr()));
    let exiftable = &raw const exif::ext_functions as *const exif::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(exiftable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // fileinfo table (6 entries) — insertion order after dom,
    // before filter (round 514; probed get_defined_functions:
    // dom\\import_simplexml,finfo_open..mime_content_type,
    // filter_has_var).
    set_current_module(std::mem::transmute(finfo::fileinfo_module_entry.as_ptr()));
    let finfotable = &raw const finfo::ext_functions as *const finfo::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(finfotable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // filter table (7 entries) — insertion order after dom,
    // before gd (round 508; probed filter_has_var after
    // dom\\import_simplexml, filter_id before gd_info).
    set_current_module(std::mem::transmute(filt::filter_module_entry.as_ptr()));
    let filttable = &raw const filt::ext_functions as *const filt::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(filttable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 533: ftp table (36 entries) — insertion order
    // after filter, before gd (probed get_defined_functions:
    // filter_id, ftp_connect..ftp_get_option, gd_info).
    set_current_module(std::mem::transmute(ftp::php_ftp_module_entry.as_ptr()));
    let ftptable = &raw const ftp::ext_functions as *const ftp::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ftptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // gd table (104 entries) — insertion order after dom, before
    // hash (round 504; probed gd_info after dom\\import_simplexml,
    // before hash_*).
    set_current_module(std::mem::transmute(gd::gd_module_entry.as_ptr()));
    let gdtable = &raw const gd::ext_functions as *const gd::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(gdtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 545: gettext table (10 entries) — insertion order
    // after gd, before gmp (probed get_defined_functions:
    // imageresolution,textdomain..bind_textdomain_codeset,
    // gmp_init). No MINIT in the C module entry.
    set_current_module(std::mem::transmute(gettext::php_gettext_module_entry.as_ptr()));
    let gettexttable = &raw const gettext::ext_functions as *const gettext::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(gettexttable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // gmp table (51 entries) — insertion order after gd,
    // before hash (round 513; probed get_defined_functions:
    // imageresolution,gmp_init..gmp_binomial,hash).
    set_current_module(std::mem::transmute(gmp::gmp_module_entry.as_ptr()));
    let gmptable = &raw const gmp::ext_functions as *const gmp::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(gmptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // hash table (15 entries) — insertion order #5.
    set_current_module(std::mem::transmute(hh::hash_module_entry.as_ptr()));
    let htable = &raw const hh::ext_functions as *const hh::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(htable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 511: iconv table (10 entries) — insertion order
    // after hash, before json (probed oracle: hash_hkdf,
    // iconv_strlen..iconv_get_encoding, json_encode).
    set_current_module(std::mem::transmute(icv::iconv_module_entry.as_ptr()));
    let ictable = &raw const icv::ext_functions as *const icv::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ictable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 518: intl table (stage 1: 7 entries —
    // intl_get_error_code/intl_get_error_message/intl_is_failure/
    // intl_error_name + normalizer_normalize/
    // normalizer_is_normalized/normalizer_get_raw_decomposition;
    // the other 180 oracle functions are absent, listed in
    // NOTES R518, not stubbed) — insertion order after iconv,
    // before json.
    set_current_module(std::mem::transmute(intl::intl_module_entry.as_ptr()));
    let intltable = &raw const intl::ext_functions as *const intl::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(intltable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // json table (5 entries) — insertion order #6 (the MINIT runs in phase 2 below, sorted order).
    set_current_module(std::mem::transmute(js::json_module_entry.as_ptr()));
    let jtable = &raw const js::ext_functions as *const js::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(jtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 528: ldap table (56 entries) — insertion order after
    // json, before standard (probed get_defined_functions:
    // json_last_error_msg, ldap_connect..ldap_parse_exop,
    // set_time_limit).
    set_current_module(std::mem::transmute(ldap::ldap_module_entry.as_ptr()));
    let ldaptable = &raw const ldap::ext_functions as *const ldap::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ldaptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 527: restore the standard entry before its table.
    // The mbstring table used to sit between json and standard
    // and restored it; moving mbstring after dom (the exif
    // re-sort) left EG(current_module) = json here, so every
    // standard function attributed to json (7 rust-only .phpt:
    // reflection 013/019/getExtension(Name),
    // get_extension_funcs_basic, bug61116, sapi 004).
    set_current_module(standard_module_entry());
    // Mirror `zend_register_module_ex` (Zend/zend_API.c:2695) for the
    // standard module: register the generated `ext_functions[]` table
    // (ext/standard/basic_functions.c, round 7) in the global
    // function table. This is what makes `count()`
    // (ext/standard/array.c, round 6) callable from PHP scripts.
    // The full MINIT (`zm_startup_basic`) is NOT called: it runs the
    // submodule MINITs (`zm_startup_var`, `zm_startup_file`, ...) that
    // live in still-untranslated TUs (gen-shim abort stubs).
    // Registration itself only stores handler pointers — entries for
    // untranslated TUs abort only if actually called. The two
    // `zend_function_entry` types are layout-identical but distinct
    // Rust types (one per TU), so the table pointer is transmuted.
    let table = &raw const bf::ext_functions as *const bf::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(table),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // SPL table (15 entries) — insertion order #9 (the 8 sub-MINITs run in phase 2 below).
    set_current_module(std::mem::transmute(spl::spl_module_entry.as_ptr()));
    let stable = &raw const spl::ext_functions as *const spl::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(stable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // mysqli table (107 entries) — insertion order #10 (the MINIT + RINIT run last in phase 2).
    set_current_module(std::mem::transmute(mi::mysqli_module_entry.as_ptr()));
    let mitable = &raw const mi::ext_functions as *const mi::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(mitable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 536: odbc table (48 entries), insertion order
    // after mysqli, before opcache (probed oracle
    // get_defined_functions: ...,mysqli_refresh,odbc_close_all,
    // ...,odbc_connection_string_quote,opcache_reset,...).
    set_current_module(std::mem::transmute(odbc::odbc_module_entry.as_ptr()));
    let odbctable = &raw const odbc::ext_functions as *const odbc::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(odbctable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 15: opcache function table (ext/opcache/zend_accelerator_module.c)
    // — opcache_get_status/reset/compile_file/is_script_cached/
    // get_configuration/invalidate/jit_blacklist. No MINIT: see INI_INIT above.
    set_current_module(std::mem::transmute(oc::opcache_module_entry.as_ptr()));
    let octable = &raw const oc::ext_functions as *const oc::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(octable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 526: pcntl table (29 entries) — insertion order
    // after opcache, before PDO (probed get_defined_functions).
    #[cfg(unix)]
    {
        set_current_module(std::mem::transmute(pcntl::pcntl_module_entry.as_ptr()));
        let pcntltable = &raw const pcntl::ext_functions as *const pcntl::zend_function_entry;
        let result = api::zend_register_functions(
            std::ptr::null_mut(),
            std::mem::transmute(pcntltable),
            std::ptr::null_mut(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, api::SUCCESS);
        set_current_module(standard_module_entry());
    }

    // PDO table (pdo_drivers, 1 entry) — insertion order #12 (the MINIT runs in phase 2 below).
    set_current_module(std::mem::transmute(pd::pdo_module_entry.as_ptr()));
    let pdtable = &raw const pd::ext_functions as *const pd::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(pdtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 528: pgsql table (121 entries) — insertion order
    // after PDO, before posix (probed get_defined_functions:
    // pdo_drivers, pg_connect..pg_socket_poll, posix_kill).
    // pdo_pgsql has no function table (NULL in the module entry).
    set_current_module(std::mem::transmute(pgsql::pgsql_module_entry.as_ptr()));
    let pgsqltable = &raw const pgsql::ext_functions as *const pgsql::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(pgsqltable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 526: posix table (41 entries) — insertion order
    // after PDO, before random (probed get_defined_functions:
    // pdo_drivers, posix_kill..posix_fpathconf, lcg_value).
    #[cfg(unix)]
    {
        set_current_module(std::mem::transmute(posix::posix_module_entry.as_ptr()));
        let posixtable = &raw const posix::ext_functions as *const posix::zend_function_entry;
        let result = api::zend_register_functions(
            std::ptr::null_mut(),
            std::mem::transmute(posixtable),
            std::ptr::null_mut(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, api::SUCCESS);
        set_current_module(standard_module_entry());
    }

    // random table (9 entries) — insertion order #13 (classes/symbols/RINIT run in phase 2 below).
    set_current_module(std::mem::transmute(rr::random_module_entry.as_ptr()));
    let rtable = &raw const rr::ext_functions as *const rr::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(rtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 542: readline table (13 entries) — insertion order
    // after random, before session (probed
    // get_defined_functions: readline..readline_on_new_line
    // between random_int and session_name).
    set_current_module(std::mem::transmute(readline::readline_module_entry.as_ptr()));
    let readlinetable =
        &raw const readline::ext_functions as *const readline::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(readlinetable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // session table (23 entries) — insertion order after random
    // (round 489; php_builtin_extensions order ..., random,
    // reflection, session, uri; reflection/uri have no table).
    set_current_module(std::mem::transmute(sess::session_module_entry.as_ptr()));
    let sesstable = &raw const sess::ext_functions as *const sess::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(sesstable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 546: shmop table (6 entries) — insertion order
    // after session, before simplexml (probed
    // get_defined_functions: session_start,
    // shmop_open..shmop_delete, simplexml_load_file).
    set_current_module(std::mem::transmute(shmop::shmop_module_entry.as_ptr()));
    let shmoptable = &raw const shmop::ext_functions as *const shmop::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(shmoptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // simplexml table (3 entries) — insertion order after session
    // (round 493; probed get_defined_functions: simplexml_* after
    // session_start, before socket_select).
    set_current_module(std::mem::transmute(sx::simplexml_module_entry.as_ptr()));
    let sxtable = &raw const sx::ext_functions as *const sx::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(sxtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 539: snmp table (24 entries) — insertion order after
    // simplexml, before soap (probed get_defined_functions:
    // snmpget..snmp_read_mib between simplexml_import_dom and
    // use_soap_error_handler).
    set_current_module(std::mem::transmute(snmp::snmp_module_entry.as_ptr()));
    let snmptable = &raw const snmp::ext_functions as *const snmp::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(snmptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 531: soap table (2 entries) — insertion order after
    // simplexml, before sockets (probed get_defined_functions:
    // use_soap_error_handler,is_soap_fault between
    // simplexml_import_dom and socket_select).
    set_current_module(std::mem::transmute(soap::soap_module_entry.as_ptr()));
    let soaptable = &raw const soap::ext_functions as *const soap::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(soaptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // sockets table (37 entries) — insertion order after session
    // (round 490; php_builtin_extensions order ..., session,
    // sockets, uri; uri has no table).
    set_current_module(std::mem::transmute(sock::sockets_module_entry.as_ptr()));
    let socktable = &raw const sock::ext_functions as *const sock::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(socktable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    // Round 527: sodium table (104 entries) — insertion order
    // after sockets, before tokenizer (probed
    // get_defined_functions: socket_addrinfo_explain,
    // sodium_crypto_aead_aes256gcm_is_available..
    // sodium_crypto_scalarmult_base, token_get_all).
    set_current_module(std::mem::transmute(sodium::sodium_module_entry.as_ptr()));
    let sodiumtable = &raw const sodium::ext_functions as *const sodium::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(sodiumtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 546: sysvmsg table (7 entries) — insertion
    // order after sodium, before sysvsem (probed
    // get_defined_functions: sodium_crypto_scalarmult_base,
    // msg_get_queue..msg_queue_exists, sem_get).
    set_current_module(std::mem::transmute(sysvmsg::sysvmsg_module_entry.as_ptr()));
    let sysvmsgtable = &raw const sysvmsg::ext_functions as *const sysvmsg::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(sysvmsgtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 546: sysvsem table (4 entries) — insertion
    // order after sysvmsg, before sysvshm (probed
    // get_defined_functions: msg_queue_exists,
    // sem_get..sem_remove, shm_attach).
    set_current_module(std::mem::transmute(sysvsem::sysvsem_module_entry.as_ptr()));
    let sysvsemtable = &raw const sysvsem::ext_functions as *const sysvsem::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(sysvsemtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 546: sysvshm table (7 entries) — insertion
    // order after sysvsem, before tidy (probed
    // get_defined_functions: sem_remove,
    // shm_attach..shm_remove_var, tidy_parse_string).
    set_current_module(std::mem::transmute(sysvshm::sysvshm_module_entry.as_ptr()));
    let sysvshmtable = &raw const sysvshm::ext_functions as *const sysvshm::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(sysvshmtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 537: tidy table (24 entries) — insertion order
    // after sodium, before tokenizer (probed oracle
    // get_defined_functions: ...,sodium_crypto_scalarmult_base,
    // tidy_parse_string..tidy_get_body, token_get_all).
    set_current_module(std::mem::transmute(tidy::tidy_module_entry.as_ptr()));
    let tidytable = &raw const tidy::ext_functions as *const tidy::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(tidytable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // tokenizer table (2 entries) — insertion order after sockets,
    // before xml (round 512; probed get_defined_functions:
    // token_get_all,token_name after socket_addrinfo_*,
    // before xml_parser_create).
    set_current_module(std::mem::transmute(tok::tokenizer_module_entry.as_ptr()));
    let toktable = &raw const tok::ext_functions as *const tok::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(toktable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);

    set_current_module(standard_module_entry());

    // xml table (22 entries) — insertion order after sockets
    // (round 492; probed get_defined_functions: xml_* after
    // socket_addrinfo_*, before the dl/cli tail).
    set_current_module(std::mem::transmute(xm::xml_module_entry.as_ptr()));
    let xmltable = &raw const xm::ext_functions as *const xm::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(xmltable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // xmlwriter table (42 entries) — insertion order after xml
    // (round 495; probed get_defined_functions: xmlwriter_* after
    // xml_parser_get_option, before the dl/cli tail).
    set_current_module(std::mem::transmute(xw::xmlwriter_module_entry.as_ptr()));
    let xwtable = &raw const xw::ext_functions as *const xw::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(xwtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // zip table (10 entries) — insertion order after xmlwriter
    // (round 498; probed get_defined_functions: zip_* after
    // xmlwriter_flush, before the dl/cli tail).
    set_current_module(std::mem::transmute(zp::zip_module_entry.as_ptr()));
    let zptable = &raw const zp::ext_functions as *const zp::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(zptable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 547: the cgi-fcgi function table (cgi_main.c
    // cgi_functions): apache_child_terminate,
    // apache_request_headers, getallheaders (alias),
    // apache_response_headers — registered under the cgi-fcgi
    // module after zip, before the dl/additional tail (probed
    // oracle php-cgi get_defined_functions order). Arginfo
    // hand-built like dl's below (void = 1<<14, array = 1<<7).
    if !fast_request && CGI_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        set_current_module(cgi_module_entry());
        let void_arginfo = Box::leak(Box::new([bf::_zend_internal_arg_info {
            name: 0 as usize as *const c_char,
            type_0: bf::zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: 1 << 14,
            },
            default_value: ::core::ptr::null(),
        }]));
        let array_arginfo = Box::leak(Box::new([bf::_zend_internal_arg_info {
            name: 0 as usize as *const c_char,
            type_0: bf::zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: 1 << 7,
            },
            default_value: ::core::ptr::null(),
        }]));
        type CgiZif = fn(
            *mut bf::zend_execute_data,
            *mut bf::zval,
        );
        type CgiSrcZif = fn(
            *mut crate::zend_execute::zend_execute_data,
            *mut crate::zend::zval,
        );
        let child_term: CgiZif = {
            std::mem::transmute::<CgiSrcZif, CgiZif>(
                crate::cgi::zif_apache_child_terminate,
            )
        };
        let req_headers: CgiZif = {
            std::mem::transmute::<CgiSrcZif, CgiZif>(
                crate::cgi::zif_apache_request_headers_cgi,
            )
        };
        let resp_headers: CgiZif = {
            std::mem::transmute::<CgiSrcZif, CgiZif>(
                crate::zend_alloc_shim::zif_apache_response_headers,
            )
        };
        let entry = |fname: &'static [u8],
                     handler: CgiZif,
                     arg_info: *const bf::_zend_internal_arg_info|
         -> bf::zend_function_entry {
            bf::zend_function_entry {
                fname: fname.as_ptr() as *const c_char,
                handler: Some(handler),
                arg_info,
                num_args: 0,
                flags: 0,
                frameless_function_infos: ::core::ptr::null(),
                doc_comment: ::core::ptr::null(),
            }
        };
        let cgi_table = Box::leak(Box::new([
            entry(
                b"apache_child_terminate\0",
                child_term,
                void_arginfo.as_ptr(),
            ),
            entry(
                b"apache_request_headers\0",
                req_headers,
                array_arginfo.as_ptr(),
            ),
            entry(b"getallheaders\0", req_headers, array_arginfo.as_ptr()),
            entry(
                b"apache_response_headers\0",
                resp_headers,
                array_arginfo.as_ptr(),
            ),
            bf::zend_function_entry {
                fname: ::core::ptr::null(),
                handler: None,
                arg_info: ::core::ptr::null(),
                num_args: 0,
                flags: 0,
                frameless_function_infos: ::core::ptr::null(),
                doc_comment: ::core::ptr::null(),
            },
        ]));
        let result = api::zend_register_functions(
            std::ptr::null_mut(),
            std::mem::transmute(cgi_table.as_ptr()),
            std::ptr::null_mut(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, api::SUCCESS);
        set_current_module(standard_module_entry());
    }
    // Round 553: apcu table (14 entries) — insertion order
    // after zip (and the cgi-fcgi table in CGI mode), before
    // the dl/cli tail (probed oracle get_defined_functions:
    // zip_entry_close, apcu_clear_cache..apcu_entry, dl,
    // cli_set_process_title; 2,176 internal functions).
    set_current_module(std::mem::transmute(apcu::apcu_module_entry.as_ptr()));
    let apcutable = &raw const apcu::ext_functions as *const apcu::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(apcutable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 610: xdebug table (41 entries, arginfo order),
    // after apcu (imagick has no functions), before the
    // dl/cli tail. 38 handlers are loud abort stubs for the
    // unimplemented submodules (deferred.rs); xdebug_info,
    // xdebug_get_headers and xdebug_set_filter are real.
    set_current_module(std::mem::transmute(xdebug::xdebug_module_entry.as_ptr()));
    let xdebugtable = &raw const xdebug::ext_functions as *const xdebug::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(xdebugtable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 622: igbinary table (2 entries) + msgpack table
    // (4 entries incl. pack/unpack aliases), after xdebug
    // (event has no functions), before the dl/cli tail.
    set_current_module(std::mem::transmute(
        igbinary::igbinary_module_entry.as_ptr(),
    ));
    let igbinarytable =
        &raw const igbinary::igbinary_functions as *const igbinary::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(igbinarytable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(std::mem::transmute(
        msgpack::msgpack_module_entry.as_ptr(),
    ));
    let msgpacktable =
        &raw const msgpack::msgpack_functions as *const msgpack::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(msgpacktable),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    set_current_module(standard_module_entry());

    // Round 13: `dl()` is NOT in the standard `ext_functions`
    // table — it is registered by the CLI SAPI itself
    // (sapi/cli/php_cli.c `additional_functions[]`, alongside
    // cli_set_process_title/cli_get_process_title — registered
    // below since round 36). The C oracle's `dl()` works, so
    // the harness registers it the same way: a one-entry table
    // built here. Round 36: `dl` is CLI-only — the server's
    // table (php_cli_server.c:505) has no `dl`, and the oracle
    // under -S reports function_exists("dl") = 0, so the table
    // is registered only when SERVER_MODE is off.
    let server_mode = SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst);
    // Round 547: in CGI mode dl exists only in command-line mode
    // (cgi_main.c: additional_functions is set only when
    // !cgi && !fastcgi && !bindpath; the driver sets CGI_DL).
    let cgi_mode = CGI_MODE.load(std::sync::atomic::Ordering::SeqCst);
    if !fast_request
        && !server_mode
        && (!cgi_mode || CGI_DL.load(std::sync::atomic::Ordering::SeqCst))
    {
    // The arginfo is hand-built because c2rust dropped `arginfo_dl`
    // from the dl.c transpile (nothing in that TU references it —
    // the ZEND_FE entry lives in the SAPI table): return bool
    // (type mask (1<<2)|(1<<3), required_num_args 1 encoded in
    // the name field, exactly like `arginfo_set_time_limit`),
    // one string param `extension_filename` (mask (1<<6) =
    // IS_STRING). Box::leak: the registration stores the
    // pointers, so both arrays must outlive the request.
    let dl_arginfo = Box::leak(Box::new([
        bf::_zend_internal_arg_info {
            name: 1 as usize as *const c_char,
            type_0: bf::zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: (1 << 2) | (1 << 3),
            },
            default_value: ::core::ptr::null(),
        },
        bf::_zend_internal_arg_info {
            name: b"extension_filename\0".as_ptr() as *const c_char,
            type_0: bf::zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: 1 << 6,
            },
            default_value: ::core::ptr::null(),
        },
    ]));
    let dl_table = Box::leak(Box::new([
        bf::zend_function_entry {
            fname: b"dl\0".as_ptr() as *const c_char,
            handler: Some(std::mem::transmute::<
                fn(*mut dlm::zend_execute_data, *mut dlm::zval),
                fn(*mut bf::zend_execute_data, *mut bf::zval),
            >(dlm::zif_dl)),
            arg_info: dl_arginfo.as_ptr() as *const bf::_zend_internal_arg_info,
            num_args: 1,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        },
        bf::zend_function_entry {
            fname: ::core::ptr::null(),
            handler: None,
            arg_info: ::core::ptr::null(),
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        },
    ]));
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(dl_table.as_ptr()),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    } // end if dl gate (CLI / CGI command-line only)

    // Round 36: the CLI SAPI's `additional_functions`
    // (main/main.c:2400, registered under the standard module by
    // php_module_startup — the harness never calls the translated
    // php_module_startup, so this mirrors that step here, next to
    // the `dl` table which is the same table's first entry).
    // Plain CLI (sapi/cli/php_cli.c:458): dl (above) +
    // cli_set_process_title / cli_get_process_title.
    // Built-in server (sapi/cli/php_cli_server.c:505): those two +
    // apache_request_headers / apache_response_headers / getallheaders
    // (alias of apache_request_headers). SERVER_MODE is set before
    // the first served request and never for -S -i/-v/-m immediates,
    // so the branch is exact, like the SAPI-name branch at the top
    // of request_startup. Arginfo is hand-built like `dl`'s above
    // (first entry's name = required_num_args; type masks are
    // _IS_* bits: bool (1<<2)|(1<<3), ?string (1<<6)|(1<<1),
    // array 1<<7, string param 1<<6).
    if !fast_request {
    let set_title_arginfo = Box::leak(Box::new([
        bf::_zend_internal_arg_info {
            name: 1 as usize as *const c_char,
            type_0: bf::zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: (1 << 2) | (1 << 3),
            },
            default_value: ::core::ptr::null(),
        },
        bf::_zend_internal_arg_info {
            name: b"title\0".as_ptr() as *const c_char,
            type_0: bf::zend_type {
                ptr: ::core::ptr::null_mut(),
                type_mask: 1 << 6,
            },
            default_value: ::core::ptr::null(),
        },
    ]));
    let get_title_arginfo = Box::leak(Box::new([bf::_zend_internal_arg_info {
        name: 0 as usize as *const c_char,
        type_0: bf::zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: (1 << 6) | (1 << 1),
        },
        default_value: ::core::ptr::null(),
    }]));
    let headers_arginfo = Box::leak(Box::new([bf::_zend_internal_arg_info {
        name: 0 as usize as *const c_char,
        type_0: bf::zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: 1 << 7,
        },
        default_value: ::core::ptr::null(),
    }]));
    // The handlers live in zend_alloc_shim.rs; their execute_data /
    // zval are the zend_execute / zend flavours, transmuted to the
    // bf flavour like `dl`'s handler above (explicit type params —
    // a bare transmute sees the zero-sized fn-item type).
    type Zif = fn(
        *mut bf::zend_execute_data,
        *mut bf::zval,
    );
    type SrcZif = fn(
        *mut crate::zend_execute::zend_execute_data,
        *mut crate::zend::zval,
    );
    let set_title_handler: Zif = {
        std::mem::transmute::<SrcZif, Zif>(crate::zend_alloc_shim::zif_cli_set_process_title)
    };
    let get_title_handler: Zif = {
        std::mem::transmute::<SrcZif, Zif>(crate::zend_alloc_shim::zif_cli_get_process_title)
    };
    let req_headers_handler: Zif = {
        std::mem::transmute::<SrcZif, Zif>(
            crate::zend_alloc_shim::zif_apache_request_headers_cli,
        )
    };
    let resp_headers_handler: Zif = {
        std::mem::transmute::<SrcZif, Zif>(
            crate::zend_alloc_shim::zif_apache_response_headers,
        )
    };
    // Round 547: the CLI process-title functions are CLI/server
    // only — the CGI SAPI's additional_functions carries dl alone
    // (command-line mode), so neither title function exists under
    // php-cgi (probed).
    let mut entries: Vec<bf::zend_function_entry> = Vec::new();
    if !cgi_mode {
        entries.push(bf::zend_function_entry {
            fname: b"cli_set_process_title\0".as_ptr() as *const c_char,
            handler: Some(set_title_handler),
            arg_info: set_title_arginfo.as_ptr() as *const bf::_zend_internal_arg_info,
            num_args: 1,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        });
        entries.push(bf::zend_function_entry {
            fname: b"cli_get_process_title\0".as_ptr() as *const c_char,
            handler: Some(get_title_handler),
            arg_info: get_title_arginfo.as_ptr() as *const bf::_zend_internal_arg_info,
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        });
    }
    if server_mode {
        entries.push(bf::zend_function_entry {
            fname: b"apache_request_headers\0".as_ptr() as *const c_char,
            handler: Some(req_headers_handler),
            arg_info: headers_arginfo.as_ptr() as *const bf::_zend_internal_arg_info,
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        });
        entries.push(bf::zend_function_entry {
            fname: b"apache_response_headers\0".as_ptr() as *const c_char,
            handler: Some(resp_headers_handler),
            arg_info: headers_arginfo.as_ptr() as *const bf::_zend_internal_arg_info,
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        });
        entries.push(bf::zend_function_entry {
            fname: b"getallheaders\0".as_ptr() as *const c_char,
            handler: Some(req_headers_handler),
            arg_info: headers_arginfo.as_ptr() as *const bf::_zend_internal_arg_info,
            num_args: 0,
            flags: 0,
            frameless_function_infos: ::core::ptr::null(),
            doc_comment: ::core::ptr::null(),
        });
    }
    entries.push(bf::zend_function_entry {
        fname: ::core::ptr::null(),
        handler: None,
        arg_info: ::core::ptr::null(),
        num_args: 0,
        flags: 0,
        frameless_function_infos: ::core::ptr::null(),
        doc_comment: ::core::ptr::null(),
    });
    let additional_table = Box::leak(entries.into_boxed_slice());
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(additional_table.as_ptr()),
        std::ptr::null_mut(),
        crate::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    }

    // Round 66: load `-d extension=` / `-d zend_extension=` (and php.ini
    // extension= lines) — C's php_module_startup calls
    // php_ini_register_extensions() (main/main.c:2391) after the internal
    // extensions are registered (phase 1 above) and before
    // zend_startup_modules() runs the MINITs (phase 2 below), so a missing
    // .so warns here ("PHP Startup: Unable to load dynamic library ..." /
    // "Failed loading Zend extension ...") before any MINIT output. The
    // harness never called the translated function
    // (main_php_ini.rs:3368) — the lists php_init_config filled were never
    // applied, so `-d extension=nonexistent.so` was silent on every mode.
    // Once-guarded: the function destroys both lists, so it is
    // once-per-process by construction; the Once matches the other startup
    // blocks (lib tests share one process and call request_startup per
    // request). A successfully loaded .so would register its module here
    // (C order) — its MINIT would not run (the harness MINITs are explicit
    // calls), but no .so exists in the oracle's extension_dir, so the
    // success path is untestable here and only the failure path is covered.
    static EXTENSION_LOAD_INIT: Once = Once::new();
    EXTENSION_LOAD_INIT.call_once(|| {
        ini::php_ini_register_extensions();
    });

    // Round 47: the ctype and json tables now run in phase 1 above
    // (insertion order). ctype has no MINIT — the table IS the
    // registration. The json MINIT (`zm_startup_json`, round 9)
    // also registers the JsonSerializable/JsonException classes
    // and the JSON_* constants — it runs in the sorted-order
    // region below (round 46), not here.
    // Round 12: exec MINIT (ext/standard/exec.c) — sets cmd_max_len
    // via sysconf(_SC_ARG_MAX). Once-only (it only writes a static).
    static EXEC_INIT: Once = Once::new();
    EXEC_INIT.call_once(|| {
        let result = exc::zm_startup_exec(0, STANDARD_MODULE_NUMBER);
        assert_eq!(result, exc::SUCCESS);
    });
    // Round 12: password MINIT (ext/standard/password.c) — inits
    // the algo table (registers "2y" bcrypt) only. Once-only:
    // re-registering "2y" would fail the duplicate hash add
    // (zend_hash_add_ptr returns NULL). The PASSWORD_* constants
    // are NOT registered here: the fixup removes that call from
    // zm_startup_password (the harness's constants table is
    // rebuilt per request, so Once-registered constants vanish
    // after the first request) — they are registered per request
    // below, next to the date/basic symbols. Argon2 is compiled
    // out of this C build, so only "2y" is registered
    // (password_algos() returns ["2y"]).
    static PASSWORD_INIT: Once = Once::new();
    PASSWORD_INIT.call_once(|| {
        let result = pw::zm_startup_password(0, STANDARD_MODULE_NUMBER);
        assert_eq!(result, pw::SUCCESS);
    });
    // Round 13: assert MINIT (ext/standard/assert.c) — inits the
    // assert globals and registers the 5 ini entries
    // (assert.active/bail/warning/callback/exception). Once-only:
    // the globals init + ini registration must run exactly once
    // (ini entries are process-lifetime, like the core/Zend/file
    // tables in INI_INIT above). No constants in this MINIT — the
    // ASSERT_* constants come from register_basic_functions_symbols
    // (already called per request below), and EG(assertions) comes
    // from the Zend ini table (`zend.assertions`, registered in
    // INI_INIT). Must run after INI_INIT (zend_ini_startup first).
    static ASSERT_INIT: Once = Once::new();
    ASSERT_INIT.call_once(|| {
        let result = ast::zm_startup_assert(0, STANDARD_MODULE_NUMBER);
        assert_eq!(result, ast::SUCCESS);
    });
    // Round 22: url_scanner_ex table moved here from INI_INIT —
    // C runs it at basic_functions.c:336, after assert (:335), so
    // its ini entries register after the assert table and
    // getINIEntries("standard") lists them last, like the oracle.
    // (ext/standard/url_scanner_ex.c, zm_startup_url_scanner_ex —
    // registers url_rewriter.tags/host +
    // session.trans_sid_tags/hosts. Without it ctx->tags stays NULL
    // and the URL rewriter segfaults on the first tag during
    // output flush (bug44394, bug76643). The MINIT is called
    // directly with the standard module number (round 22: was 0,
    // which is Core's). Once-only: re-registering would fail.)
    static URL_SCANNER_INIT: Once = Once::new();
    URL_SCANNER_INIT.call_once(|| {
        let result = us::zm_startup_url_scanner_ex(
            crate::zend::MODULE_PERSISTENT,
            STANDARD_MODULE_NUMBER,
        );
        assert_eq!(result, us::SUCCESS);
    });
    // Same for the date (ext/date/php_date.c, round 9) `ext_functions`
    // table (49 entries: date/time/strtotime/mktime/DateTime methods
    // are plain functions here; the class methods are registered via
    // date_register_classes above). The DATE_* constants
    // (`register_php_date_symbols`, php_date_arginfo.h) run right
    // after the table (phase 1 above) in round 46 (C's sorted order has date
    // first after Core) — they must run after the table: the
    // symbols function adds #[Deprecated] attributes to
    // strftime/gmstrftime/date_sunrise/date_sunset, which looks
    // the functions up in the table just registered.
    // Round 16: current_module is the date entry for the table (phase 1 above).
    // Round 46: date symbols run here, right AFTER the date
    // table above — they MUST: register_php_date_symbols adds
    // #[Deprecated] attributes to strftime/gmstrftime/
    // date_sunrise/date_sunset via zend_add_function_attribute,
    // which looks the functions up in CG(function_table) and
    // derefs the result unchecked. Running it before the table
    // segfaulted the first R46 verification run (hash lookup
    // for "strftime" returning NULL). The table stays below
    // in insertion order; only the symbols moved up to keep
    // the constant order date, pcre, sqlite3, hash.
    if !fast_request {
    dt::register_php_date_symbols(DATE_MODULE_NUMBER);
    }
    // Round 500: lexbor MINIT, per request, right after the date
    // symbols and before openssl (probed oracle loaded order
    // Core,date,lexbor,openssl,...). No functions/constants/
    // classes/ini entries and no RINIT/RSHUTDOWN/MSHUTDOWN in the
    // C module entry; MINIT only runs lexbor_memory_setup with
    // the PHP allocators (femalloc/safe_ferealloc/fecalloc/efree),
    // which is idempotent, so re-running it per request like the
    // other MINITs is exact.
    set_current_module(std::mem::transmute(lexb::lexbor_module_entry.as_ptr()));
    let result = if fast_request { lexb::SUCCESS } else { lexb::zm_startup_lexbor(0, LEXBOR_MODULE_NUMBER) };
    assert_eq!(result, lexb::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 496: openssl MINIT, per request, right after the date
    // symbols and before pcre (probed oracle: constants categories
    // Core, date, openssl, pcre, ...; OpenSSL* classes after Date*,
    // before SQLite3). Registers the 3 classes + 70 constants,
    // backend init, ssl/tls xport transports (+ tcp factory
    // override) and https/ftps wrappers (already hand-registered
    // above, duplicate ignored). No RINIT/RSHUTDOWN in the C module
    // entry; ini table registered Once in INI_INIT (stripped).
    set_current_module(std::mem::transmute(ossl::openssl_module_entry.as_ptr()));
    let result = if fast_request { ossl::SUCCESS } else { ossl::zm_startup_openssl(0, OPENSSL_MODULE_NUMBER) };
    assert_eq!(result, ossl::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 46: pcre GINIT + MINIT moved here (right after the
    // date symbols) — the pcre symbols below need it:
    // register_php_pcre_symbols registers PCRE_VERSION from
    // `php_pcre_version.get()`, which is NULL until zm_startup_pcre
    // sets it (via _pcre2_config_str). Running the symbols
    // before the MINIT segfaulted in strlen(NULL) — the second
    // R46 verification crash. The pcre table + RINIT stay below
    // (function order unchanged); the MINIT only needs the ini
    // system (up since INI_INIT) and pcre_globals.get(), which the
    // GINIT in this same Once sets up first.
    static PCRE_INIT: Once = Once::new();
    PCRE_INIT.call_once(|| {
        pc::zm_globals_ctor_pcre(pc::pcre_globals.as_ptr());
        let result = pc::zm_startup_pcre(0, PCRE_MODULE_NUMBER);
        assert_eq!(result, pc::SUCCESS);
    });
    // Round 46: pcre symbols run here, right after the pcre
    // MINIT above (see there) and after the date symbols —
    // keeping the constant order date, pcre, sqlite3, hash.
    if !fast_request {
    pc::register_php_pcre_symbols(PCRE_MODULE_NUMBER);
    }
    // Round 46: moved here (after the date/pcre symbols) — C's
    // sorted order has sqlite3 right after pcre; it used to run
    // after pdo_sqlite. (No table dependency: the MINIT only
    // registers classes + constants.)
    // Round 36: sqlite3 MINIT, per request (it
    // registers the SQLite3/SQLite3Stmt/SQLite3Result/SQLite3Exception
    // classes, the SQLITE3_* constants and the sqlite3.* ini entries).
    // The module has no function table (methods are class methods).
    // current_module is the sqlite3 entry.
    set_current_module(std::mem::transmute(sq::sqlite3_module_entry.as_ptr()));
    let result = if fast_request { sq::SUCCESS } else { sq::zm_startup_sqlite3(0, SQLITE3_MODULE_NUMBER) };
    assert_eq!(result, sq::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 488: zlib MINIT + RINIT, per request (registers the
    // compress.zlib wrapper, zlib.* filter factory, ob_gzhandler
    // alias/conflicts, InflateContext/DeflateContext classes and
    // the 27 ZLIB_*/FORCE_* constants; constants order in the
    // oracle is date, pcre, sqlite3, zlib, hash). INI entries are
    // registered Once in INI_INIT (stripped from the MINIT).
    set_current_module(std::mem::transmute(zb::php_zlib_module_entry.as_ptr()));
    let result = if fast_request { zb::SUCCESS } else { zb::zm_startup_zlib(0, ZLIB_MODULE_NUMBER) };
    assert_eq!(result, zb::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 529: bcmath MINIT, per request, between zlib and
    // calendar (probed oracle classes ...,DeflateContext,
    // BcMath\\Number, CurlHandle; no module constants, so no
    // bcmath constant category). Registers BcMath\\Number
    // (final readonly, Stringable, virtual value/scale props,
    // operator handlers); ini table Once in INI_INIT (stripped
    // from the MINIT); no RINIT/RSHUTDOWN in the C module
    // entry, MSHUTDOWN (unregister ini) never called like
    // gd/curl. GINIT Once in INI_INIT (persistent _zero_ etc.).
    set_current_module(std::mem::transmute(bcmath::bcmath_module_entry.as_ptr()));
    let result = if fast_request { bcmath::SUCCESS } else { bcmath::zm_startup_bcmath(0, BCMATH_MODULE_NUMBER) };
    assert_eq!(result, bcmath::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 543: bz2 MINIT, per request, between bcmath and
    // calendar (probed oracle stream_get_filters: zlib.*,
    // bzip2.*,convert.iconv.*,...; wrappers compress.zlib,
    // compress.bzip2,php,... — the wrapper is hand-registered
    // above like compress.zlib, so this MINIT's wrapper
    // registration is a duplicate and its filter factory
    // lands second). No classes/constants/ini/globals, no
    // RINIT/RSHUTDOWN in the C module entry, MSHUTDOWN
    // (unregister wrapper/factory) never called like gd/curl.
    set_current_module(std::mem::transmute(bz2::bz2_module_entry.as_ptr()));
    let result = if fast_request { bz2::SUCCESS } else { bz2::zm_startup_bz2(0, BZ2_MODULE_NUMBER) };
    assert_eq!(result, bz2::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 527: calendar MINIT, per request, between zlib and
    // curl (probed oracle constant categories ...,zlib,calendar,
    // curl,...). Registers the 21 CAL_* constants; no classes,
    // no ini entries, no RINIT/RSHUTDOWN/MSHUTDOWN in the C
    // module entry.
    set_current_module(std::mem::transmute(cal::calendar_module_entry.as_ptr()));
    let result = if fast_request { cal::SUCCESS } else { cal::zm_startup_calendar(0, CALENDAR_MODULE_NUMBER) };
    assert_eq!(result, cal::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 497: curl MINIT, per request, right after the zlib
    // MINIT and before hash (probed oracle: constants categories
    // ..., zlib, curl, hash, ...; CurlHandle/CurlMultiHandle/
    // CurlShareHandle/CurlSharePersistentHandle/CURLFile/
    // CURLStringFile after DeflateContext, before HashContext).
    // Registers the 679 constants + 6 classes and calls
    // curl_global_init (idempotent in libcurl 8.5, verified);
    // no RINIT/RSHUTDOWN in the C module entry, MSHUTDOWN
    // (curl_global_cleanup) never called like sockets/session;
    // ini table registered Once in INI_INIT (stripped).
    set_current_module(std::mem::transmute(cu::curl_module_entry.as_ptr()));
    let result = if fast_request { cu::SUCCESS } else { cu::zm_startup_curl(0, CURL_MODULE_NUMBER) };
    assert_eq!(result, cu::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 534: dba MINIT, per request, between curl and
    // uri (probed oracle classes ...,CURLStringFile,
    // Dba\\Connection,Uri\\Rfc3986\\Uri,...; constant
    // categories ...,curl,dba:2,json,...). Registers
    // Dba\\Connection + 2 DBA_LMDB_* constants + the
    // persistent-connection list destructor; ini table
    // registered Once in INI_INIT (stripped), GINIT Once
    // there too; no RINIT/RSHUTDOWN in the C module entry,
    // MSHUTDOWN (unregister ini) never called like curl.
    set_current_module(std::mem::transmute(dba::dba_module_entry.as_ptr()));
    let result = if fast_request { dba::SUCCESS } else { dba::zm_startup_dba(0, DBA_MODULE_NUMBER) };
    assert_eq!(result, dba::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 499: MINIT order re-sorted by adding dom (probed
    // classes/constants: curl, uri, json, hash, SPL, mbstring,
    // session, standard, ...). Blocks below moved as units.
    // Round 46: moved here (after the mbstring symbols) — C's
    // sorted order has uri after mbstring; it used to run right
    // after the json MINIT.
    // Round 11: uri MINIT (ext/uri/php_uri.c) — registers the Uri
    // classes and the three URI parsers (rfc3986, whatwg,
    // php_parse_url) into the `uri_parsers` hash. The http/ftp
    // wrappers need it: `php_stream_get_uri_parser`
    // (main/streams.c) calls `php_uri_get_parser(NULL)` on every
    // URL open, and without the MINIT that is a gen-shim abort.
    // Needs zend_ce_exception.get() / zend_ce_error.get() (registered above)
    // and EG(current_module) (set above). The whatwg RINIT is not
    // called — it only initialises per-request whatwg state, and
    // the stream stack uses the php_parse_url parser. Round 16:
    // current_module is the uri entry for this MINIT.
    set_current_module(std::mem::transmute(uri::uri_module_entry.as_ptr()));
    let result = if fast_request { uri::SUCCESS } else { uri::zm_startup_uri(0, URI_MODULE_NUMBER) };
    assert_eq!(result, uri::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 46: moved here (after the hash symbols) — C's sorted
    // MINIT order has json after hash; it used to run right after
    // the opcache table, before the date/hash/pcre tables.
    // Round 9: json MINIT — JsonSerializable/JsonException classes
    // + JSON_* constants. Needs zend_ce_exception.get() (registered above).
    // Round 19: current_module here is the opcache entry from the
    // table above, NOT json (the old comment claimed otherwise) —
    // the two classes used to register under "Zend OPcache". Set
    // the json entry first, and pass its module number so the JSON_*
    // constants attribute to json. Restored to standard after.
    set_current_module(std::mem::transmute(js::json_module_entry.as_ptr()));
    if !fast_request {
    js::zm_startup_json(0, JSON_MODULE_NUMBER);
    }
    set_current_module(standard_module_entry());
    // Round 540: enchant MINIT, per request, between json and
    // SPL (probed oracle classes ...,JsonException,
    // EnchantBroker,EnchantDictionary,LogicException,...;
    // constant categories ...,json,enchant,mbstring,...).
    // Registers EnchantBroker + EnchantDictionary (final, no
    // methods, object handlers with free_obj) + 3 constants;
    // no GINIT, no ini, no RINIT/RSHUTDOWN/MSHUTDOWN in the C
    // module entry.
    set_current_module(std::mem::transmute(enchant::enchant_module_entry.as_ptr()));
    let result = if fast_request { enchant::SUCCESS } else { enchant::zm_startup_enchant(0, ENCHANT_MODULE_NUMBER) };
    assert_eq!(result, enchant::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 527: SPL sub-MINITs + mbstring MINIT/symbols moved
    // here, after json and before fileinfo (the exif re-sort;
    // probed oracle classes JsonException, LogicException..
    // MultipleIterator, finfo; constant categories ...,json,
    // mbstring,fileinfo,...). The block below is the round-14/46
    // code moved as a unit; SPL needs php_json_serializable_ce.get()
    // from the json MINIT above, which still precedes it.
    // Round 14: ext/spl (php_spl.c) — the 8 sub-MINITs (the table
    // runs in phase 1 above), each registering its classes — per request like
    // the date/hash/random classes (the class table is rebuilt
    // per request; the handler-struct memcpy/offset/free_obj
    // setup inside each MINIT is idempotent). C order from
    // zm_startup_spl: exceptions, iterators, array, directory,
    // dllist, heap, fixedarray, observer. They need
    // EG(current_module) (set above), zend_ce_exception.get() /
    // zend_ce_iterator.get() / zend_ce_aggregate.get() / zend_ce_arrayaccess.get() /
    // zend_ce_serializable.get() / zend_ce_countable.get() / zend_ce_stringable.get()
    // (all from the default-classes sequence above) and
    // php_json_serializable_ce.get() (from the json MINIT above —
    // SplFixedArray's parent list needs it). The top-level
    // zm_startup_spl is NOT called (it would only re-run the
    // sub-MINITs above); its one other job, `zend_autoload = spl_perform_autoload`, is done directly below so `new
    // UndefinedClass` dispatches to the SPL autoloader (the two
    // `zend_string`/`zend_class_entry` types are layout-identical
    // but distinct per TU, so the fn pointer is transmuted).
    // Round 16: current_module is the spl entry for the
    // sub-MINITs — set explicitly below (round 47: the table
    // that used to set it moved to phase 1 above).
    set_current_module(std::mem::transmute(spl::spl_module_entry.as_ptr()));
    let result = if fast_request { se::SUCCESS } else { se::zm_startup_spl_exceptions(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, se::SUCCESS);
    let result = if fast_request { si::SUCCESS } else { si::zm_startup_spl_iterators(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, si::SUCCESS);
    let result = if fast_request { sa::SUCCESS } else { sa::zm_startup_spl_array(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, sa::SUCCESS);
    let result = if fast_request { sd::SUCCESS } else { sd::zm_startup_spl_directory(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, sd::SUCCESS);
    let result = if fast_request { sdl::SUCCESS } else { sdl::zm_startup_spl_dllist(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, sdl::SUCCESS);
    let result = if fast_request { sh::SUCCESS } else { sh::zm_startup_spl_heap(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, sh::SUCCESS);
    let result = if fast_request { sfa::SUCCESS } else { sfa::zm_startup_spl_fixedarray(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, sfa::SUCCESS);
    let result = if fast_request { so::SUCCESS } else { so::zm_startup_spl_observer(0, SPL_MODULE_NUMBER) };
    assert_eq!(result, so::SUCCESS);
    set_current_module(standard_module_entry());
    // (fn item is zero-sized — coerce to a fn pointer first.)
    let spl_autoload: unsafe fn(
        *mut spl::_zend_string,
        *mut spl::_zend_string,
    ) -> *mut spl::_zend_class_entry = spl::spl_perform_autoload;
    ea::zend_autoload.set(std::mem::transmute(Some(spl_autoload)));
    // Round 516: SPL RINIT (`zm_activate_spl`, ext/spl/php_spl.c:
    // spl_autoload_extensions/functions = NULL) — the harness
    // never ran it, and request_tail never ran the matching
    // RSHUTDOWN either, so the autoload stack leaked across
    // requests in a long-lived process. Under -S every served
    // request that included Composer's autoloader prepended a
    // fresh loader on top of the previous requests' stale ones
    // (their callable objects/class entries belong to dead
    // requests); once a later request autoloaded a class the
    // earlier ones had not, spl_perform_autoload walked into a
    // stale entry and the server segfaulted in
    // zend_is_callable_at_frame via spl_autoload_unregister
    // (Symfony HttpFoundation session fixtures: empty_destroys
    // then invalid_regenerate; HttpClient test server dying
    // after ~63 tests). C clears the stack at every request
    // boundary: RINIT here, RSHUTDOWN in request_tail with the
    // other deactivates.
    let result = spl::zm_activate_spl(0, SPL_MODULE_NUMBER);
    assert_eq!(result, spl::SUCCESS);
    // Round 46: mbstring MINIT moved here (right after the json
    // MINIT) — the mbstring symbols below need it:
    // register_mbstring_symbols registers MB_ONIGURUMA_VERSION
    // from `php_mb_oniguruma_version.get()`, which is all zeros until
    // zm_startup_mb_regex (called by this MINIT) runs onig_init()
    // + snprintf with the onig version ("6.9.9"). Running the
    // symbols before the MINIT registered it as "" (the --re
    // mbstring diff in the R46 probe battery). The MINIT needs
    // no function table (sapi_register_treat_data/post_entries,
    // zm_startup_mb_regex, zend_multibyte_set_functions only).
    // The RINIT stays with the table below; this also matches
    // C's sorted MINIT order (json, mbstring, uri).
    static MBSTRING_INIT: Once = Once::new();
    MBSTRING_INIT.call_once(|| {
        let result = mb::zm_startup_mbstring(0, MBSTRING_MODULE_NUMBER);
        assert_eq!(result, mb::SUCCESS);
    });
    // Round 46: mbstring symbols moved here — C's sorted order
    // has mbstring after json; they run right after the mbstring
    // MINIT above (see there: MB_ONIGURUMA_VERSION needs it).
    // The mbstring table + RINIT stay below.
    if !fast_request {
    mb::register_mbstring_symbols(MBSTRING_MODULE_NUMBER);
    }
    // Round 535: ffi MINIT, per request, between SPL/mbstring
    // and fileinfo (probed oracle classes ...,MultipleIterator,
    // FFI\\Exception,FFI\\ParserException,FFI,FFI\\CData,
    // FFI\\CType,finfo,...; no module constants/functions).
    // Registers the 5 classes + handler structs, copies the
    // non-static new/cast/type method entries, sets is_cli and
    // runs ffi.preload (Once-guarded in the translation; C
    // MINIT runs once). Like xmlreader, MINIT chains
    // zend_post_startup_cb.get() to ffi_fixup_temporaries; save/
    // restore around MINIT so per-request re-chaining cannot
    // make prev point at the fixup itself (the fixup only
    // re-copies run_time_cache map pointers the MINIT memcpy
    // already copied, plus observer temporaries). ini table
    // registered Once in INI_INIT (stripped), GINIT Once there
    // too; RSHUTDOWN (destroys callbacks/weak_types hashes)
    // runs in request_tail; no MSHUTDOWN in the C entry.
    let saved_post_startup_cb = crate::zend::zend_post_startup_cb.get();
    set_current_module(std::mem::transmute(ffi::ffi_module_entry.as_ptr()));
    let result = if fast_request { ffi::SUCCESS } else { ffi::zm_startup_ffi(0, FFI_MODULE_NUMBER) };
    assert_eq!(result, ffi::SUCCESS);
    crate::zend::zend_post_startup_cb.set(saved_post_startup_cb);
    set_current_module(standard_module_entry());
    // Round 514: fileinfo MINIT (zm_startup_finfo), per request,
    // between json and filter (probed oracle: finfo class after
    // JsonException, before Filter\\FilterException; constant
    // categories ...,json,fileinfo,filter,...). Registers the
    // finfo class (create_object/free_obj handlers, clone_obj
    // NULL) and the 11 FILEINFO_* constants; no ini entries, no
    // GINIT/RINIT/RSHUTDOWN/MSHUTDOWN in the C module entry
    // (MINIT + MINFO only). Depends on pcre (convert_libmagic_
    // pattern builds PCRE2 patterns for libmagic regex matches).
    set_current_module(std::mem::transmute(finfo::fileinfo_module_entry.as_ptr()));
    let result = if fast_request { finfo::SUCCESS } else { finfo::zm_startup_finfo(0, FILEINFO_MODULE_NUMBER) };
    assert_eq!(result, finfo::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 508: filter MINIT, per request, right after the json
    // MINIT and before gd (probed oracle: Filter\\FilterException
    // + Filter\\FilterFailedException after JsonException, before
    // GdImage; filter constants category after json, before gd).
    // Registers 56 constants + the two classes and installs
    // php_sapi_filter via sapi_register_input_filter (overrides
    // the default input filter registered Once at startup; the
    // guard in the shim only rejects mid-execution calls).
    // Globals ctor + ini table are Once in INI_INIT (stripped
    // from the MINIT); RSHUTDOWN (dtors the raw input arrays)
    // runs in request_tail; MSHUTDOWN (unregister ini) never
    // called like gd/curl/session.
    set_current_module(std::mem::transmute(filt::filter_module_entry.as_ptr()));
    let result = if fast_request { filt::SUCCESS } else { filt::zm_startup_filter(0, FILTER_MODULE_NUMBER) };
    assert_eq!(result, filt::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 533: ftp MINIT, per request, between filter and
    // gd (probed oracle classes ...,Filter\FilterFailedException,
    // FTP\Connection,GdImage,...; constant categories
    // ...,filter,ftp:11,gd,...). Registers FTP\Connection
    // (create_object/get_constructor/free_obj handlers,
    // clone_obj NULL) + 11 constants; no ini/GINIT/RINIT/
    // RSHUTDOWN/MSHUTDOWN in the C module entry. The ftp://
    // and ftps:// stream wrappers are standard's
    // (ftp_fopen_wrapper.c), already registered.
    set_current_module(std::mem::transmute(ftp::php_ftp_module_entry.as_ptr()));
    let result = if fast_request { ftp::SUCCESS } else { ftp::zm_startup_ftp(0, FTP_MODULE_NUMBER) };
    assert_eq!(result, ftp::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 504: gd MINIT, per request, right after the json
    // MINIT and before hash (probed oracle: GdImage/GdFont after
    // JsonException, before HashContext; gd constants category
    // after json, before hash). Registers the two classes + 89
    // constants and installs php_gd_error_method via
    // gdSetErrorMethod (idempotent); ini table registered Once
    // in INI_INIT (stripped from the MINIT); no GINIT/RINIT in
    // the C module entry, RSHUTDOWN (gdFontCacheShutdown) runs
    // in request_tail, MSHUTDOWN (unregister ini) never called
    // like curl/session.
    set_current_module(std::mem::transmute(gd::gd_module_entry.as_ptr()));
    let result = if fast_request { gd::SUCCESS } else { gd::zm_startup_gd(0, GD_MODULE_NUMBER) };
    assert_eq!(result, gd::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 513: gmp MINIT (zm_startup_gmp), per request,
    // between gd and hash (probed oracle: classes
    // ...,GdFont,GMP,HashContext,...; constant categories
    // ...,gd,gmp,hash,...). Registers the GMP class
    // (create_object/serialize/unserialize + object handlers)
    // and the 9 GMP_* constants; no ini entries, no
    // RINIT/MSHUTDOWN in the C module entry, RSHUTDOWN
    // (zm_deactivate_gmp, clears the rand state) runs in
    // request_tail, GINIT Once in INI_INIT above.
    set_current_module(std::mem::transmute(gmp::gmp_module_entry.as_ptr()));
    let result = if fast_request { gmp::SUCCESS } else { gmp::zm_startup_gmp(0, GMP_MODULE_NUMBER) };
    assert_eq!(result, gmp::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 46: moved here (after the sqlite3 MINIT) — C's
    // sorted order has hash after sqlite3; it used to run right
    // after the date classes. (No table dependency: the class
    // registration needs only EG(current_module), set below.)
    // Round 14: HashContext (`hash_register_classes`, ext/hash/
    // hash.c) — same spot as the date classes above: it needs
    // EG(current_module) (set above). Per request like the date
    // classes (the class table is rebuilt per request); the
    // hashtable + algo registration lives in the Once-guarded
    // zm_startup_hash below. Round 16: current_module is the hash
    // entry for this call.
    set_current_module(std::mem::transmute(hh::hash_module_entry.as_ptr()));
    if !fast_request {
    hh::hash_register_classes();
    }
    set_current_module(standard_module_entry());
    // Round 14: ext/hash (hash.c) `ext_functions` table (15
    // entries) + the hash MINIT + HASH_HMAC constant. The MINIT
    // (`zm_startup_hash`) inits the algo hashtable and registers
    // the algos — Once-only (re-adding would fail the duplicate
    // hash add). The HASH_HMAC constant is registered per request
    // below (same round-12 password lesson: the constants table
    // is rebuilt per request). `register_hash_symbols` also adds
    // SensitiveParameter attributes to hash_hmac/hash_hmac_file/
    // hash_init/hash_pbkdf2/hash_equals/hash_hkdf, so it must run
    // AFTER the table registration (phase 1 above) (the lookups would find
    // NULL and the attribute call would segfault). Round 16:
    // current_module is the hash entry for the table (phase 1 above) + symbols.
    // Round 47: set the hash entry before the MINIT — zm_startup_hash
    // calls hash_register_classes() again internally (Once), and the
    // class attributes to EG(current_module); in round 46 the table
    // block just above set it, now the table is in phase 1.
    set_current_module(std::mem::transmute(hh::hash_module_entry.as_ptr()));
    static HASH_INIT: Once = Once::new();
    HASH_INIT.call_once(|| {
        let result = hh::zm_startup_hash(0, HASH_MODULE_NUMBER);
        assert_eq!(result, hh::SUCCESS);
    });
    if !fast_request {
    hh::register_hash_symbols(HASH_MODULE_NUMBER);
    }
    set_current_module(standard_module_entry());
    // Round 511: iconv MINIT (zm_startup_miconv), per request,
    // right after the hash symbols and before pcre (probed
    // oracle: constant categories ...,gd,hash,iconv,mbstring,
    // ...; stream filters zlib.*,convert.iconv.*,string.* —
    // the zlib MINIT ran above and the standard-filters MINIT
    // runs below, so the convert.iconv.* factory lands between
    // them; no classes, so class order is unchanged).
    // Registers the 4 ICONV_* constants, the convert.iconv.*
    // stream filter factory and the ob_iconv_handler output
    // handler alias/conflict (re-registered per request like
    // zlib's ob_gzhandler; the filters hash is re-inited per
    // request above). GINIT + ini table are Once in INI_INIT
    // (stripped from the MINIT); no RINIT/RSHUTDOWN in the C
    // module entry, MSHUTDOWN (unregister factory/ini) never
    // called like gd/curl/session.
    set_current_module(std::mem::transmute(icv::iconv_module_entry.as_ptr()));
    let result = if fast_request { icv::SUCCESS } else { icv::zm_startup_miconv(0, ICONV_MODULE_NUMBER) };
    assert_eq!(result, icv::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 518: intl MINIT (zm_startup_intl), per request, right
    // after the iconv MINIT (probed oracle: constant categories
    // ...,iconv,intl,mbstring,...; classes Normalizer +
    // IntlException in stage 1, the other 20 classes absent —
    // see NOTES R518). Registers the 170 constants (27 php_intl
    // + 2 ULOC + 141 U_*), Normalizer and IntlException, and
    // inits the global error. GINIT + ini table are Once in
    // INI_INIT (stripped from the MINIT); RSHUTDOWN
    // (zm_deactivate_intl, resets the global error) runs in
    // request_tail; MSHUTDOWN never called like gd/curl/session.
    set_current_module(std::mem::transmute(intl::intl_module_entry.as_ptr()));
    let result = if fast_request { intl::SUCCESS } else { intl::zm_startup_intl(0, INTL_MODULE_NUMBER) };
    assert_eq!(result, intl::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 14: ext/pcre (php_pcre.c) `ext_functions` table (11
    // entries: preg_match/preg_match_all/preg_replace/
    // preg_replace_callback/preg_replace_callback_array/preg_filter/
    // preg_split/preg_quote/preg_grep/preg_last_error/
    // preg_last_error_msg) + the pcre MINIT + the per-request
    // RINIT. The PREG_* constants moved up to the early region in
    // round 46 (C's sorted order has pcre after date); only the
    // MINIT + RINIT run here (the table is in phase 1 above). The GINIT (`zm_globals_ctor_pcre`)
    // inits the persistent pattern cache + the pcre2 contexts
    // (gctx/cctx/mctx/jit_stack/mdata) — Once-only, and it must
    // run BEFORE the MINIT (the MINIT reads (*pcre_globals.as_ptr()).jit).
    // The MINIT (`zm_startup_pcre`) registers the three pcre ini
    // entries (backtrack_limit/recursion_limit/jit — the ini
    // system is up since zend_ini_startup above) + sets
    // php_pcre_version.get() — Once-only. `zm_activate_pcre` (RINIT)
    // creates the per-request
    // gctx_zmm with the Zend MM allocators — per request; the
    // matching `zm_deactivate_pcre` runs at the end of run_script
    // (it frees gctx_zmm + the cached subpats tables, which are
    // rebuilt lazily on next use). Round 16: current_module is the
    // pcre entry for the table (phase 1 above).
    let result = pc::zm_activate_pcre(0, 0);
    assert_eq!(result, pc::SUCCESS);
    // Round 14: ext/random (random.c) `ext_functions` table (9
    // entries: lcg_value/mt_srand/srand/rand/mt_rand/mt_getrandmax/
    // getrandmax/random_bytes/random_int) + the Random classes +
    // MT_RAND_* constants + the per-request RINIT. The classes
    // (`random_register_classes`, extracted from zm_startup_random
    // by fixup-ext_random.py) register Random\Engine (+ its
    // CryptoSafeEngine parent), RandomError/BrokenRandomEngineError/
    // RandomException, the four engines (Mt19937/PcgOneseq128XslRr64/
    // Xoshiro256StarStar/Secure), Randomizer and IntervalBoundary —
    // per request like the date/hash classes (the class table is
    // rebuilt per request; the handler-struct setup inside is
    // idempotent). They need EG(current_module) (set above) and
    // zend_ce_exception.get()/zend_ce_error.get() (registered above). The
    // classes + MT_RAND_MT19937/MT_RAND_PHP constants + RINIT
    // moved to after pdo_sqlite in round 46 (C's sorted order
    // has random after pdo_sqlite); the table runs in phase 1 above
    // (insertion order).
    // `zm_activate_random` (RINIT) resets combined_lcg_seeded /
    // mt19937_seeded — per request. No GINIT call is needed: it
    // only clears fallback_seed_state.initialized, which the
    // zero-initialized Rust static already has. The full
    // zm_startup_random is NOT called (it would only re-run the
    // class registration above). Round 16: current_module is the
    // random entry for the table (phase 1 above) + classes.
    // Round 489: session MINIT, per request, right after SPL
    // (C's sorted order: SPL, session, standard — probed via
    // get_loaded_extensions / get_defined_constants categories).
    // Registers the _SESSION auto-global, the SessionHandler*
    // interfaces/class and the PHP_SESSION_* constants; ini
    // registration is stripped (table registered Once above).
    // Round 497: session MINIT chains the rfc1867 upload-progress
    // callback (session.c:3057-3058: orig = php_rfc1867_callback.get();
    // php_rfc1867_callback = php_session_rfc1867_callback). C runs
    // MINIT once; here it re-runs per request, so from the second
    // request on orig pointed at the session callback itself and
    // any multipart POST recursed until stack overflow (found via
    // ext/curl's local test server receiving multipart uploads;
    // gdb showed php_session_rfc1867_callback self-recursion).
    // Save the pre-session callback on first MINIT and restore it
    // before every later MINIT so the chain is rebuilt from the
    // same original (NULL) each request — the xmlreader
    // post-startup save/restore pattern (round 494).
    static SESSION_RFC1867_ORIG: std::sync::atomic::AtomicUsize =
        std::sync::atomic::AtomicUsize::new(0);
    static SESSION_RFC1867_SAVED: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    if !fast_request && SESSION_RFC1867_SAVED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        crate::main_rfc1867::php_rfc1867_callback.set(std::mem::transmute(
            SESSION_RFC1867_ORIG.load(std::sync::atomic::Ordering::SeqCst),
        ));
    } else if !fast_request {
        SESSION_RFC1867_ORIG.store(
            std::mem::transmute(crate::main_rfc1867::php_rfc1867_callback.get()),
            std::sync::atomic::Ordering::SeqCst,
        );
    }
    set_current_module(std::mem::transmute(sess::session_module_entry.as_ptr()));
    let result = if fast_request { sess::SUCCESS } else { sess::zm_startup_session(0, SESSION_MODULE_NUMBER) };
    assert_eq!(result, sess::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 528: ldap MINIT, per request, between session and
    // standard (probed oracle classes ...,SessionHandler,
    // LDAP\\Connection/Result/ResultEntry, __PHP_Incomplete_Class;
    // constant categories ...,session,ldap,standard,...).
    // Registers the 3 classes + 96 constants; ini table Once in
    // INI_INIT (stripped from the MINIT); RINIT
    // (zm_activate_ldap: tls_newctx = true) runs with the other
    // RINITs below; no RSHUTDOWN in the C module entry,
    // MSHUTDOWN (unregister ini) never called like gd/curl.
    // type = MODULE_PERSISTENT: the MINIT stores it into
    // (*ldap_module_entry.as_ptr()).type, which --re prints as <persistent>.
    set_current_module(std::mem::transmute(ldap::ldap_module_entry.as_ptr()));
    let result = if fast_request { ldap::SUCCESS } else { ldap::zm_startup_ldap(crate::zend::MODULE_PERSISTENT, LDAP_MODULE_NUMBER) };
    assert_eq!(result, ldap::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 46: moved here (right after SPL) — C's sorted MINIT
    // order has standard after mbstring and before PDO; it used
    // to run after mbstring at the end of the module
    // registrations, which put the standard constants last in
    // getConstants and the standard classes last in
    // get_declared_classes.
    // Round 12: the standard extension's constants
    // (`register_basic_functions_symbols`, basic_functions.c
    // MINIT's generated registration — 269 constants: DNS_*,
    // CRYPT_*, ...). Per request, same pattern as the date
    // symbols above: the harness rebuilds the constants table
    // every request (`zend_startup_constants` per request), so
    // there is no duplicate-name failure. This is what makes
    // `DNS_A` visible to scripts (dns_get_record's `DNS_A`
    // argument threw an undefined-constant Error before this —
    // the request bailed out with empty output). It also closes
    // the round-11 CRYPT_* MINIT gap (those constants were
    // translated but never registered).
    if !fast_request {
    bf::register_basic_functions_symbols(STANDARD_MODULE_NUMBER);
    }
    // Round 13: the file symbols (`register_file_symbols`,
    // file.c `zm_startup_file`) — SEEK_SET/SEEK_CUR/SEEK_END,
    // LOCK_SH/LOCK_EX/LOCK_UN/LOCK_NB, STREAM_NOTIFY_* (19
    // constants, no overlap with the 269 above). Per request
    // like the basic symbols. The full zm_startup_file cannot
    // run (it would re-register the file ini entries, already
    // wired via zend_ini_startup in round 12, and
    // file_globals_ctor would reset def_chunk_size, which the
    // harness sets to 8192), so only the symbols are called
    // here. Without these, `flock($f, LOCK_EX)` throws an
    // undefined-constant Error and the request bails out with
    // truncated output (bisected 2026-12-02: the flock code
    // itself was fine).
    // Round 45: this used to run after the dir/user-streams
    // MINITs below, but C's MINIT order is file before dir
    // (BASIC_MINIT_SUBMODULE(file) is 2nd, dir is much later),
    // so it moves up here — otherwise SEEK_*/FILE_* land after
    // GLOB_*/STREAM_* in `--re standard`.
    if !fast_request {
    ef::register_file_symbols(STANDARD_MODULE_NUMBER);
    }
    // Round 46: moved into the standard unit, before the filters
    // MINITs — C's zm_startup_basic registers these classes here
    // (basic_functions.c:297-302); they used to run up with the
    // default-classes sequence, which put them before the date
    // classes in get_declared_classes. current_module is standard
    // here (set below); the class registrations need it.
    set_current_module(standard_module_entry());
    // Round 13: __PHP_Incomplete_Class
    // (`register_class___PHP_Incomplete_Class`,
    // ext/standard/basic_functions.c `zm_startup_basic`) + its
    // object handlers (`php_register_incomplete_class_handlers`,
    // ext/standard/incomplete_class.c). Same zm_startup_basic
    // reason as AssertionError below: the full basic MINIT
    // cannot run, so the class is registered directly here.
    // (register_class___PHP_Incomplete_Class made pub in
    // fixup-ext_standard_basic_functions.py step 7.) The result
    // is stored in the module's own `php_ce_incomplete_class.get()`
    // static (incomplete_class.c defines it for real; var.c and
    // basic_functions.c only declare it extern) and the handlers
    // fill is idempotent, so it runs per request like the other
    // registrars here. Without the class, unserialize() of an
    // unknown class has nowhere to put the data; without the
    // handlers, reading its properties fails.
    // Round 45: this runs BEFORE AssertionError, matching C's
    // `zm_startup_basic` order (incomplete class, then
    // AssertionError, then RoundingMode) — it used to run after
    // AssertionError, which put it second in `--re standard`.
    if !fast_request {
    ic::php_ce_incomplete_class.set(std::mem::transmute(bf::register_class___PHP_Incomplete_Class()));
    }
    if !fast_request {
    ic::php_register_incomplete_class_handlers();
    }
    // Round 13: AssertionError (`register_class_AssertionError`,
    // ext/standard/basic_functions.c `zm_startup_basic`) — the
    // harness cannot run the full basic MINIT (it also
    // re-registers the basic constants, which the harness
    // already registers per request below — a second call
    // would duplicate every constant), so the class is
    // registered directly here, right after the default-classes
    // sequence that provides its parent (*zend_ce_error.as_ptr()). Without
    // it `catch (AssertionError $e)` never matches and
    // assert(false) is an uncaught fatal.
    // (register_class_AssertionError made pub in
    // fixup-ext_standard_basic_functions.py step 6.) The
    // `zend_class_entry` types are layout-identical but distinct
    // per TU, so the parent pointer is transmuted — the same
    // pattern as the `ext_functions` tables below. The return
    // value MUST be stored in `assertion_error_ce.get()` — the
    // definition lives in the assert module itself (already
    // pub; the basic_functions.rs copy is only an extern decl)
    // — zif_assert throws with that static, and
    // zm_startup_basic is the C code that normally assigns it.
    // The harness never runs the full basic MINIT, so this
    // assignment is the harness's job. (First attempt without
    // the assignment still printed nothing after bool(true):
    // the throw used a NULL ce.)
    if !fast_request {
    ast::assertion_error_ce.set(std::mem::transmute(bf::register_class_AssertionError(
            std::mem::transmute(ex::zend_ce_error.get()),
        )));
    }
    // Round 17: RoundingMode enum (`register_class_RoundingMode`,
    // ext/standard/basic_functions.c `zm_startup_basic`) — same
    // spot as AssertionError above: the full basic MINIT cannot
    // run, so the class is registered directly here. The result is
    // stored in the math module's own `rounding_mode_ce.get()` static
    // (math.c defines it for real; basic_functions.c only declares
    // it extern) — zif_round reads it to validate the mode
    // argument, and `RoundingMode::PositiveInfinity` is how
    // round() spells its modes since PHP 8.4. Without it every
    // use is a class-not-found Error.
    // (register_class_RoundingMode made pub in
    // ext_standard_basic_functions.rs, round 17.)
    if !fast_request {
    em::rounding_mode_ce.set(std::mem::transmute(bf::register_class_RoundingMode()));
    }
    // Round 13 (moved in round 45): standard-filters +
    // user-filters MINITs (ext/standard/filters.c,
    // user_filters.c). They MUST run AFTER a current_module
    // assignment, not up with the stream-wrappers init:
    // `zm_startup_user_filters` registers the php_user_filter /
    // StreamBucket classes, and `do_register_internal_class`
    // derefs EG(current_module)->type (to decide whether the
    // lowercase name is persistent) — with it NULL the first
    // request segfaults on NULL+0x8c inside
    // `zend_register_functions` before any method is processed
    // (bisected 2026-12-02: the crash was in
    // `register_class_php_user_filter`, not in the property
    // declarations or `zend_empty_string.get()`).
    // PER REQUEST, not Once: php_init_stream_wrappers re-inits
    // the filters hash every request, so the standard-filter
    // factories must be re-registered each time; the dtors
    // table is likewise re-init'd per request, so the bucket /
    // brigade destructor ids must be re-registered too. The
    // class re-registration is tolerated like the date classes,
    // and the PSFS_* constants belong per request (the
    // constants table is rebuilt per request — the round-12
    // password lesson).
    // Round 45: they used to run at the top of request_startup
    // (right after the first set_current_module), which put
    // PSFS_* first in `--re standard`; C runs them after the
    // file submodule, so they move here.
    let result = if fast_request { sf::SUCCESS } else { sf::zm_startup_standard_filters(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(result, sf::SUCCESS);
    let result = if fast_request { uf::SUCCESS } else { uf::zm_startup_user_filters(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(result, uf::SUCCESS);
    // Round 12 (fix): the PASSWORD_* constants
    // (PASSWORD_BCRYPT/PASSWORD_DEFAULT/...), per request like
    // the date/basic symbols above. They used to be registered
    // only by the Once-guarded zm_startup_password, so they
    // vanished after the first request (fresh constants table
    // per request) and the password e2e failed with empty output
    // in the full suite while passing alone.
    if !fast_request {
    pw::register_password_symbols(STANDARD_MODULE_NUMBER);
    }
    // Round 16: the dir symbols (GLOB_*/SCANDIR_* via zm_startup_dir,
    // which also registers the Directory class — per request like the
    // date classes) + the userspace stream symbols (STREAM_* via
    // zm_startup_user_streams). The harness never ran any of these,
    // so .phpt tests using PHP_EOL/PHP_INT_MAX/PHP_VERSION failed
    // with "Undefined constant". Per request like the basic/file
    // symbols (the constants table is rebuilt per request).
    // (The main constants moved up before PHP_INIT_CONFIG in round
    // 30 — C registers them before php_init_config, so -d pairs see
    // them; see there. PHP_CLI_PROCESS_TITLE is NOT registered here
    // anymore — round 39 moved it to run_script_inner, after the
    // -d loop: C registers it in do_cli AFTER php_request_startup
    // (sapi/cli/php_cli.c:939), so -d parsing must not see it, and
    // the -S server never registers it at all.)
    // Round 45: these used to run right after
    // `register_basic_functions_symbols`, which put
    // DIRECTORY_SEPARATOR/GLOB_*/SCANDIR_*/STREAM_* in the middle
    // of `--re standard`; C runs the dir submodule after password
    // and user_streams last, so they move here.
    let result = if fast_request { dr::SUCCESS } else { dr::zm_startup_dir(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(result, dr::SUCCESS);
    let result = if fast_request { mus::SUCCESS } else { mus::zm_startup_user_streams(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(result, mus::SUCCESS);
    // Round 527: libxml MINIT moved here, after standard and
    // before mysqlnd (the exif re-sort; probed oracle classes
    // ...,standard classes, LibXMLError, mysqli_sql_exception,..;
    // constant categories ...,standard,libxml,mysqli,...).
    // Round 491: libxml MINIT, per request (deps: standard
    // Required). Registers the 28 LIBXML_* constants +
    // LibXMLError, inits libxml2, registers the SVG image
    // handler; no ini entries.
    set_current_module(std::mem::transmute(lx::libxml_module_entry.as_ptr()));
    let result = if fast_request { lx::SUCCESS } else { lx::zm_startup_libxml(0, LIBXML_MODULE_NUMBER) };
    assert_eq!(result, lx::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 20: mysqlnd + mysqli + PDO + pdo_mysql. C startup
    // order is mysqlnd first (mysqli/pdo_mysql depend on it),
    // then mysqli, pdo, pdo_mysql.
    //
    // mysqlnd MINIT is Once-only (pcre precedent):
    // zm_startup_mysqlnd only registers ini entries (stripped —
    // the table is registered in INI_INIT above) and calls
    // mysqlnd_library_init, which is itself guarded by
    // mysqlnd_library_initted and does process-level setup
    // (method tables, stats, plugins, auth plugins, reverse-API
    // init). The GINITs (run in INI_INIT above, before ini
    // registration) set real defaults (mysqli max_links /
    // max_persistent = -1, allow_persistent = 1, report_mode =
    // STRICT|ERROR; mysqlnd net buffer sizes/timeout, mempool
    // size, collect_statistics) — zero-init differs. The
    // pdo_mysql GINIT is skipped: it only writes
    // default_socket = NULL, which zero-init already gives.
    // mysqlnd/pdo_mysql RINIT/RSHUTDOWN are compiled out of this
    // build (debug-only: MYSQLND/PDO debug setup + PHP_DEBUG
    // RSHUTDOWN), so there is nothing to call for them.
    static MYSQLND_INIT: Once = Once::new();
    MYSQLND_INIT.call_once(|| {
        let result = mn::zm_startup_mysqlnd(0, MYSQLND_MODULE_NUMBER);
        assert_eq!(result, mn::SUCCESS);
    });
    // mysqli function table (107 entries), per request like the
    // json/random classes (the class table is rebuilt per request;
    // the handler-struct memcpy/offset/free_obj setup inside the
    // MINIT is idempotent). The MINIT + RINIT moved to the end of
    // the registrations in round 46 (C's sorted order has mysqli
    // last); the table runs in phase 1 above (insertion order). The MINIT registers the
    // mysqli/mysqli_result/mysqli_stmt/mysqli_driver/mysqli_warning
    // classes + the mysqli_sql_exception class, the MYSQLI_*
    // constants and the mysqlnd reverse API; the RINIT resets
    // error_msg/error_no/report_mode. current_module is the mysqli
    // entry: class registration attributes the classes to mysqli.
    // Round 499: mysqli MINIT moved before PDO (probed classes
    // ..., Directory, mysqli_*, PDOException, PDO, ...;
    // constants categories ..., standard, mysqli, random, ...).
    // Round 46: moved here (last) — C's sorted order has mysqli
    // last; it used to run right after the mysqlnd Once, before
    // PDO. The mysqli function table now runs in phase 1 above
    // (round 47 closed the function-order gap). current_module is the
    // mysqli entry here (the classes/constants attribute to it) —
    // set explicitly below (it used to be set by the table block
    // above, before the round-47 move to phase 1).
    // Round 491: mysqli MINIT before sockets (adding libxml
    // re-sorted C's MINIT order: ..., mysqli, sockets, libxml —
    // probed via get_defined_constants categories and class
    // positions mysqli_stmt, Socket, AddressInfo, LibXMLError).
    set_current_module(std::mem::transmute(mi::mysqli_module_entry.as_ptr()));
    let result = if fast_request { mi::SUCCESS } else { mi::zm_startup_mysqli(0, MYSQLI_MODULE_NUMBER) };
    assert_eq!(result, mi::SUCCESS);
    let result = mi::zm_activate_mysqli(0, 0);
    assert_eq!(result, mi::SUCCESS);
    // Round 536: odbc MINIT + RINIT, per request, between
    // mysqli and pcntl (probed oracle classes ...,mysqli_stmt,
    // Odbc\\Connection,Odbc\\Result,Pcntl\\QosClass,...). MINIT
    // registers the persistent-link list destructor, the 57
    // constants and the 2 classes; ini table registered Once
    // in INI_INIT (stripped), GINIT Once there too. RINIT
    // (num_links = num_persistent, laststate/lasterrormsg
    // cleared) runs right after, like mysqli's; RSHUTDOWN is
    // a no-op in C and is not called.
    set_current_module(std::mem::transmute(odbc::odbc_module_entry.as_ptr()));
    // MODULE_PERSISTENT as type: the MINIT writes it into
    // (*odbc_module_entry.as_ptr()).type (like ldap), and Reflection
    // prints <persistent> from it.
    let result = if fast_request { odbc::SUCCESS } else { odbc::zm_startup_odbc(crate::zend::MODULE_PERSISTENT, ODBC_MODULE_NUMBER) };
    assert_eq!(result, odbc::SUCCESS);
    let result = odbc::zm_activate_odbc(0, ODBC_MODULE_NUMBER);
    assert_eq!(result, odbc::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 526: pcntl MINIT, per request, between mysqli and
    // PDO (probed oracle: Pcntl\\QosClass between mysqli_stmt and
    // PDOException; constant categories ...,mysqli,pcntl,posix,
    // random,...). Registers QosClass + the 129 constants and
    // chains zend_interrupt_function.get() to pcntl_interrupt_function
    // (orig captured once inside the MINIT — the harness re-runs
    // it per request). No ini entries. The RINIT
    // (zm_activate_pcntl: tick function + signal-table hash)
    // runs after the ticks wiring below, since
    // php_add_tick_function needs the tick list initialised;
    // RSHUTDOWN runs in request_tail.
    #[cfg(unix)]
    {
        set_current_module(std::mem::transmute(pcntl::pcntl_module_entry.as_ptr()));
        let result = if fast_request { pcntl::SUCCESS } else { pcntl::zm_startup_pcntl(0, PCNTL_MODULE_NUMBER) };
        assert_eq!(result, pcntl::SUCCESS);
        set_current_module(standard_module_entry());
    }
    // PDO MINIT (the pdo_drivers table runs in phase 1 above), per request: the
    // MINIT inits the sqlstate error table + the driver hash,
    // registers PDOException/PDO/PDOStatement/PDORow + the PDO_*
    // class constants. current_module is the pdo entry — set
    // explicitly below (round 47: the table that used to set it
    // moved to phase 1 above).
    set_current_module(std::mem::transmute(pd::pdo_module_entry.as_ptr()));
    let result = if fast_request { pd::SUCCESS } else { pd::zm_startup_pdo(0, PDO_MODULE_NUMBER) };
    assert_eq!(result, pd::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 541: pdo_dblib MINIT, per request, between PDO
    // and PDO_Firebird (probed oracle classes ...,PDORow,
    // Pdo\Dblib,Pdo\Firebird,...; PDO::getAvailableDrivers()
    // = dblib, firebird, mysql, pgsql, sqlite). MINIT
    // registers the deprecated PDO::DBLIB_ATTR_* aliases,
    // dbinit(), Pdo\Dblib (7 class constants, no methods of
    // its own), the dblib driver into the per-request driver
    // hash and the dberrhandle/dbmsghandle error handlers;
    // no functions, no module constants, no ini, no RINIT in
    // the C module entry; RSHUTDOWN (frees the globals error
    // strings) runs in request_tail; MSHUTDOWN (unregister
    // driver + dbexit) never called like the other PDO
    // drivers.
    set_current_module(std::mem::transmute(pdodblib::pdo_dblib_module_entry.as_ptr()));
    let result = if fast_request { pdodblib::SUCCESS } else { pdodblib::zm_startup_pdo_dblib(0, PDO_DBLIB_MODULE_NUMBER) };
    assert_eq!(result, pdodblib::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 538: PDO_Firebird MINIT, per request, between PDO
    // and pdo_mysql (probed oracle classes ...,PDORow,
    // Pdo\Firebird,Pdo\Mysql,Pdo\Pgsql,Pdo\Sqlite,...;
    // PDO::getAvailableDrivers() = firebird, mysql, pgsql,
    // sqlite). MINIT registers the deprecated
    // PDO::FB_ATTR_* aliases, the firebird driver into the
    // per-request driver hash, Pdo\Firebird (8 class constants
    // + getApiVersion) and SIGG(check) = 0; no functions, no
    // module constants, no ini, no RINIT/RSHUTDOWN in the C
    // module entry; MSHUTDOWN (unregister driver) never called
    // like the other PDO drivers.
    set_current_module(std::mem::transmute(pdofb::pdo_firebird_module_entry.as_ptr()));
    let result = if fast_request { pdofb::SUCCESS } else { pdofb::zm_startup_pdo_firebird(0, PDO_FIREBIRD_MODULE_NUMBER) };
    assert_eq!(result, pdofb::SUCCESS);
    set_current_module(standard_module_entry());
    // pdo_mysql MINIT, per request (registers the mysql driver
    // into pdo_driver_hash.get() and the Pdo\Mysql class +
    // PDO::MYSQL_ATTR_* deprecated constants). Round 491: moved
    // back to right after the pdo MINIT — adding libxml re-sorted
    // C's MINIT order again (probed get_declared_classes: ...,
    // PDORow, Pdo\Mysql, Pdo\Sqlite, ... and
    // PDO::getAvailableDrivers() = mysql, sqlite). The module
    // has no function table. current_module is the pdo_mysql
    // entry.
    set_current_module(std::mem::transmute(pm::pdo_mysql_module_entry.as_ptr()));
    let result = if fast_request { pm::SUCCESS } else { pm::zm_startup_pdo_mysql(0, PDO_MYSQL_MODULE_NUMBER) };
    assert_eq!(result, pm::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 544: PDO_ODBC MINIT, per request, between
    // pdo_mysql and pdo_pgsql (probed oracle classes
    // ...,Pdo\Mysql,Pdo\Odbc,Pdo\Pgsql,...;
    // PDO::getAvailableDrivers() = dblib, firebird, mysql,
    // odbc, pgsql, sqlite). MINIT registers the odbc driver
    // into the per-request driver hash, reads
    // pdo_odbc.connection_pooling via cfg_get_string (strict
    // default; SQLSetEnvAttr pooling each request, same
    // values), registers PDO_ODBC_TYPE + the deprecated
    // PDO::ODBC_* aliases and Pdo\Odbc (5 own class
    // constants); no functions, no ini entries, no
    // RINIT/RSHUTDOWN in the C module entry; MSHUTDOWN
    // (unregister driver) never called like the other PDO
    // drivers.
    set_current_module(std::mem::transmute(pdoodbc::pdo_odbc_module_entry.as_ptr()));
    let result = if fast_request { pdoodbc::SUCCESS } else { pdoodbc::zm_startup_pdo_odbc(0, PDO_ODBC_MODULE_NUMBER) };
    assert_eq!(result, pdoodbc::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 528: pdo_pgsql MINIT, per request, between pdo_mysql
    // and pdo_sqlite (probed oracle classes ...,Pdo\\Mysql,
    // Pdo\\Pgsql, Pdo\\Sqlite,...; PDO::getAvailableDrivers() =
    // mysql, pgsql, sqlite). Registers Pdo\\Pgsql (103 class
    // constants incl. the deprecated PDO::PGSQL_* aliases) and
    // the pgsql driver into the per-request driver hash; no
    // functions, no module constants, no ini entries, no
    // RINIT/RSHUTDOWN in the C module entry.
    set_current_module(std::mem::transmute(pdopg::pdo_pgsql_module_entry.as_ptr()));
    let result = if fast_request { pdopg::SUCCESS } else { pdopg::zm_startup_pdo_pgsql(0, PDO_PGSQL_MODULE_NUMBER) };
    assert_eq!(result, pdopg::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 21: pdo_sqlite MINIT, per request, AFTER the pdo MINIT
    // (it registers the sqlite driver into pdo_driver_hash.get(), the
    // Pdo\Sqlite class + the deprecated PDO::SQLITE_* constants).
    // The module has no function table and no ini entries.
    // current_module is the pdo_sqlite entry.
    set_current_module(std::mem::transmute(ps::pdo_sqlite_module_entry.as_ptr()));
    let result = if fast_request { ps::SUCCESS } else { ps::zm_startup_pdo_sqlite(0, PDO_SQLITE_MODULE_NUMBER) };
    assert_eq!(result, ps::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 528: pgsql MINIT, per request, between pdo_sqlite
    // and Phar (probed oracle classes ...,Pdo\\Sqlite,
    // PgSql\\Connection/Result/Lob, PharException; constant
    // categories ...,pcntl,pgsql,posix,...). Registers the 3
    // classes, the 75 PGSQL_* constants and the persistent-link
    // list destructor; ini table Once in INI_INIT (stripped from
    // the MINIT); RINIT (default_link/num_links reset, field/table
    // oid hashes) runs with the other RINITs below, RSHUTDOWN
    // (release default link, destroy oid hashes, rollback
    // persistent transactions) in request_tail; MSHUTDOWN
    // (unregister ini, destroy connections hash + regexes) never
    // called like gd/curl/session.
    set_current_module(std::mem::transmute(pgsql::pgsql_module_entry.as_ptr()));
    let result = if fast_request { pgsql::SUCCESS } else { pgsql::zm_startup_pgsql(0, PGSQL_MODULE_NUMBER) };
    assert_eq!(result, pgsql::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 509: Phar MINIT, per request, right after pdo_sqlite
    // and before random (probed oracle: PharException/Phar/
    // PharData/PharFileInfo after Pdo\\Sqlite, before
    // Random\\RandomError; no functions or module constants, so
    // function order and constant categories are unchanged;
    // "phar" wrapper between ftp and zip). MINIT registers the
    // 4 classes, replaces 22 standard function handlers with the
    // phar interceptors (function table is fresh per request, so
    // orig handlers are the real ones each time), hooks
    // zend_compile_file.get()/zend_resolve_path.get() and registers the
    // phar:// wrapper (wrappers hash re-inited per request
    // above). C runs MINIT once; here the compile/resolve hooks
    // would chain onto themselves from the second request on,
    // so reset both pointers to the base implementations first
    // (session/xmlreader save-restore pattern) — the wiring
    // section below re-installs the phar hooks after it resets
    // the pointers. Globals ctor + ini table are Once in
    // INI_INIT / at the MINIT position (stripped from the
    // MINIT); no RINIT in the C
    // module entry (request state inits lazily via
    // phar_request_initialize), RSHUTDOWN runs in request_tail,
    // MSHUTDOWN (unregister wrapper/ini, restore handlers)
    // never called like gd/curl/session.
    {
        let compile_file_fn: unsafe fn(
            *mut s::zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut s::zend_op_array = s::compile_file;
        c::zend_compile_file.set(Some(std::mem::transmute(compile_file_fn)));
        let resolve_fn: unsafe fn(
            *mut mm::zend_string,
        ) -> *mut mm::zend_string = mm::php_resolve_path_for_zend;
        z::zend_resolve_path.set(Some(std::mem::transmute(resolve_fn)));
    }
    // Round 509: phar ini table (3 entries: phar.readonly,
    // phar.require_hash, phar.cache_list), Once, at the MINIT
    // position (see the INI_INIT note: cache_list loading needs
    // the registry + wrappers, both ready here). Stripped from
    // the translated MINIT like the other tables.
    static PHAR_INI_INIT: Once = Once::new();
    PHAR_INI_INIT.call_once(|| {
        let phar_ini = &raw const phar::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            phar_ini,
            PHAR_MODULE_NUMBER,
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 509: phar_split_cache_list (cache_list on_modify,
        // STARTUP stage) ends by graceful-destroying
        // EG(regular_list) and memset-ing it to zero — in C the
        // request startup that follows re-inits it
        // (init_compiler -> zend_init_rsrc_list), but the harness
        // already ran init_compiler before the MINIT phase, so
        // the zeroed table would corrupt the heap on the next
        // resource registration. Re-init it here when the
        // cache_list path zeroed it (arData NULL); without a
        // cache_list the table is untouched and this is a no-op.
        if crate::zend_type_core::ptr_is_absent((*ea::executor_globals.as_ptr()).regular_list.c2rust_unnamed.arData.is_null()) {
            zl::zend_init_rsrc_list();
        }
    });
    set_current_module(std::mem::transmute(phar::phar_module_entry.as_ptr()));
    let result = if fast_request { phar::SUCCESS } else { phar::zm_startup_phar(0, PHAR_MODULE_NUMBER) };
    assert_eq!(result, phar::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 526: posix MINIT, per request, between phar and
    // random (probed oracle constant categories ...,pcntl,posix,
    // random,...). Registers the 43 POSIX_* constants; no
    // classes, no ini entries, no RINIT in the C module entry;
    // RSHUTDOWN (last_error = 0) runs in request_tail.
    #[cfg(unix)]
    {
        set_current_module(std::mem::transmute(posix::posix_module_entry.as_ptr()));
        let result = if fast_request { posix::SUCCESS } else { posix::zm_startup_posix(0, POSIX_MODULE_NUMBER) };
        assert_eq!(result, posix::SUCCESS);
        set_current_module(standard_module_entry());
    }
    // Round 46: moved here (after pdo_sqlite, before the
    // reflection MINIT) — C's sorted order has random after
    // pdo_sqlite; it used to run right after the pcre RINIT.
    // The random function table now runs in phase 1 above
    // (round 47 closed the function-order gap). current_module
    // is the random entry here (the classes/symbols attribute
    // to it) — set explicitly below.
    set_current_module(std::mem::transmute(rr::random_module_entry.as_ptr()));
    if !fast_request {
    rr::random_register_classes();
    }
    if !fast_request {
    rr::register_random_symbols(RANDOM_MODULE_NUMBER);
    }
    let result = rr::zm_activate_random(0, 0);
    assert_eq!(result, rr::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 542: readline MINIT, per request, between random
    // and Reflection (probed oracle constant categories
    // ...,random,readline,exif,...). using_history() +
    // READLINE_LIB constant + the cli_readline MINIT, which
    // installs the shell callbacks through
    // dlsym(php_cli_get_shell_callbacks) — globals init + ini
    // registration are stripped from it and run Once in
    // INI_INIT; RSHUTDOWN (dtor the completion/callback zvals,
    // rl_callback_handler_remove) runs in request_tail;
    // MSHUTDOWN (unregister ini + clear callbacks) never
    // called like the other extensions.
    set_current_module(std::mem::transmute(readline::readline_module_entry.as_ptr()));
    let result = if fast_request { readline::SUCCESS } else { readline::zm_startup_readline(0, READLINE_MODULE_NUMBER) };
    assert_eq!(result, readline::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 46: moved here (after random, before the mysqli
    // MINIT) — C's sorted order has Reflection after random; it
    // used to run right after SPL.
    // Round 14: ext/reflection (php_reflection.c) MINIT — pure class
    // registration (ReflectionException/Reflection/Reflector/
    // ReflectionFunctionAbstract/ReflectionFunction/
    // ReflectionGenerator/ReflectionParameter/ReflectionType(+Named/
    // Union/Intersection)/ReflectionMethod/ReflectionClass/
    // ReflectionObject/ReflectionProperty/ReflectionClassConstant/
    // ReflectionExtension/ReflectionZendExtension/
    // ReflectionReference/ReflectionAttribute/ReflectionEnum(+UnitCase/
    // BackedCase)/ReflectionFiber/ReflectionConstant/PropertyHookType)
    // + idempotent handler setup (memcpy of the std handlers, offset,
    // free_obj/clone_obj/write_property/get_gc) and
    // REFLECTION_G(key_initialized) = 0 — per request like the SPL
    // sub-MINITs above (the class table is rebuilt per request).
    // It needs EG(current_module) (set above) and zend_ce_exception.get()
    // (default-classes sequence above). The module has no
    // ext_functions table (NULL in the module entry) and no
    // constants, so there is nothing else to register. Round 16:
    // current_module is the reflection entry for this MINIT.
    set_current_module(std::mem::transmute(rf::reflection_module_entry.as_ptr()));
    let result = if fast_request { rf::SUCCESS } else { rf::zm_startup_reflection(0, REFLECTION_MODULE_NUMBER) };
    assert_eq!(result, rf::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 527: exif MINIT, per request, between Reflection
    // and SimpleXML (probed oracle constant categories
    // ...,random,exif,sockets,...; no classes). Registers the
    // EXIF_USE_MBSTRING constant (USE_MBSTRING reads the module
    // registry for mbstring, present); ini table Once in
    // INI_INIT (stripped from the MINIT); no RINIT/RSHUTDOWN in
    // the C module entry, MSHUTDOWN (unregister ini + destroy
    // the tag-table cache) never called like gd/curl/session.
    set_current_module(std::mem::transmute(exif::exif_module_entry.as_ptr()));
    let result = if fast_request { exif::SUCCESS } else { exif::zm_startup_exif(0, EXIF_MODULE_NUMBER) };
    assert_eq!(result, exif::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 546: shmop MINIT, per request, between exif and
    // SimpleXML (probed oracle classes ...,PropertyHookType,
    // Shmop,SimpleXMLElement,...). Registers Shmop
    // (create_object/get_constructor/free_obj, clone NULL);
    // no constants/ini/GINIT/RINIT/RSHUTDOWN/MSHUTDOWN in
    // the C module entry.
    set_current_module(std::mem::transmute(shmop::shmop_module_entry.as_ptr()));
    let result = if fast_request { shmop::SUCCESS } else { shmop::zm_startup_shmop(0, SHMOP_MODULE_NUMBER) };
    assert_eq!(result, shmop::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 493: SimpleXML MINIT, per request (deps: libxml + spl
    // Required). Registers SimpleXMLElement + SimpleXMLIterator
    // and the libxml export handler; no constants, no ini
    // entries, no RINIT/RSHUTDOWN in the C module entry.
    set_current_module(std::mem::transmute(sx::simplexml_module_entry.as_ptr()));
    let result = if fast_request { sx::SUCCESS } else { sx::zm_startup_simplexml(0, SIMPLEXML_MODULE_NUMBER) };
    assert_eq!(result, sx::SUCCESS);
    // Round 539: snmp MINIT, per request, between SimpleXML and
    // soap (probed oracle classes ...,SimpleXMLIterator,SNMP,
    // SNMPException,SoapClient,...; constant categories
    // ...,exif,snmp,soap,sockets,...). init_snmp("snmpapp") +
    // shutdown_snmp_logging + log handler, object handlers,
    // SNMP (create_object, property handlers) + SNMPException
    // (extends spl RuntimeException) + 21 constants; GINIT Once
    // in INI_INIT, no ini, no RINIT/RSHUTDOWN in the C module
    // entry; MSHUTDOWN (snmp_shutdown + destroy properties
    // hash) never called like the other extensions.
    set_current_module(std::mem::transmute(snmp::snmp_module_entry.as_ptr()));
    let result = if fast_request { snmp::SUCCESS } else { snmp::zm_startup_snmp(0, SNMP_MODULE_NUMBER) };
    assert_eq!(result, snmp::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 531: soap MINIT, per request, between SimpleXML and
    // sockets (probed oracle classes ...,SimpleXMLIterator,
    // SoapClient,SoapVar,SoapServer,SoapFault,SoapParam,
    // SoapHeader,Soap\\Url,Soap\\Sdl,Socket,...; constant
    // categories ...,exif,soap,sockets,...). Registers the 8
    // classes + 81 constants and installs soap_error_handler
    // (old handler captured unless already installed);
    // php_soap_prepare_globals + soap_lang_en.get() are Once-guarded
    // in the translation, GINIT/ini Once in INI_INIT (stripped
    // from the MINIT), RINIT below. MSHUTDOWN (destroy the
    // persistent hashes/mem_cache, restore error handler,
    // unregister ini) never called like gd/curl/session.
    set_current_module(std::mem::transmute(soap::soap_module_entry.as_ptr()));
    let result = if fast_request {
        // Round 625: run_script_inner resets zend_error_cb.get() to
        // cli_error_cb per request and the soap MINIT used to
        // reinstall soap_error_handler over it; with MINIT
        // skipped on fast requests, reinstall explicitly
        // (old_error_handler already captured cli_error_cb).
        z::zend_error_cb.set(Some(std::mem::transmute(soap::soap_error_handler as usize)));
        soap::SUCCESS
    } else { soap::zm_startup_soap(0, SOAP_MODULE_NUMBER) };
    assert_eq!(result, soap::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 490: sockets MINIT, per request. Registers
    // Socket/AddressInfo classes and the 243 AF_*/SOCK_*/MSG_*
    // constants; no ini entries.
    set_current_module(std::mem::transmute(sock::sockets_module_entry.as_ptr()));
    let result = if fast_request { sock::SUCCESS } else { sock::zm_startup_sockets(0, SOCKETS_MODULE_NUMBER) };
    assert_eq!(result, sock::SUCCESS);
    // Round 527: sodium MINIT, per request, between sockets and
    // tokenizer (probed oracle classes ...,AddressInfo,
    // SodiumException, PhpToken,...; constant categories
    // ...,sockets,sodium,tokenizer,...). sodium_init() is
    // idempotent (returns 1 when already initialised, only <0
    // fails); registers SodiumException (create_object clears
    // backtrace args) + the 94 SODIUM_* constants. The
    // password-hash sub-MINIT finds standard's argon2i already
    // registered (--with-password-argon2) and returns without
    // registering its own, exactly like the oracle. No ini
    // entries, no RINIT/RSHUTDOWN in the C module entry,
    // MSHUTDOWN (randombytes_close) never called like
    // gd/curl/session.
    set_current_module(std::mem::transmute(sodium::sodium_module_entry.as_ptr()));
    let result = if fast_request { sodium::SUCCESS } else { sodium::zm_startup_sodium(0, SODIUM_MODULE_NUMBER) };
    assert_eq!(result, sodium::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 546: sysvmsg MINIT, per request, between sodium
    // and sysvsem (probed oracle classes ...,SodiumException,
    // SysvMessageQueue,SysvSemaphore,...; constant
    // categories ...,sodium,sysvmsg,tidy,...). Registers
    // SysvMessageQueue + the 5 MSG_* constants; no
    // ini/GINIT/RINIT/RSHUTDOWN/MSHUTDOWN in the C module
    // entry.
    set_current_module(std::mem::transmute(sysvmsg::sysvmsg_module_entry.as_ptr()));
    let result = if fast_request { sysvmsg::SUCCESS } else { sysvmsg::zm_startup_sysvmsg(0, SYSVMSG_MODULE_NUMBER) };
    assert_eq!(result, sysvmsg::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 546: sysvsem MINIT, per request, between
    // sysvmsg and sysvshm (probed oracle classes
    // ...,SysvMessageQueue,SysvSemaphore,SysvSharedMemory,
    // ...). Registers SysvSemaphore; no constants/ini/
    // GINIT/RINIT/RSHUTDOWN/MSHUTDOWN in the C module
    // entry.
    set_current_module(std::mem::transmute(sysvsem::sysvsem_module_entry.as_ptr()));
    let result = if fast_request { sysvsem::SUCCESS } else { sysvsem::zm_startup_sysvsem(0, SYSVSEM_MODULE_NUMBER) };
    assert_eq!(result, sysvsem::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 546: sysvshm MINIT, per request, between
    // sysvsem and tidy (probed oracle classes
    // ...,SysvSemaphore,SysvSharedMemory,tidy,...).
    // Registers SysvSharedMemory and reads the
    // sysvshm.init_mem config (cfg_get_long, default
    // 10000; not an ini entry); no constants/ini/GINIT/
    // RINIT/RSHUTDOWN/MSHUTDOWN in the C module entry.
    set_current_module(std::mem::transmute(sysvshm::sysvshm_module_entry.as_ptr()));
    let result = if fast_request { sysvshm::SUCCESS } else { sysvshm::zm_startup_sysvshm(0, SYSVSHM_MODULE_NUMBER) };
    assert_eq!(result, sysvshm::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 537: tidy MINIT, per request, between sodium and
    // tokenizer (probed oracle classes ...,SodiumException,
    // tidy,tidyNode,PhpToken,...; constant categories
    // ...,sodium,tidy,tokenizer,...). MINIT sets the libtidy
    // allocator callbacks to emalloc/erealloc/efree, registers
    // the tidy/tidyNode classes (clone_obj NULL, cast handlers,
    // free_obj), the 161 TIDY_* constants and the
    // ob_tidyhandler output-handler alias; ini table Once in
    // INI_INIT (stripped). RINIT (clean_output handler start)
    // runs at the zend_activate_modules site below, RSHUTDOWN
    // (clean_output = INI_ORIG_BOOL) in request_tail, MSHUTDOWN
    // (unregister ini) never called like gd/curl/session.
    set_current_module(std::mem::transmute(tidy::tidy_module_entry.as_ptr()));
    let result = if fast_request { tidy::SUCCESS } else { tidy::zm_startup_tidy(0, TIDY_MODULE_NUMBER) };
    assert_eq!(result, tidy::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 512: tokenizer MINIT (zm_startup_tokenizer), per
    // request, between sockets and dom (probed oracle: constant
    // categories ...,sockets,tokenizer,dom,xml; classes
    // ...,AddressInfo,PhpToken,Dom\\...). Registers the 154
    // T_*/TOKEN_PARSE constants and PhpToken (Stringable); no
    // ini entries, no RINIT/RSHUTDOWN/MSHUTDOWN in the C module
    // entry.
    set_current_module(std::mem::transmute(tok::tokenizer_module_entry.as_ptr()));
    let result = if fast_request { tok::SUCCESS } else { tok::zm_startup_tokenizer(0, TOKENIZER_MODULE_NUMBER) };
    assert_eq!(result, tok::SUCCESS);
    // Round 499: dom MINIT, per request (deps: libxml + lexbor
    // Required, domxml Conflicts — probed --re dom; lexbor is
    // still untranslated, so the lexbor-backed HTML5/selector
    // paths abort in the gen-shim stubs, recorded in NOTES).
    // Registers the 47 Dom/DOM classes + 61 XML_* constants and
    // inits the persistent prop-handler hashes; no ini entries,
    // no RINIT/RSHUTDOWN in the C module entry. MSHUTDOWN runs
    // before re-MINIT from the second request on (zip pattern)
    // so the hashes are destroyed instead of leaking.
    static DOM_MINIT_DONE: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    if !fast_request && DOM_MINIT_DONE.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let result = dom::zm_shutdown_dom(0, DOM_MODULE_NUMBER);
        assert_eq!(result, dom::SUCCESS);
    }
    set_current_module(std::mem::transmute(dom::dom_module_entry.as_ptr()));
    let result = if fast_request { dom::SUCCESS } else { dom::zm_startup_dom(0, DOM_MODULE_NUMBER) };
    assert_eq!(result, dom::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 492: xml MINIT, per request, last (deps: libxml
    // Required; probed XMLParser is the last declared class and
    // xml the last constants category). Registers XMLParser +
    // the 28 XML_* constants; no ini entries, no RINIT/RSHUTDOWN.
    set_current_module(std::mem::transmute(xm::xml_module_entry.as_ptr()));
    let result = if fast_request { xm::SUCCESS } else { xm::zm_startup_xml(0, XML_MODULE_NUMBER) };
    assert_eq!(result, xm::SUCCESS);
    // Round 494: xmlreader MINIT, per request, last (deps: libxml
    // Required; probed XMLReader is the last declared class, no
    // functions/constants/ini entries). Two harness adaptations:
    // (1) C runs MINIT once and MSHUTDOWN destroys the persistent
    // xmlreader_prop_handlers hash; here MINIT re-runs per
    // request, so destroy the previous hash first or each
    // request leaks it (zend_hash_init overwrites).
    // (2) MINIT chains zend_post_startup_cb.get() to
    // xmlreader_fixup_temporaries; the harness never calls
    // zend_post_startup (php_module_startup is not called), and
    // re-chaining per request would make prev point at the
    // fixup itself. Save/restore the callback around MINIT:
    // in non-ZTS the fixup only re-copies the run_time_cache
    // map pointers MINIT's memcpy already copied.
    static XMLREADER_MINIT_DONE: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    if !fast_request && XMLREADER_MINIT_DONE.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let result = xr::zm_shutdown_xmlreader(0, XMLREADER_MODULE_NUMBER);
        assert_eq!(result, xr::SUCCESS);
    }
    let saved_post_startup_cb = crate::zend::zend_post_startup_cb.get();
    set_current_module(std::mem::transmute(xr::xmlreader_module_entry.as_ptr()));
    let result = if fast_request { xr::SUCCESS } else { xr::zm_startup_xmlreader(0, XMLREADER_MODULE_NUMBER) };
    assert_eq!(result, xr::SUCCESS);
    crate::zend::zend_post_startup_cb.set(saved_post_startup_cb);
    // Round 495: xmlwriter MINIT, per request, last (deps: libxml
    // Required; probed XMLWriter is the last declared class, no
    // constants/ini entries, no GINIT/RINIT/RSHUTDOWN/MSHUTDOWN/
    // post-startup chaining in the C module entry — MINIT only
    // memcpys object handlers and registers the class).
    set_current_module(std::mem::transmute(xw::xmlwriter_module_entry.as_ptr()));
    let result = if fast_request { xw::SUCCESS } else { xw::zm_startup_xmlwriter(0, XMLWRITER_MODULE_NUMBER) };
    assert_eq!(result, xw::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 532: xsl MINIT, per request, between xmlwriter and
    // zip (probed oracle classes ...,XMLWriter,XSLTProcessor,
    // ZipArchive,...; constant categories ...,xml,xsl:14, the
    // xmlreader/xmlwriter/zip categories being empty). Registers
    // XSLTProcessor + 14 constants; no functions/ini/GINIT/RINIT
    // in the C module entry. exsltRegisterAll +
    // xsltRegisterExtModuleFunction x2 + xsltSetGenericErrorFunc
    // are Once-guarded in the translation (process-global
    // libxslt registrations); MSHUTDOWN never called like
    // soap/gd.
    set_current_module(std::mem::transmute(xsl::xsl_module_entry.as_ptr()));
    let result = if fast_request { xsl::SUCCESS } else { xsl::zm_startup_xsl(0, XSL_MODULE_NUMBER) };
    assert_eq!(result, xsl::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 498: zip MINIT, per request, last (deps: pcre
    // Required; probed ZipArchive is the last declared class, no
    // module constants/ini entries, no GINIT/RINIT/RSHUTDOWN in
    // the C module entry). MINIT registers ZipArchive + symbols,
    // inits the persistent zip_prop_handlers hash, registers the
    // "zip" stream wrapper (probed last in stream_get_wrappers)
    // and the Zip Directory/Zip Entry list destructors. C runs
    // MINIT once and MSHUTDOWN destroys the hash + unregisters
    // the wrapper; here MINIT re-runs per request, so run
    // MSHUTDOWN first from the second request on (xmlreader
    // pattern, round 494) or each request leaks the hash and
    // the wrapper re-registration is a duplicate.
    static ZIP_MINIT_DONE: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    if !fast_request && ZIP_MINIT_DONE.swap(true, std::sync::atomic::Ordering::SeqCst) {
        let result = zp::zm_shutdown_zip(0, ZIP_MODULE_NUMBER);
        assert_eq!(result, zp::SUCCESS);
    }
    set_current_module(std::mem::transmute(zp::zip_module_entry.as_ptr()));
    let result = if fast_request { zp::SUCCESS } else { zp::zm_startup_zip(0, ZIP_MODULE_NUMBER) };
    assert_eq!(result, zp::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 525: redis MINIT, per request, after zip (probed
    // oracle-with-phpredis declared classes: ...,ZipArchive,
    // Redis,RedisArray,RedisCluster,RedisClusterException,
    // RedisSentinel,RedisException,RedisBlessScanIterator; deps
    // json + session Required). Registers the 7 classes and the
    // redis/rediscluster session save handlers; ini table
    // registered Once in INI_INIT (stripped from the MINIT), and
    // the MINIT-once side effects (srand/salt, save handlers,
    // list destructors) are guarded inside zm_startup_redis
    // against this per-request re-run. No functions, no module
    // constants, no GINIT/RINIT/RSHUTDOWN/MSHUTDOWN in the C
    // module entry (MINIT + MINFO only).
    set_current_module(std::mem::transmute(redis::redis_module_entry.as_ptr()));
    let result = if fast_request { redis::SUCCESS } else { redis::zm_startup_redis(0, redis_module_number()) };
    assert_eq!(result, redis::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 553: apcu MINIT + RINIT, per request, after redis
    // (probed oracle declared classes: ...,RedisBlessScanIterator,
    // APCUIterator last). MINIT registers APCUIterator + the 15
    // APC_* constants per request; the once-only work (interned
    // strings, locks, cli enable check, mmap shm + user cache
    // creation, serializer registration) is guarded inside
    // zm_startup_apcu so the shared-memory cache persists
    // across requests like C. Globals + ini table registered
    // Once in INI_INIT (stripped from the MINIT). RINIT
    // (zm_activate_apcu) zeroes request_time, rebinds the
    // serializer and installs the signal handlers, exactly
    // php_apc.c. No RSHUTDOWN in the C module entry; MSHUTDOWN
    // (shm detach) is process-exit only, like redis.
    set_current_module(std::mem::transmute(apcu::apcu_module_entry.as_ptr()));
    let result = if fast_request { apcu::SUCCESS } else { apcu::zm_startup_apcu(0, apcu_module_number()) };
    assert_eq!(result, apcu::SUCCESS);
    let result = apcu::zm_activate_apcu(0, apcu_module_number());
    assert_eq!(result, apcu::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 554: imagick MINIT + RINIT, per request, after apcu
    // (probed oracle declared classes: ...,APCUIterator,
    // ImagickException, ImagickDrawException,
    // ImagickPixelIteratorException, ImagickPixelException,
    // ImagickKernelException, Imagick, ImagickDraw,
    // ImagickPixelIterator, ImagickPixel, ImagickKernel last).
    // MINIT registers the 10 classes + class constants per
    // request; MagickWandGenesis and the version check are
    // guarded once inside zm_startup_imagick. Globals + ini
    // table registered Once in INI_INIT (stripped from the
    // MINIT). RINIT (zm_activate_imagick) resets the progress
    // callback and applies the single-thread resource limit,
    // exactly imagick.c. RSHUTDOWN (zm_deactivate_imagick,
    // progress-callback cleanup) runs in request_tail;
    // MSHUTDOWN (MagickWandTerminus) is process-exit only,
    // like redis/apcu. No module functions/constants.
    set_current_module(std::mem::transmute(imagick::imagick_module_entry.as_ptr()));
    let result = if fast_request { imagick::SUCCESS } else { imagick::zm_startup_imagick(0, imagick_module_number()) };
    assert_eq!(result, imagick::SUCCESS);
    let result = imagick::zm_activate_imagick(0, imagick_module_number());
    assert_eq!(result, imagick::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 610: xdebug MINIT + RINIT, per request, after
    // imagick. The zend-extension startup pieces C runs in
    // xdebug_zend_startup/xdebug_post_startup (library zend
    // startup, initialised flag, compile_file hook install)
    // run Once here before the first MINIT; the Zend
    // extension entry itself is registered before OPcache in
    // the OPCACHE_STARTUP Once below so [Zend Modules] order
    // matches the oracle (Xdebug, Zend OPcache), with its
    // startup/shutdown nulled in the registered copy because
    // the harness orchestrates the lifecycle manually (apcu
    // pattern). MINIT re-registers the 18 constants per
    // request; mode lock, library/base minit (observer,
    // execute_ex and fiber hooks) and submodule minits are
    // Once-guarded inside zm_startup_xdebug. Globals + ini
    // table registered Once in XDEBUG_ZEND_STARTUP. RINIT
    // (zm_activate_xdebug) runs env config, library/base
    // rinit (error cb, stack, control socket) and sets
    // EXTENDED_STMT. RSHUTDOWN + post-deactivate run in
    // request_tail; MSHUTDOWN is process-exit only.
    // develop/coverage/tracing/profiler/gcstats/debugger
    // are not yet translated: lifecycle/hook stubs are
    // recorded no-ops, PHP functions loud abort stubs
    // (deferred.rs), never claimed working.
    static XDEBUG_ZEND_STARTUP: Once = Once::new();
    XDEBUG_ZEND_STARTUP.call_once(|| {
        // Globals + ini table here, not INI_INIT:
        // php_xdebug_init_globals calls
        // zend_get_module_version("standard"), which needs
        // the module registry filled (it is, by MINIT time);
        // zend_register_ini_entries_ex still reads -d/php.ini
        // values from configuration_hash.get(), so xdebug.mode and
        // friends apply exactly as in C's MINIT registration.
        xdebug::php_xdebug_init_globals(xdebug::xdebug_globals.as_ptr());
        let xdebug_ini =
            &raw const xdebug::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            xdebug_ini,
            xdebug_module_number(),
            crate::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        xdebug_lib::xdebug_library_zend_startup();
        // Round 616: xdebug_zend_startup also runs
        // xdebug_debugger_zend_startup, which hooks
        // (*sapi_module.as_ptr()).ub_write for DBGp stdout stream
        // redirection (debugger.c); without it the stdout
        // command had no effect (bug00790 et al).
        php_c2rust_xdebug::ext_xdebug_debugger_debugger::xdebug_debugger_zend_startup();
        xdebug::zend_xdebug_initialised.set(1);
        xdebug_base::xdebug_base_post_startup();
    });
    // Round 610: xdebug_base_minit captures zend_execute_ex.get()
    // as xdebug_old_execute_ex; the harness only wires it at
    // the reset point below, after this MINIT site, so the
    // capture was NULL and xdebug_execute_ex panicked on the
    // first user code. Wire the base execute_ex first, as
    // C's zend_startup does before any MINIT.
    {
        let execute_ex_fn: unsafe extern "C" fn(*mut e::zend_execute_data) =
            e::execute_ex;
        ea::zend_execute_ex.set(Some(std::mem::transmute(execute_ex_fn)));
    }
    set_current_module(std::mem::transmute(xdebug::xdebug_module_entry.as_ptr()));
    let result = if fast_request { xdebug::SUCCESS } else { xdebug::zm_startup_xdebug(0, xdebug_module_number()) };
    assert_eq!(result, xdebug::SUCCESS);
    set_current_module(standard_module_entry());
    // Mode off: zm_startup_xdebug returns before base_minit,
    // so no hooks were installed and the reset point must not
    // re-install them (xdebug_old_execute_ex would be NULL;
    // C with xdebug.mode=off leaves JIT enabled).
    if xdebug::xdebug_global_mode.get() != 0 {
        XDEBUG_HOOKS_INSTALLED.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // RINIT runs at the zend_activate_modules site below
    // (after php_hash_environment): xdebug_base_rinit reads
    // PG(http_globals)[TRACK_VARS_SERVER], only a real array
    // after auto-global creation (zlib/session precedent).
    // Round 618: event MINIT + RINIT, per request, after
    // xdebug (13 classes Event..EventException last in
    // declared classes). MINIT inits the object handlers,
    // classes hash, registers classes + 129 class constants
    // + EVENT_NS, sets libevent fatal/log callbacks and
    // OpenSSL ex-data index; all idempotent or per-request
    // class registration in the harness model. No ini, no
    // module functions. RINIT/RSHUTDOWN are no-ops in C;
    // MSHUTDOWN (libevent_global_shutdown, hash destroys)
    // is process-exit only, like redis/apcu.
    set_current_module(std::mem::transmute(event::event_module_entry.as_ptr()));
    let result = if fast_request { event::SUCCESS } else { event::zm_startup_event(0, event_module_number()) };
    assert_eq!(result, event::SUCCESS);
    let result = event::zm_activate_event(0, event_module_number());
    assert_eq!(result, event::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 622: igbinary + msgpack MINITs, per request,
    // after event (MessagePack/MessagePackUnpacker last in
    // declared classes). Globals + ini tables registered
    // Once in INI_INIT (stripped from the MINITs); session +
    // apcu serializer registration is Once-guarded inside
    // each MINIT (append-only registries). msgpack MINIT
    // re-registers its 2 classes + 3 constants per request.
    // No RINIT/RSHUTDOWN in either C module entry;
    // MSHUTDOWN (ini unregister) is process-exit only.
    // redis serializer integration is NOT lit up: crates/
    // redis was translated without HAVE_REDIS_IGBINARY /
    // HAVE_REDIS_MSGPACK, so Redis::SERIALIZER_* for these
    // stays absent exactly as in the oracle probe build
    // without those redis flags.
    set_current_module(std::mem::transmute(
        igbinary::igbinary_module_entry.as_ptr(),
    ));
    let result = if fast_request { igbinary::SUCCESS } else { igbinary::zm_startup_igbinary(0, igbinary_module_number()) };
    assert_eq!(result, igbinary::SUCCESS);
    set_current_module(std::mem::transmute(
        msgpack::msgpack_module_entry.as_ptr(),
    ));
    let result = if fast_request { msgpack::SUCCESS } else { msgpack::zm_startup_msgpack(0, msgpack_module_number()) };
    assert_eq!(result, msgpack::SUCCESS);
    set_current_module(standard_module_entry());
    // Round 36: mbstring RINIT (the table runs in phase 1 above).
    // (The MINIT moved up after the json MINIT in round 46 — the
    // symbols need it; see there.) The function table registers per
    // request in phase 1; the MINIT runs Once (it does
    // Once-only work — onig_init(),
    // sapi_register_treat_data/post_entries, zend_multibyte_set_functions,
    // the rfc1867 multibyte callbacks, the AVX2 function-pointer
    // init), the symbols register per request — but up after the
    // json MINIT since round 46 (C's sorted order has mbstring
    // after json; register_mbstring_symbols moved there) — and
    // `zm_activate_mbstring`
    // (RINIT) runs per request (copies the ini-driven encodings into
    // the current_* globals, populates the detect-order list, runs
    // the mb_regex RINIT, sets the multibyte internal encoding).
    // current_module is the mbstring entry for the table (phase 1 above).
    let result = mb::zm_activate_mbstring(0, 0);
    assert_eq!(result, mb::SUCCESS);
    // The string-intrin submodule MINIT (`zm_startup_string_intrin`,
    // ext/standard/string.c, round 7) picks the SSE4.2 vs default
    // `php_addslashes` implementation by CPUID. It has no
    // untranslated dependencies (only the hand-written
    // `zend_cpu_supports_sse42` in the same TU), so unlike the full
    // basic MINIT it can run here — mirroring what `zm_startup_basic`
    // does via BASIC_MINIT_SUBMODULE(string_intrin). Without it
    // `php_addslashes_ptr` stays None and addslashes() panics.
    let result = if fast_request { ss::SUCCESS } else { ss::zm_startup_string_intrin(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(result, ss::SUCCESS);
    // Same for the crc32-intrin submodule MINIT
    // (`zm_startup_crc32_x86_intrin`, ext/standard/crc32_x86.c,
    // round 11): BASIC_MINIT_SUBMODULE(crc32_x86_intrin) in
    // basic_functions.c:321. On this CPU it points the SIMD
    // dispatch at `crc32_sse42_pclmul_update`, which is a deliberate
    // scalar fallback in the translation (the PCLMUL batch
    // functions could not be translated — c2rust lacks
    // __builtin_ia32_pclmulqdq128), so crc32() still goes through
    // the scalar table loop with identical results.
    let result = if fast_request { php_c2rust_standard::ext_standard_crc32_x86::SUCCESS } else { php_c2rust_standard::ext_standard_crc32_x86::zm_startup_crc32_x86_intrin(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(
        result,
        php_c2rust_standard::ext_standard_crc32_x86::SUCCESS
    );
    // Same for the base64-intrin submodule MINIT
    // (`zm_startup_base64_intrin`, ext/standard/base64.c,
    // round 11): BASIC_MINIT_SUBMODULE(base64_intrin) in
    // basic_functions.c:325. It picks the SSSE3/AVX2/AVX512
    // encode/decode implementation by CPUID; the AVX512 entry
    // points are scalar fallbacks in the translation (the AVX512
    // functions could not be translated), so results are identical
    // on any CPU. Without it the encode/decode function pointers
    // stay None and base64_encode() panics.
    let result = if fast_request { php_c2rust_standard::ext_standard_base64::SUCCESS } else { php_c2rust_standard::ext_standard_base64::zm_startup_base64_intrin(0, STANDARD_MODULE_NUMBER) };
    assert_eq!(
        result,
        php_c2rust_standard::ext_standard_base64::SUCCESS
    );
    s::startup_scanner();
    VM_INIT.call_once(|| e::zend_vm_init());
    // Round 506: zend_post_startup calls gc_init() (Zend/zend.c),
    // which names the internal gc_destructor_fiber function. The
    // harness never calls zend_post_startup, so the name stayed
    // NULL and zend_fetch_debug_backtrace treated the destructor
    // fiber frame as a dummy frame and skipped it — exception
    // traces from GC destructors lacked the
    // "[internal function]: gc_destructor_fiber()" frame
    // (destructors_004, oss-fuzz-471533782-001/002). Once, like
    // zend_post_startup; interned strings are already activated
    // by both callers of request_startup.
    GC_INIT.call_once(|| { crate::zend_gc::gc_init() });
    // `zend_activate` (Zend/zend.c:1070) calls zend_init_exception_op()
    // after zend_vm_init (1008): it fills EG(exception_op)[0..2] with
    // ZEND_HANDLE_EXCEPTION ops. Without it the throw path sets
    // EX(opline) = EG(exception_op) = zeros and the VM panics
    // dispatching opcode 0 with a NULL handler.
    crate::zend::zend_init_exception_op();
    // Round 18: `zend_activate` (Zend/zend.c:1070-1071) also calls
    // zend_init_call_trampoline_op() right after the exception op
    // (the #ifndef ZTS block). The harness wired the exception op
    // but missed this one, so EG(call_trampoline_op) stayed zeros
    // and the VM panicked dispatching the ZEND_CALL_TRAMPOLINE op
    // with a NULL handler — every __call trampoline test (8 .phpt:
    // preg_replace_callback_*_trampoline, spl trampoline tests,
    // tick_function_with_trampoline). Same per-request site as the
    // exception op above.
    crate::zend::zend_init_call_trampoline_op();
    // `zend_startup`'s function-pointer wiring (Zend/zend.c:992-1002).
    // Cross-module fn pointers need a transmute: each module has its
    // own layout-identical `zend_string` / `zend_execute_data` types.
    let compile_string_fn: unsafe fn(
        *mut s::zend_string,
        *const c_char,
        s::zend_compile_position,
    ) -> *mut s::zend_op_array = s::compile_string;
    c::zend_compile_string.set(Some(std::mem::transmute(compile_string_fn)));
    // Round 16: same for `zend_compile_file.get()` — the include/require
    // path (zend_execute.rs calls compile_filename, which calls
    // through this pointer). Without it the first `require` panics
    // on the None expect ("non-null function pointer").
    let compile_file_fn: unsafe fn(
        *mut s::zend_file_handle,
        ::core::ffi::c_int,
    ) -> *mut s::zend_op_array = s::compile_file;
    c::zend_compile_file.set(Some(std::mem::transmute(compile_file_fn)));
    // Round 16: wire `zend_fopen.get()` to php_fopen_wrapper_for_zend
    // (main/main.c: php_module_startup sets it; the harness never
    // calls php_module_startup). Without it the first
    // include/require panics on the None expect in zend_stream_open.
    let fopen_fn: unsafe fn(
        *mut mm::zend_string,
        *mut *mut mm::zend_string,
    ) -> *mut mm::FILE = mm::php_fopen_wrapper_for_zend;
    z::zend_fopen.set(Some(std::mem::transmute(fopen_fn)));
    // Round 16: wire `zend_resolve_path.get()` to php_resolve_path_for_zend
    // (zend_startup takes it from the utility functions,
    // main/main.c:2285; the harness never calls zend_startup).
    // Without it the first include/require panics on the None expect
    // in _php_stream_open_wrapper_ex (USE_PATH branch).
    let resolve_fn: unsafe fn(*mut mm::zend_string) -> *mut mm::zend_string =
        mm::php_resolve_path_for_zend;
    z::zend_resolve_path.set(Some(std::mem::transmute(resolve_fn)));
    // Round 509: the wiring above reset zend_compile_file.get() /
    // zend_resolve_path.get() to the base implementations, undoing the
    // phar MINIT hooks installed in phase 2. Re-install them:
    // phar_orig_compile_file.get() / phar_save_resolve_path already
    // hold the base pointers (the MINIT block reset the globals
    // to the base fns before hooking), so this only restores
    // the outer pointers, exactly C's post-MINIT state.
    {
        let phar_compile_fn: unsafe fn(
            *mut phar::zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut phar::zend_op_array = phar::phar_compile_file;
        c::zend_compile_file.set(Some(std::mem::transmute(phar_compile_fn)));
        let phar_resolve_fn: unsafe fn(
            *mut phar::zend_string,
        ) -> *mut phar::zend_string = phar::phar_resolve_path;
        z::zend_resolve_path.set(Some(std::mem::transmute(phar_resolve_fn)));
    }
    let execute_ex_fn: unsafe extern "C" fn(*mut e::zend_execute_data) = e::execute_ex;
    ea::zend_execute_ex.set(Some(std::mem::transmute(execute_ex_fn)));
    // Round 610: the resets above (zend_compile_file.get() to base +
    // phar re-install, zend_execute_ex.get() to execute_ex) run after
    // the xdebug MINIT site, undoing Xdebug's hooks. Re-install
    // them outermost, as in C (zend_startup_extensions runs
    // after zend_startup_modules, so xdebug_compile_file wraps
    // phar_compile_file — captured as old_compile_file.get() at
    // base_post_startup — and zend_execute_ex.get() is
    // xdebug_execute_ex, which the JIT check_support reads).
    if XDEBUG_HOOKS_INSTALLED.load(std::sync::atomic::Ordering::SeqCst) {
        let xdebug_compile_fn: unsafe extern "C" fn(
            *mut phar::zend_file_handle,
            ::core::ffi::c_int,
        ) -> *mut phar::zend_op_array =
            std::mem::transmute(xdebug_base::xdebug_compile_file as *const ());
        c::zend_compile_file.set(Some(std::mem::transmute(xdebug_compile_fn)));
        ea::zend_execute_ex.set(Some(std::mem::transmute(
            xdebug_base::xdebug_execute_ex as *const (),
        )));
    }
    // Round 17: `gc_collect_cycles.get()` (Zend/zend.c:1006, in
    // zend_startup) — the harness never calls zend_startup, so the
    // pointer stayed None and gc_possible_root_when_full panicked
    // ("non-null function pointer") whenever the GC threshold was
    // hit (the zend_gc.rs:1904 panics in the .phpt baseline, e.g.
    // count_recursive_stack_limit). With GC actually running, cycle
    // collection now happens — destructor ordering on cycles may
    // shift e2e outputs; the full suite will tell.
    // Round 614: xdebug gcstats MINIT (mode gcstats) already
    // replaced gc_collect_cycles.get() with its wrapper, capturing the
    // then-None pointer as xdebug_old_gc_collect_cycles.get(); in C
    // zend_startup wires the base pointer before extension
    // MINIT. Preserve the wrapper and give it the base pointer
    // instead of overwriting it (gcstats report rows were lost).
    if (*crate::zend_gc::gc_collect_cycles.as_ptr()).is_none() {
        crate::zend_gc::gc_collect_cycles.set(Some(crate::zend_gc::zend_gc_collect_cycles));
    } else if php_c2rust_xdebug::ext_xdebug_gcstats_gc_stats::xdebug_old_gc_collect_cycles.get()
        .is_none()
    {
        php_c2rust_xdebug::ext_xdebug_gcstats_gc_stats::xdebug_old_gc_collect_cycles.set(Some(crate::zend_gc::zend_gc_collect_cycles));
    }
    // Round 14 (rest): mirror main/main.c `php_module_startup` for
    // ticks — `php_startup_ticks` (llist_init of PG(tick_functions),
    // Once: re-init would leak) and wire the executor's
    // `zend_ticks_function.get()` hook to the real `php_run_ticks` (the
    // ZEND_TICKS opcode handler in zend_execute.rs calls it when
    // set; without this `declare(ticks=1)` silently never fires).
    // `php_deactivate_ticks` (llist_clean) runs at the end of
    // run_script, mirroring RSHUTDOWN.
    static TICKS_INIT: Once = Once::new();
    TICKS_INIT.call_once(|| {
        mt::php_startup_ticks();
    });
    let run_ticks_fn: unsafe fn(::core::ffi::c_int) = mt::php_run_ticks;
    z::zend_ticks_function.set(Some(std::mem::transmute(run_ticks_fn)));
    // Round 526: pcntl RINIT (zm_activate_pcntl), per request,
    // right after the ticks wiring: it registers
    // pcntl_signal_dispatch as a tick function (php_add_tick_
    // function needs PG(tick_functions) initialised by
    // php_startup_ticks above; request_tail's
    // php_deactivate_ticks clears the list each request, like
    // C's RSHUTDOWN pair) and inits the php_signal_table hash +
    // async_signals/last_error/num_signals globals.
    #[cfg(unix)]
    {
        let result = pcntl::zm_activate_pcntl(0, PCNTL_MODULE_NUMBER);
        assert_eq!(result, pcntl::SUCCESS);
    }
    // (Round 19: the zend_printf_to_smart_str /
    // zend_printf_to_smart_string wiring that used to live here
    // moved up above the php_init_config Once — php_init_config
    // needs zend_printf_to_smart_string wired first.)
    // (Round 27: the zend_getenv.get() wiring that used to live here
    // moved up above the php_init_config Once for the same
    // reason — a ${VAR} in a -d pair or php.ini line aborted
    // startup on the None expect; see the note up there.)
    // Round 18: `zend_startup` (Zend/zend.c:961) also sets `zend_printf`
    // itself from the utility table (`zuf.printf_function = php_printf`,
    // main/main.c:2274). The harness wired zend_printf_to_smart_str
    // (round 8) but never zend_printf, so highlight_string() /
    // show_source() panicked on the None expect in zend_highlight
    // (8 .phpt). Same signature, no transmute needed.
    z::zend_printf = Some(crate::main_printf::php_printf);
    // Round 18: `zend_startup` (Zend/zend.c:967-968) also wires
    // `zend_stream_open_function.get()` (zuf.stream_open_function =
    // php_stream_open_for_zend, main/main.c:2281) and
    // `zend_message_dispatcher_p.get()` (zuf.message_handler =
    // php_message_handler_for_zend, main/main.c:2283). The harness
    // wired neither, so include/require and highlight_file opened
    // streams through the zend_fopen.get() fallback — which fails for
    // fopencookie streams (fstat on fileno -1 makes
    // zend_stream_fixup fail silently: fopencookie include read
    // nothing) and for data: URLs in highlight_file — and the
    // "Failed opening '%s' for highlighting / for inclusion"
    // warnings never fired (zend_message_dispatcher no-ops when
    // the pointer is NULL). The stream_open fn needs a transmute
    // (per-module zend_file_handle copies); the message handler
    // takes plain (zend_long, *const c_void), so it does not.
    let stream_open_fn: unsafe extern "C" fn(*mut mm::zend_file_handle) -> mm::zend_result =
        mm::php_stream_open_for_zend;
    z::zend_stream_open_function.set(Some(std::mem::transmute(stream_open_fn)));
    z::zend_message_dispatcher_p.set(Some(mm::php_message_handler_for_zend));
    // Round 11: mirror `zend_startup` (Zend/zend.c) calling
    // `zend_startup_system_id()` — it inits the MD5 context that
    // the real `zend_add_system_entropy` ((*zend_system_id.as_ptr()).c, landed
    // this round; the round-10 hand-written no-op is deleted) feeds.
    // Must run BEFORE zend_optimizer_startup below:
    // `zend_func_info_startup` calls `zend_add_system_entropy`
    // via `zend_get_op_array_extension_handle`, and the context
    // must be initialized by then.
    static SYSTEM_ID_INIT: Once = Once::new();
    SYSTEM_ID_INIT.call_once(|| {
        crate::zend_system_id::zend_startup_system_id();
    });
    // Round 10: mirror `zend_startup` (Zend/zend.c:1081) calling
    // `zend_optimizer_startup()` — it runs `zend_func_info_startup()`
    // (Zend/Optimizer/zend_func_info.c, landed this round), which
    // builds the function-signature database the DFA/SCCP passes
    // read. Once-only: it no-ops on repeat calls (rid != -1).
    // `zend_get_resource_handle` ((*zend_extensions.as_ptr()).rs) only bumps a
    // static counter, so no executor state is needed here.
    static OPTIMIZER_INIT: Once = Once::new();
    OPTIMIZER_INIT.call_once(|| {
        let result = opt::zend_optimizer_startup();
        assert_eq!(result, opt::SUCCESS);
    });
    // Round 517: start the real OPcache accelerator (ecosystem
    // sweep H1: opcache.enable_cli=1 left it "not properly started",
    // Twig cache tests; under -S it was likewise never up, while the
    // oracle runs it by default there). Mirror C's sequence
    // (main/main.c:2387-2428): the module MINIT registers the Zend
    // extension (zm_startup_zend_accelerator ->
    // start_accel_extension), zend_startup_extensions() runs
    // accel_startup (globals ctor, zend_jit_init no-op, ini table
    // registration reading configuration_hash.get(), the enable_cli CLI
    // check, zend_post_startup_cb = accel_post_startup), then
    // zend_post_startup() dispatches accel_post_startup (SHM,
    // compile/stream/resolve hooks over the phar hooks installed by
    // the wiring above, chdir/file-function overrides, blacklist,
    // SHM interned strings, preload, inheritance-cache hooks).
    // Only the cb dispatch of zend_post_startup is mirrored: its
    // gc_init/zend_call_stack_init/startup_done/global_map_ptr_last
    // effects already live elsewhere in the harness (round 510).
    // Once per process, at the end of the module-startup region:
    // the registry, ini system, function table and compile pointers
    // accel_startup/post_startup need are all up, and the -S
    // server's module-startup-only pass runs it before listening,
    // like C. With opcache.enable_cli=0 on the CLI (the default)
    // accel_startup takes the zps_startup_failure path and nothing
    // is hooked — byte-for-byte the old behaviour, now produced by
    // the real code instead of the round-22 hand-set failure reason.
    // Round 549: freeze the observer fcall_init list
    // (zend_observer_post_startup, Zend/zend_observer.c; C calls it
    // in php_module_startup after zend_startup_modules /
    // zend_startup_extensions, main/main.c:2418). The harness
    // mirrored zend_observer_startup (round 21) but never the
    // post_startup, so zend_observer_fcall_op_array_extension.get()
    // stayed -1 and no fcall observer ever fired — invisible until
    // ext/zend_test landed as a shared cdylib this round and its
    // observer_* suite (59 tests) showed begin/end handlers
    // registered in MINIT (start_now load, round 519) never
    // running, while fiber observers (separate lists, no
    // post_startup gate) fired. Once per process like C: it
    // allocates the op_array/internal-function extension handles
    // and bumps every internal function's T by one for the
    // prev_observed_frame slot; with no observer registered it is
    // a no-op, so non-observer runs are unchanged.
    static OBSERVER_POST_STARTUP: Once = Once::new();
    OBSERVER_POST_STARTUP.call_once(|| {
        ob::zend_observer_post_startup();
        // C's next step (main/main.c:2421): allocate the internal
        // functions' run_time_cache the observer handler slots live
        // in. Without it the first observed internal call
        // (array_sum in the probe) segfaulted reading its handler
        // slot; a no-op when no internal-function extension handle
        // was allocated.
        ze::zend_init_internal_run_time_cache();
        // The harness runs init_executor (EG(active)=1) before the
        // MINIT region, where C has EG(active)=0 until
        // zend_activate. zend_register_functions therefore took
        // its runtime branch and gave every internal function an
        // arena run_time_cache of the then-reserved size — 0 bytes
        // before any observer registered — instead of NULL, so
        // zend_init_internal_run_time_cache above skipped them all
        // (non-NULL) and the observer handler slot read whatever
        // the compiler later wrote over that heap address
        // (segfault on the first internal call inside a user
        // function; measured). Force-assign every internal
        // function a slot from the block init just allocated
        // (sized by the same function count, so capacity holds),
        // mirroring the C assignment loop without its NULL check.
        // Later requests re-register internal functions with the
        // reserved size already non-zero, so their arena slots
        // are real and this Once does not run again.
        if crate::zend_type_core::ptr_is_present((*c::compiler_globals.as_ptr()).internal_run_time_cache.is_null()) {
            let rt_size = ze::zend_internal_run_time_cache_reserved_size();
            let mut ptr = (*c::compiler_globals.as_ptr()).internal_run_time_cache as *mut u8;
            let end = ptr.add((*c::compiler_globals.as_ptr()).internal_run_time_cache_size as usize);
            let mut assign = |table: *mut h::HashTable, ptr: &mut *mut u8| {
                if crate::zend_type_core::ptr_is_absent(table.is_null()) || crate::zend_type_core::ptr_is_absent((*table).c2rust_unnamed.arData.is_null()) {
                    return;
                }
                for i in 0..(*table).nNumUsed as isize {
                    let bucket = (*table).c2rust_unnamed.arData.offset(i);
                    if (*bucket).val.u1.type_info == z::IS_UNDEF as u32 {
                        continue;
                    }
                    let zif = (*bucket).val.value.ptr as *mut api::zend_internal_function;
                    if crate::zend_type_core::ptr_is_absent(zif.is_null()) || crate::zend_type_core::value_is_not_one((*zif).type_0) {
                        continue;
                    }
                    assert!((*ptr).add(rt_size) <= end, "internal RTC overflow");
                    (*zif).run_time_cache__ptr = *ptr as *mut *mut std::ffi::c_void;
                    *ptr = (*ptr).add(rt_size);
                }
            };
            assign(
                std::mem::transmute((*c::compiler_globals.as_ptr()).function_table),
                &mut ptr,
            );
            let classes: *mut h::HashTable =
                std::mem::transmute((*c::compiler_globals.as_ptr()).class_table);
            if crate::zend_type_core::ptr_is_present(classes.is_null()) && crate::zend_type_core::ptr_is_present((*classes).c2rust_unnamed.arData.is_null()) {
                for i in 0..(*classes).nNumUsed as isize {
                    let bucket = (*classes).c2rust_unnamed.arData.offset(i);
                    if (*bucket).val.u1.type_info == z::IS_UNDEF as u32 {
                        continue;
                    }
                    let ce = (*bucket).val.value.ptr as *mut api::zend_class_entry;
                    if crate::zend_type_core::ptr_is_present(ce.is_null()) {
                        assign(&raw mut (*ce).function_table as *mut h::HashTable, &mut ptr);
                    }
                }
            }
        }
        // First request: zend_activate's reset (above) ran before
        // this allocation existed, so clear the fresh block here;
        // later requests reset at the activate site.
        ze::zend_reset_internal_run_time_cache();
        // Round 610: xmlreader/ffi MINIT chain
        // zend_post_startup_cb.get() to their fixup_temporaries,
        // which the harness save/restores away around MINIT
        // (see those sites) on the assumption it is a non-ZTS
        // no-op. It is not once an fcall observer exists:
        // the fixup bumps T on the static frameless entries
        // (XMLReader::open/XML, FFI::new/cast/type) for the
        // prev_observed_frame slot, and without it the slot
        // overwrites the last argument zval (measured:
        // XMLReader::XML source string zeroed under Xdebug
        // develop mode). Run both fixups here, once, after
        // observer handles are allocated, mirroring C's
        // zend_post_startup dispatch order.
        let _ = xr::xmlreader_fixup_temporaries();
        let _ = ffi::ffi_fixup_temporaries();
    });
    static OPCACHE_STARTUP: Once = Once::new();
    OPCACHE_STARTUP.call_once(|| {
        // Round 610: register the Xdebug Zend extension
        // before OPcache so [Zend Modules] lists Xdebug
        // first, as the oracle does with zend_extension=
        // xdebug.so. startup/shutdown are nulled in the
        // registered copy: the harness runs the lifecycle
        // manually (see the xdebug MINIT site), so
        // zend_startup_extensions must not call
        // xdebug_zend_startup (it would zend_startup_module
        // a second registration). statement_handler and
        // op_array_ctor stay wired.
        let mut xdebug_ext = *xdebug::zend_extension_entry;
        xdebug_ext.startup = None;
        xdebug_ext.shutdown = None;
        ze::zend_register_extension(
            std::mem::transmute(&raw mut xdebug_ext),
            std::ptr::null_mut(),
        );
        accel::start_accel_extension();
        ze::zend_startup_extensions();
        // Round 605: mirror php_module_startup's tail order
        // (main/main.c:2409-2425): zend_disable_functions, then
        // zend_finalize_system_id, then zend_post_startup
        // (accel_post_startup reads the id for the file cache
        // path/log). The harness only ran startup_system_id, so
        // zend_system_id.get() stayed all-zero and every file-cache
        // path collapsed to the cache directory itself
        // (gh17733). disable_functions must be applied before
        // finalize so the function-table entropy differs per
        // disabled set; the per-request disable in
        // run_script_inner stays (table rebuilt per request).
        let mut df: *mut c_char = core::ptr::null_mut();
        let _ = ini::cfg_get_string(
            b"disable_functions\0".as_ptr() as *const c_char,
            &mut df,
        );
        // Suppress the "Cannot disable function exit()"
        // warning here: the per-request disable in
        // run_script_inner emits it once, as C's single
        // module-startup call does (disabling_exit.phpt).
        let saved_error_reporting = (*ea::executor_globals.as_ptr()).error_reporting;
        (*ea::executor_globals.as_ptr()).error_reporting = 0;
        api::zend_disable_functions(df);
        (*ea::executor_globals.as_ptr()).error_reporting = saved_error_reporting;
        crate::zend_system_id::zend_finalize_system_id();
        // Round 557: preloading runs for real. The translated
        // accel_post_startup (zend_post_startup_cb.get() below) calls
        // accel_finish_startup, which runs the preload script in
        // its own php_request_startup/php_request_shutdown cycle
        // (accel_finish_startup_preload, forking to preload_user
        // first when root on a non-CLI SAPI) and appends the
        // preloaded classes/functions to the compiler tables via
        // preload_load. Round 517 nulled the directive here with
        // a warning because that cycle segfaulted over the
        // harness lifecycle; the state save/restore around the
        // cb below is what makes the cycle survivable now.
        let preloading = crate::zend_type_core::ptr_is_present((*accel::accel_globals.as_ptr()).accel_directives.preload.is_null())
            && *(*accel::accel_globals.as_ptr()).accel_directives.preload != 0;
        if preloading {
            // Round 557: php_module_startup collects the module
            // RINIT/RSHUTDOWN handler arrays after the MINITs
            // (main/main.c, zend_collect_module_handlers); the
            // harness never did, so the preload cycle's
            // php_request_startup dereferenced a NULL
            // module_request_startup_handlers in
            // zend_activate_modules (measured segfault). Collect
            // them here, only when preloading will actually run
            // that cycle, so non-preload requests keep the exact
            // old state.
            api::zend_collect_module_handlers();
            // Round 557: C sets module_initialized=true before
            // zend_post_startup (main/main.c:2426) while
            // module_startup stays true to the end of
            // php_module_startup, so preload errors say
            // "PHP Startup" and the error cb's fatal tail bails
            // to accel_preload's catch instead of aborting in
            // zend_error_noreturn_unchecked (measured, missing
            // preload file). The harness's combined flip runs
            // after this Once, too late for the cycle.
            mm::php_harness_set_module_initialized();
            // Round 557: startup_done before the preload cycle
            // (see php_harness_set_startup_done) — without it
            // ce-cache map_ptr slots allocated during preloading
            // collide with the persist-allocated static-members
            // slots of preloaded classes.
            z::php_harness_set_startup_done();
            // Round 557: the preload script's echo goes through
            // zend_write.get() -> php_output_write -> the preload
            // ub_write (fwrite to stdout) in C, where zend_write.get()
            // is wired at zend_startup. The harness wires it at
            // the per-request boundary below, after this Once,
            // so it was still NULL here and ZEND_ECHO panicked
            // on the null function pointer (measured). Wire it
            // now; the boundary re-wires the same value.
            zend_write.set(Some(mo::php_output_write));
        }
        if let Some(cb) = z::zend_post_startup_cb.get() {
            z::zend_post_startup_cb.set(None);
            // Round 557: fatal backtraces are suppressed for the
            // harness startup sequence (C runs it with
            // EG(active)==0), but the preload cycle is a real
            // request with EG(active)==1 — the oracle prints
            // "Stack trace: #0 {main}" for a missing preload
            // file. Lift the suppression for the cb only.
            let suppress = SUPPRESS_FATAL_BACKTRACE
                .swap(false, std::sync::atomic::Ordering::SeqCst);
            let result = cb();
            SUPPRESS_FATAL_BACKTRACE
                .store(suppress, std::sync::atomic::Ordering::SeqCst);
            if result != z::SUCCESS {
                // Round 557: php_module_startup returns FAILURE
                // when zend_post_startup does (main/main.c:2428)
                // and the SAPI exits 1 — a missing/unparseable/
                // throwing preload script is a startup failure
                // with the error already displayed (measured
                // oracle rc 1 for all three). Flush C stdio
                // (the preload ub_write is fwrite) and exit the
                // same way instead of panicking on the assert
                // this replaces.
                libc::fflush(std::ptr::null_mut());
                std::process::exit(1);
            }
            if preloading {
                // Round 557: the preload cycle ran a whole
                // php_request_startup/php_request_shutdown inside
                // module startup, leaving EG post-shutdown
                // (objects_store buckets freed, symbol table
                // destroyed, EG function/class tables NULL —
                // accel_finish_startup_preload nulls those two
                // itself). In C the first real request then runs
                // php_request_startup -> zend_activate, which
                // re-initializes all of it; the harness ran its
                // zend_activate mirror at the top of this
                // request_startup, before the cycle, so mirror
                // zend_activate (Zend/zend.c) again here:
                // gc_reset, init_compiler, init_executor (which
                // re-aliases EG tables to the compiler tables
                // preload_load appended to, re-inits the objects
                // store — without it the first `new` after
                // preloading segfaulted in zend_objects_new on
                // NULL buckets, measured — and records the
                // persistent counts including the preloaded
                // entries), startup_scanner, the permanent
                // map_ptr memset (preloaded classes' static
                // properties lazily re-init from defaults), and
                // the internal-RTC/observer resets.
                gc_reset();
                c::init_compiler();
                ea::init_executor();
                s::startup_scanner();
                if (*c::compiler_globals.as_ptr()).map_ptr_last != 0
                    && crate::zend_type_core::ptr_is_present((*c::compiler_globals.as_ptr()).map_ptr_real_base.is_null())
                {
                    std::ptr::write_bytes(
                        ((*c::compiler_globals.as_ptr()).map_ptr_real_base
                            as *mut *mut std::ffi::c_void)
                            .add(z::zend_map_ptr_static_size.get()),
                        0u8,
                        (*c::compiler_globals.as_ptr()).map_ptr_last,
                    );
                }
                ze::zend_reset_internal_run_time_cache();
                ob::zend_observer_activate();
            } else {
                // Round 557: without preloading the cb still ran
                // accel_finish_startup; restore the EG table
                // alias the harness's init_executor established
                // (see the preloading arm above).
                (*ea::executor_globals.as_ptr()).function_table =
                    std::mem::transmute((*c::compiler_globals.as_ptr()).function_table);
                (*ea::executor_globals.as_ptr()).class_table =
                    std::mem::transmute((*c::compiler_globals.as_ptr()).class_table);
            }
        }
    });
    // Round 517: per-request accelerator re-arm. C installs the
    // hooks once at post_startup and runs the RINIT per request;
    // the harness rebuilds the function table and resets the
    // compile/resolve/stream pointers (wiring above) every request,
    // so when the accelerator is up the outer hooks and the
    // chdir/file-function overrides must be re-installed on the
    // fresh table (the accelerator_orig_* pointers saved at
    // post_startup still hold the phar/base implementations, which
    // is exactly the chain C has). Then the RINIT
    // (zm_activate_zend_accelerator: request_time, restart check,
    // SHM reader enter, pcre-cache reset) and the extension
    // activate hook, in C's zend_activate order (extensions first,
    // then module RINITs — accel_activate only memsets the preload
    // run-time cache, so the order is unobservable here).
    // Round 605: switch to request interned storage for the
    // RINIT/execution phase (see request_startup top), and do
    // not run the per-request re-arm during module-startup-
    // only: the -S master took the OPcache reader lock there
    // with no matching post-deactivate, workers forked with
    // counted=true but no fcntl lock, and opcache_reset's
    // restart stayed blocked until the master served (gh8739).
    if !MODULE_STARTUP_ONLY.load(std::sync::atomic::Ordering::SeqCst) {
        crate::zend_string::zend_interned_strings_switch_storage(true);
    }
    if accel::accel_startup_ok.get()
        && !MODULE_STARTUP_ONLY.load(std::sync::atomic::Ordering::SeqCst)
    {
        {
            let compile_fn: unsafe extern "C" fn(
                *mut accel::zend_file_handle,
                ::core::ffi::c_int,
            ) -> *mut accel::zend_op_array = accel::persistent_compile_file;
            c::zend_compile_file.set(Some(std::mem::transmute(compile_fn)));
            let stream_open_fn: unsafe fn(
                *mut accel::zend_file_handle,
            ) -> accel::zend_result = accel::persistent_stream_open_function;
            z::zend_stream_open_function.set(Some(std::mem::transmute(stream_open_fn)));
            let resolve_fn: unsafe fn(
                *mut accel::zend_string,
            ) -> *mut accel::zend_string = accel::persistent_zend_resolve_path;
            z::zend_resolve_path.set(Some(std::mem::transmute(resolve_fn)));
            accel::accel_override_chdir();
            oc::zend_accel_override_file_functions();
            // Round 557: the harness rebuilt fresh compiler
            // tables for this request; re-append the preloaded
            // classes/functions preload_load put in the first
            // request's tables (no-op on the first request and
            // without a preload script).
            accel::accel_preload_reload_tables();
            accel::accel_extension_activate();
            let result = accel::zm_activate_zend_accelerator(0, OPCACHE_MODULE_NUMBER);
            assert_eq!(result, accel::SUCCESS);
        }
    }
    // Round 68: mirror the end of C's php_module_startup
    // (main/main.c:2426-2497): `module_initialized = true`, then the
    // deprecated/removed-directive check ("Check for deprecated
    // directives"), which reads the php.ini / -d values from
    // configuration_hash.get() (filled by php_init_config above). It used
    // to run in run_script_inner after the -d loop — i.e. after
    // request startup had begun (during_request_startup=true, the
    // capture cleared) — so under -S a removed directive killed the
    // FIRST REQUEST (200 with the fatal in the body, the server kept
    // listening) instead of exiting 1 at startup like the oracle,
    // the allow_url_include deprecation landed in EVERY response
    // body instead of once on the console, and with
    // display_startup_errors=0 the fatal was hidden (C shows it:
    // at the check point during_request_startup is still false, so
    // the display condition's (module_initialized &&
    // !during_request_startup) arm holds). The check belongs here,
    // at the end of the module-startup region: after INI_INIT and
    // the MINITs (C runs it after zend_post_startup), before the
    // per-request boundary below. php_harness_module_startup_done()
    // mirrors main.c:2426 (module_initialized = true just before
    // the check); the boundary below calls it again (idempotent).
    // The E_CORE_ERROR bailout lands in run_script_inner's catch
    // (rc 1, STARTUP_PHASE) on the CLI, and in
    // server_module_startup's bailout (exit 1) under -S — EG(bailout)
    // is NULL at server start, so without that the fatal tail would
    // return normally and the server would listen.
    mm::php_harness_module_startup_done();
    check_deprecated_removed_directives();
    // Round 60: in server mode, restore the errno saved at the top
    // of this function. C runs everything above (the module-startup
    // Onces — locale, ini config, ini registration, MINITs) once
    // at process startup, before the server ctor's second
    // zend_signal_init leaves errno == EINVAL, so a request never
    // sees their errno side effects: LOCALE_INIT's setlocale fails
    // the missing locale-archive open with ENOENT, and the ini
    // OnUpdate* handlers zero errno (zend_ini_parse_quantity
    // zeroes it before strtoll — the last zeroer is a module's ini
    // registration, e.g. pcre's OnUpdateBacktrackLimit, which runs
    // long after INI_INIT). The harness runs all of it lazily on
    // the first request instead, and the clobbering left a fresh
    // -S server's first request with errno 0 — absolute-path
    // directory opens then warned "Success" instead of C's
    // "Invalid argument" (relative paths re-set EINVAL later in
    // the open path, so only the absolute ones showed it; the
    // second and later requests were already right, the Onces
    // being one-shot). The CLI keeps the clobbering: C's do_cli
    // parses ini after signal startup and before the first
    // statement, so its first statement sees errno 0 (round 52).
    // Placed here, at the module-startup / request-startup
    // boundary below: everything below is per-request work whose
    // errno effects are C-faithful and must be kept.
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 552: php-cgi FastCGI is the same long-lived
        // shape (module startup before the accept loop).
        {
            *libc::__errno_location() = saved_errno;
        }
    }
    // Round 67: server module-startup-only call (see
    // server_module_startup): the -S server runs the
    // module-startup region at process start, before the banner,
    // so return here — the per-request boundary below (capture
    // clear, php_output_activate, sapi_activate, timeout arming)
    // is per request and must not run at server start. The first
    // request re-enters with the flag clear and runs the whole
    // function; the Onces above skip.
    // Round 510: capture the fixed map_ptr base the first time a
    // module-startup region ends — here, which is both the -S
    // server's module-startup-only return and the first CLI/lib
    // request's per-request boundary. This is C's
    // zend_post_startup recording global_map_ptr_last after
    // php_module_startup; later requests restore to it (top of
    // this function) and must not move it, however many map_ptr
    // slots their re-run MINITs allocate above it.
    {
        let mut base = MAP_PTR_LAST_BASE.lock().unwrap();
        if *base == 0 {
            *base = (*c::compiler_globals.as_ptr()).map_ptr_last;
            z::php_harness_post_startup_map_ptr(*base);
        }
    }
    if MODULE_STARTUP_ONLY.load(std::sync::atomic::Ordering::SeqCst) {
        // Round 620: snapshot the registration tables for the
        // fast requests that follow (long-lived SAPIs only).
        capture_registration_snapshot();
        return;
    }
    // Round 620: registration short-circuit ends at the
    // boundary — user code registers normally from here.
    FAST_REGISTRATION.store(false, std::sync::atomic::Ordering::Relaxed);
    // Round 49: the per-request boundary. Everything above is
    // module startup (INI_INIT, MINITs — C's php_module_startup,
    // once per process, whose output goes to the process's
    // stdout/stderr, never into a response); everything below is
    // request startup (C's php_request_startup, per request).
    // Three things happen here, in C's order:
    // (a) The capture is cleared. It must start empty for the
    // request — the -S server reuses it as the response body —
    // but the clear has to sit AFTER the module-startup output
    // (a `-d auto_detect_line_endings=on` deprecation fires once,
    // at INI registration, and the oracle never puts it in a
    // -S response) and BEFORE sapi_activate() (whose post_max_size
    // warning belongs in the response body). Round 25 had the
    // clear after request_startup, which dropped the warning too.
    OUTPUT.lock().unwrap().clear();
    // (b) Module startup ends here (moved up from the end of this
    // function): php_harness_module_startup_done() flips
    // module_startup off, so php_verror attributes the request
    // phase to "PHP Request Startup", not "PHP Startup" — the
    // post_max_size warning fires below, in sapi_activate().
    mm::php_harness_module_startup_done();
    // (c) Request startup begins: PG(during_request_startup) = 1
    // (main/main.c:1920). The harness never set it — the
    // translated php_request_startup does, but the harness mirrors
    // request startup here and never calls it — so php_verror
    // attributed startup warnings to "Unknown" (multipart) or
    // nothing (urlencoded, which bypassed php_verror entirely
    // before round 49). Cleared at the top of eval_code_unit_full,
    // mirroring php_execute_script (main/main.c:2634).
    (*mm::core_globals.as_ptr()).during_request_startup = true;
    // Per request (mirrors php_request_startup, main/main.c:1922):
    // reset the output globals and the handler stack.
    mo::php_output_activate();
    zend_write.set(Some(mo::php_output_write));
    // Round 50: the output layer is active from here (see
    // OUTPUT_ACTIVE) — errors from here on go into the capture
    // (the response under -S) until request_tail closes it.
    OUTPUT_ACTIVE.store(true, std::sync::atomic::Ordering::SeqCst);
    // Round 17: sapi_activate (main/SAPI.c:436) — init the headers
    // llist, send_default_content_type=1, http_status_line/mimetype
    // NULL, headers_sent=0, proto_num=1000. Per request, like C.
    // (Round 13 hardwired headers_sent=1 in OUTPUT_INIT above
    // because php_header called the sapi_send_headers abort stub
    // on first output; the stub is now a faithful implementation,
    // so the hardwire is gone and header() works before output —
    // see zend_alloc_shim.rs.)
    // Round 49: sample whether sapi_activate() wrote anything
    // (see STARTUP_OUTPUT_SENT) — the post_max_size warning is
    // the only output it can produce, and C sends the headers on
    // it, which the X-Powered-By block below must know about.
    let output_before_sapi = OUTPUT.lock().unwrap().len();
    crate::zend_alloc_shim::sapi_activate();
    STARTUP_OUTPUT_SENT.store(
        OUTPUT.lock().unwrap().len() > output_before_sapi,
        std::sync::atomic::Ordering::SeqCst,
    );
    // Round 48: zend_signal_activate + zend_set_timeout
    // (php_request_startup, main/main.c:1935-1943, translated in
    // main_main.rs:6064) — the harness never called either, so
    // set_time_limit()/max_execution_time never fired: the
    // ITIMER_PROF was armed by OnUpdateTimeout at runtime with
    // reset_signals=0, but no SIGPROF handler was ever installed
    // (the handler is installed once per request by
    // zend_set_timeout(..., 1) here), so the process died on the
    // default SIGPROF action (rc 155, "Profiling timer expired")
    // instead of the fatal "Maximum execution time ... exceeded"
    // (rc 255, probed). zend_signal_startup is C's do_cli
    // once-per-process call (sapi/cli/php_cli.c:1284) — it fills
    // global_orig_handlers (which activate copies into
    // handlers[]) and the signal mask, so it runs under a
    // process-wide Once here (lib tests share one process and
    // call request_startup directly). EG(timeout_seconds) is
    // already the ini default (30) here: INI_INIT above ran
    // first and OnUpdateTimeout at STARTUP stage only sets it,
    // no timer. A later -d max_execution_time re-arms via
    // OnUpdateTimeout at runtime (unset + set_timeout(value, 0))
    // with the handler already in place — the same as C, where
    // -d is parsed before php_request_startup. The tail disarms
    // (see request_tail).
    // Round 52: save/restore errno around zend_signal_startup().
    // glibc's sigaction wrapper leaves errno == EINVAL when the
    // translated startup queries the two NPTL-internal realtime
    // signals (32, 33) — even on a successful query (gdb
    // watchpoint, round 60: no failing syscall anywhere) — and
    // the translated startup installs handlers for all signals
    // 1..NSIG, so the call leaves errno == EINVAL (the sscanf
    // call runs at do_cli startup and errno is reset to 0 by a
    // later ini OnUpdateLong (zend_ini_parse_quantity zeroes
    // errno before strtoll, gdb watchpoint on the oracle) before
    // the first statement executes; the harness runs signal
    // startup AFTER INI_INIT, so nothing resets it, and the first
    // statement's errno-sensitive warning (include/require/
    // highlight_file/php_strip_whitespace of a directory, whose
    // _php_stream_fopen S_ISREG check fails without setting errno)
    // printed "Invalid argument" instead of the oracle's
    // "Success" (probed). Saving errno here makes the first
    // statement see the post-INI_INIT value, like C.
    let saved_errno = { *libc::__errno_location() };
    SIGNAL_STARTUP.call_once(|| zsig::zend_signal_startup());
    {
        *libc::__errno_location() = saved_errno;
    }
    zsig::zend_signal_activate();
    if (*mm::core_globals.as_ptr()).max_input_time == -(1 as ::core::ffi::c_int) as z::zend_long {
        ea::zend_set_timeout((*ea::executor_globals.as_ptr()).timeout_seconds, true);
    } else {
        ea::zend_set_timeout((*mm::core_globals.as_ptr()).max_input_time, true);
    }
    // Round 510: no map_ptr save here any more. The base was
    // captured once at the module-startup boundary above and is
    // fixed for the process (C's global_map_ptr_last); re-saving
    // the grown value here was the -S third-request fatal (see
    // the restore at the top of this function). Everything
    // allocated above the base in this request (re-run MINIT
    // slots, user classes/functions) is truncated away by the
    // next request_startup's restore.
    // Round 16: mirror the end of php_module_startup (which the
    // harness never calls) — php_harness_module_startup_done() used
    // to run here, but round 49 moved it up to the per-request
    // boundary above (before php_output_activate), so the post
    // warning in sapi_activate() already attributes to "PHP Request
    // Startup". It is idempotent, so no second call is needed.
    // Round 547: modules_activated follows C's
    // php_request_startup order (main/main.c:1925,1970): 0
    // during sapi_activate / php_hash_environment, 1 only after
    // zend_activate_modules (the RINIT block in
    // run_script_inner, where it is now set). The harness used
    // to set it here, at the end of request_startup — before
    // hash_environment — which made ext/session's rfc1867
    // upload-progress callback bail out on its
    // `if (PG(modules_activated)) return;` guard during CGI
    // multipart POST parsing (gh26085: no serializer warning).
    // php_log_err_with_severity timezone formatting
    // (bug60723) is unaffected: runtime error_log calls happen
    // after the RINIT block, with the flag set, like C.
    (*mm::core_globals.as_ptr()).modules_activated = false;
    // Round 19: reset EG(current_module) to NULL at the end of
    // request startup. In C it is NULL during the whole request
    // (executor_globals_ctor sets it; it is only non-NULL while a
    // module's MINIT runs): functions/classes created during the
    // request get module=NULL — e.g. a user enum's freshly created
    // cases()/from()/tryFrom() (zend_enum_register_funcs, called
    // from zend_do_link_class) carry no module, so ReflectionEnum
    // prints "<internal" with no ":standard" and getExtensionName()
    // is false. The harness left it pointing at the last module
    // registered above (standard), so every request-created
    // internal function was wrongly attributed to standard.
    // Must be LAST: the registrations above need current_module
    // set (round-13 rule).
    set_current_module(std::ptr::null_mut());
    }
}

// Round 14 (rest): the ce-cache (ZSTR_VALID_CE_CACHE) lives in
// CG(map_ptr), and C truncates CG(map_ptr_last) at request end
// (zend_deactivate restores the value zend_activate saved), so a
// class name's cached entry dies with its request. The harness
// never calls zend_activate/zend_deactivate, so map_ptr_last grew
// forever and a class name declared in one request (e.g. `class C`
// in end_to_end_json_minit_classes_constants) kept its cached
// entry into the next request — `new C()` in a later test returned
// the stale class (no hooks, "Undefined property"). Round 510:
// the base is captured once at the end of the first
// module-startup region and restored at every request_startup,
// mirroring C's fixed global_map_ptr_last (the previous
// re-save-every-request grew it until a user class's slot
// collided with an internal class's — `new Benchmark` resolving
// to Countable from the third -S request on). The value is only
// touched under the MM guard (request_startup runs inside
// run_script / the tests' _mm guard).
static MAP_PTR_LAST_BASE: std::sync::Mutex<usize> = std::sync::Mutex::new(0);


/// Compile `code` and run it, returning everything it `echo`ed.
/// Test entry point: the filename is `test.php` and a parse failure
/// panics, exactly like the old `run_script` in the test file.
/// Round 17: argv is just the script name (no trailing args).
/// Compile `code` ("test.php") and run it, returning the captured
/// stdout. NOTE: engine errors (warnings, deprecations, fatals) do
/// NOT land in the returned output here — `run_script_inner` only
/// installs `cli_error_cb` when `cli_mode` is true, and this wrapper
/// passes false, so errors go to real stderr via the default
/// callback. Tests that need error text in the output (e.g. the
/// date_sunrise deprecation notices) must use `run_script_named`
/// instead (round 24 lesson).
pub fn run_script(code: &str) -> Vec<u8> {
    let (out, _exit_code) =
        run_script_inner(code, "test.php", &[], false, &["test.php".to_string()], CliRunMode::Execute, false, None, None, false, None, false);
    out
    }

/// Compile `code` from `filename` and run it, returning the captured
/// output and a process exit code: 0 on success, 255 when the script
/// fails to compile or ends with an uncaught exception. Engine errors
/// go into the returned output (via `cli_error_cb`, interleaved in
/// execution order like the oracle's stdout), not to stderr.
/// `ini` applies `-d name=value` overrides after request
/// startup (via `apply_ini_entry` at ACTIVATE stage with force,
/// mirroring how the CLI applies -d in php_init_config). A failed
/// -d is silent, like the C CLI: unknown names are accepted and
/// invalid values fail inside their own on_modify (which warns).
/// Round 17: `argv` is the full request argv ([script path, args...]);
/// when empty it defaults to `[filename]`.
pub fn run_script_named(
    code: &str,
    filename: &str,
    ini: &[(&str, &str)],
    argv: &[String],
) -> (Vec<u8>, i32) {
    run_script_inner(code, filename, ini, true, argv, CliRunMode::Execute, false, None, None, false, None, false)
    }

/// Round 88: like `run_script_named`, but the code is raw user code
/// (-r) compiled AFTER_OPEN_TAG (see compile_string_path) — no
/// `<?php ` wrap, so `__COMPILER_HALT_OFFSET__` matches the oracle.
pub fn run_script_named_raw(
    code: &str,
    filename: &str,
    ini: &[(&str, &str)],
    argv: &[String],
) -> (Vec<u8>, i32) {
    run_script_inner(code, filename, ini, true, argv, CliRunMode::Execute, false, None, None, false, None, true)
    }

/// Round 40: like `run_script_named`, but the code is raw stdin
/// bytes (the CLI's no-file / `--` path): the script compiles
/// through the translated `zend_compile_file.get()` on an in-memory
/// stream (see `compile_bytes_via_file`), the path C's do_cli
/// takes for stdin (`zend_stream_init_fp` + `php_execute_script`),
/// instead of `zend_compile_string.get()`. The bytes are NOT decoded
/// as UTF-8 first — the bin passes them straight through, so
/// non-UTF-8 scripts (EUC-JP, ISO-8859-1) survive and the
/// multibyte filter converts them, and an empty stdin compiles
/// to an empty op_array instead of NULL (rc 0, not 255).
pub fn run_script_stdin(
    bytes: &[u8],
    ini: &[(&str, &str)],
    argv: &[String],
) -> (Vec<u8>, i32) {
    run_script_inner(
        "",
        "Standard input code",
        ini,
        true,
        argv,
        CliRunMode::Execute,
        false,
        Some(bytes),
        None,
        false,
        None,
        false,
    )
    }

/// Round 33: like `run_script_named`, but the code was read from a
/// real file (the CLI's `-f` path): the compile filename is the
/// file's real path (see `eval_code_unit`'s `resolve_filename`),
/// and the file compiles through the translated `zend_compile_file.get()`
/// (round 37: `open_file_for_scanning` detects the script encoding
/// and converts to the internal encoding before scanning).
/// Round 38: the `-S` server also uses this entry — C's
/// `php_cli_server_dispatch_script` / `dispatch_router` both run
/// `php_execute_script` on a filename handle with
/// `primary_script=1`, so served scripts (and the router) compile
/// the same way. The `-s`/`-w`/reflection/`--ini` snippet paths
/// keep `run_script_named` (unprobed there; the snippet's own
/// filename is unobservable).
/// Round 43: `chdir_to_script` is true for served scripts only —
/// C's dispatch_script chdirs to the served script's directory
/// (php_execute_script_ex, unless SAPI_OPTION_NO_CHDIR) while the
/// router dispatch sets NO_CHDIR and keeps the launch cwd; the
/// CLI's `-f` path passes false (do_cli always sets NO_CHDIR).
/// Round 542: `php -a` — one request running the readline
/// interactive shell (see CliRunMode::Interactive). `filename`
/// is php_self (the -f/positional file when one was opened, else
/// "Standard input code"); C opens the file but never executes
/// it in interactive mode (probed).
pub fn run_interactive_shell(
    filename: &str,
    ini: &[(&str, &str)],
    argv: &[String],
) -> (Vec<u8>, i32) {
    run_script_inner(
        "",
        filename,
        ini,
        true,
        argv,
        CliRunMode::Interactive,
        false,
        None,
        None,
        false,
        None,
        false,
    )
    }

/// Round 549: process-exit MSHUTDOWN for shared modules (see
/// zend_API::zend_shutdown_shared_modules). The php/php-cgi bins
/// call this after main's work and output printing, mirroring
/// C's php_module_shutdown at process exit; lib-test callers
/// never call it (their process runs many requests).
pub fn shared_module_shutdown() {
    api::zend_shutdown_shared_modules();
    }

pub fn run_script_file(
    code: &str,
    filename: &str,
    ini: &[(&str, &str)],
    argv: &[String],
    chdir_to_script: bool,
    // Round 43: the -S router decline target (see DeclineTarget) —
    // Some only for a router dispatch; None everywhere else.
    decline: Option<DeclineTarget<'_>>,
) -> (Vec<u8>, i32) {
    {
    run_script_inner(code, filename, ini, true, argv, CliRunMode::Execute, true, None, None, chdir_to_script, decline, false)
    }
}

/// Round 60: like `run_script_file`, but the file is compiled BY
/// NAME through the stream wrapper (see `compile_file_by_name`) —
/// the path C's `php_execute_script` takes for a filename handle
/// (`zend_stream_init_filename` + `php_execute_script_ex`), NOT
/// the pre-read code. Only for a -S router the dispatch could not
/// read: a missing router (the stream open fails ENOENT) or a
/// directory router (the S_ISREG sanity check in `_php_stream_fopen`
/// fails) both fail in `open_file_for_scanning` with C's warning +
/// fatal ("Failed to open stream: ..." + "Failed opening required
/// ...") in the response body at status 200 — the dispatch used to
/// answer 500 for both (probed). `filename` is the router path as
/// given on the command line (C's `server->router`): the fatal
/// names it verbatim, so a relative missing router prints the
/// relative path, not the docroot-joined one the dispatch resolved
/// for the read attempt. `chdir_to_script` is false: the router
/// dispatch sets SAPI_OPTION_NO_CHDIR.
pub fn run_script_file_by_name(
    filename: &str,
    ini: &[(&str, &str)],
    argv: &[String],
    decline: Option<DeclineTarget<'_>>,
) -> (Vec<u8>, i32) {
    run_script_inner(
        "",
        filename,
        ini,
        true,
        argv,
        CliRunMode::Execute,
        true,
        None,
        Some(filename.as_bytes()),
        false,
        decline,
        false,
    )
    }

/// Round 31: one `php -l` input: either a file the CLI could not
/// open (reported in argv order with the sticky rc) or a readable
/// source with its compile filename (C's cli_seek_file_begin
/// hands zend_compile_file.get() the realpath, so parse errors name the
/// absolute path) and its display name (C's php_self — the path as
/// given, or "Standard input code").
pub enum LintSource<'a> {
    OpenFailed { display: &'a str },
    Source { code: &'a [u8], compile_filename: &'a str, display: &'a str },
}

/// Round 31: what run_script_inner does after the shared request
/// setup (bailout, request_startup, -d loop, directive checks,
/// $argv). Execute is the normal path (lib tests + the CLI's -r /
/// file / stdin runs); the other three are CLI-only modes that
/// share the setup but never compile-and-execute user code.
enum CliRunMode<'a> {
    Execute,
    Lint { sources: &'a [LintSource<'a>] },
    IniDiff,
    DisplayIniMain,
    /// Round 32: `php -B/-R/-F/-E` (PROCESS_STDIN, php_cli.c:997):
    /// begin code once, then per stdin line set $argn/$argi and
    /// eval the run code (or execute the -F file per line), then
    /// end code once. Owned Strings: the pieces come from scan C
    /// (argv strings / a file read by the bin), not from borrowed
    /// sources. `file` is (path, contents) — the bin already
    /// checked the file opens (C opens it at startup,
    /// php_cli.c:897).
    ProcessStdin {
        begin: Option<String>,
        run: Option<String>,
        file: Option<(String, String)>,
        end: Option<String>,
    },
    /// Round 542: `php -a` (interactive shell, php_cli.c:874-960):
    /// banner, cli_register_file_handles (in the shared setup),
    /// then cli_shell_callbacks.cli_shell_run() — readline's
    /// readline_shell_run — inside the request.
    Interactive,
}

/// Round 31: `php -l` — lint each source in ONE request (C's
/// do_cli lints all files in a single request; the startup
/// deprecations fire once, not once per file). Returns the
/// combined output and the sticky exit code: 0 when every source
/// linted clean, 255 when the last failure was a parse error, 1
/// when it was an unopenable file (C's do_repeat loop overwrites
/// the code per failure and never resets it on success).
pub fn lint_sources(
    sources: &[LintSource],
    ini: &[(&str, &str)],
    argv: &[String],
) -> (Vec<u8>, i32) {
    run_script_inner(
        "",
        "Standard input code",
        ini,
        true,
        argv,
        CliRunMode::Lint { sources },
        false,
        None,
        None,
        false,
        None,
        false,
    )
    }

/// Round 31: `php --ini=diff` — print the INI entries whose
/// current value differs from the compiled-in default.
pub fn print_ini_diff(ini: &[(&str, &str)], argv: &[String]) -> (Vec<u8>, i32) {
    run_script_inner("", "Standard input code", ini, true, argv, CliRunMode::IniDiff, false, None, None, false, None, false)
    }

/// Round 31: `php --ri main` — print the Core (module 0) ini
/// table via the translated display_ini_entries(NULL).
pub fn print_ini_entries_main(ini: &[(&str, &str)], argv: &[String]) -> (Vec<u8>, i32) {
    run_script_inner(
        "",
        "Standard input code",
        ini,
        true,
        argv,
        CliRunMode::DisplayIniMain,
        false,
        None,
        None,
        false,
        None,
        false,
    )
    }

/// Round 32: `php -B/-R/-F/-E` — process stdin line by line in ONE
/// request (C's do_cli PROCESS_STDIN case, php_cli.c:997-1052).
pub fn process_stdin(
    begin: Option<&str>,
    run: Option<&str>,
    file: Option<(&str, &str)>,
    end: Option<&str>,
    ini: &[(&str, &str)],
    argv: &[String],
) -> (Vec<u8>, i32) {
    unsafe {
    // Round 33: the -F file is the script file (C opens it via
    // cli_seek_file_begin, so php_self/script_filename are the
    // file path); without -F the filename is the stdin literal
    // (php_self "Standard input code", script_filename "" — the
    // magic-literal rule in run_script_inner).
    let filename = file.map(|(p, _)| p).unwrap_or("Standard input code");
    run_script_inner(
        "",
        filename,
        ini,
        true,
        argv,
        CliRunMode::ProcessStdin {
            begin: begin.map(str::to_string),
            run: run.map(str::to_string),
            file: file.map(|(p, c)| (p.to_string(), c.to_string())),
            end: end.map(str::to_string),
        },
        false,
        None,
        None,
        false,
        None,
        false,
    )
    }
}

/// Round 31: `php --ini=diff` body — C (sapi/cli/php_cli.c,
/// SHOW_INI_DIFF) dups EG(ini_directives), sorts it with
/// zend_ini_entry_cmp (strcasecmp on the name), and prints each
/// entry whose current value differs from the compiled-in default
/// (`def->value`), as `name: "def" -> "cur"` (either side `(none)`
/// when NULL). The harness's `ini_get_all()` cannot do this: its
/// global_value is the post--d global, not the compiled-in
/// default (probed: `-d html_errors=1` leaves global_value "1"
/// while the diff needs def "1" — and HARDCODED_INI's
/// implicit_flush=1 would otherwise hide the `"0" -> "1"` line
/// entirely). Output is built as bytes (values print raw, like C).
fn print_ini_diff_inner() {
    let mut entries: Vec<(Vec<u8>, Option<Vec<u8>>, Option<Vec<u8>>)> = Vec::new();
    unsafe {
        let ht: *mut ea::HashTable = (*ea::executor_globals.as_ptr()).ini_directives;
        if crate::zend_type_core::ptr_is_present(ht.is_null()) {
            let mut p = (*ht).c2rust_unnamed.arData;
            let end = (*ht).c2rust_unnamed.arData.offset((*ht).nNumUsed as isize);
            while p != end {
                let zv = &raw mut (*p).val;
                // Skip UNDEF buckets (deleted entries leave holes).
                if (*zv).u1.type_info != z::IS_UNDEF as u32 {
                    let entry = (*zv).value.ptr as *mut zi::zend_ini_entry;
                    if crate::zend_type_core::ptr_is_present(entry.is_null()) {
                        let name = if crate::zend_type_core::ptr_is_absent((*entry).name.is_null()) {
                            Vec::new()
                        } else {
                            zstr_bytes(std::mem::transmute((*entry).name)).to_vec()
                        };
                        let value = if crate::zend_type_core::ptr_is_absent((*entry).value.is_null()) {
                            None
                        } else {
                            Some(zstr_bytes(std::mem::transmute((*entry).value)).to_vec())
                        };
                        let def = if crate::zend_type_core::ptr_is_absent((*entry).def.is_null())
                            || (*(*entry).def).value.is_null()
                        {
                            None
                        } else {
                            Some(
                                php_zend_helpers::c_slice(
                                    (*(*entry).def).value as *const u8,
                                    (*(*entry).def).value_length as usize,
                                )
                                .to_vec(),
                            )
                        };
                        entries.push((name, def, value));
                    }
                }
                p = p.offset(1);
            }
        }
    }
    // strcasecmp on the name (zend_ini_entry_cmp,
    // sapi/cli/php_cli.c:602): ASCII case-insensitive, then the
    // shorter name first when one is a prefix of the other.
    entries.sort_by(|a, b| {
        let (an, bn) = (&a.0, &b.0);
        for (x, y) in an.iter().zip(bn.iter()) {
            let (lx, ly) = (x.to_ascii_lowercase(), y.to_ascii_lowercase());
            if lx != ly {
                return lx.cmp(&ly);
            }
        }
        an.len().cmp(&bn.len())
    });
    let mut out: Vec<u8> = b"Non-default INI settings:\n".to_vec();
    for (name, def, value) in &entries {
        let same = match (def, value) {
            (None, None) => true,
            (Some(d), Some(v)) => d == v,
            _ => false,
        };
        if same {
            continue;
        }
        out.extend_from_slice(name);
        out.extend_from_slice(b": ");
        match def {
            Some(d) => {
                out.push(b'"');
                out.extend_from_slice(d);
                out.push(b'"');
            }
            None => out.extend_from_slice(b"(none)"),
        }
        out.extend_from_slice(b" -> ");
        match value {
            Some(v) => {
                out.push(b'"');
                out.extend_from_slice(v);
                out.push(b'"');
            }
            None => out.extend_from_slice(b"(none)"),
        }
        out.push(b'\n');
    }
    output_write(&out);
}

/// Byte-compare two zend_strings (zend_string_equals) — NULL only
/// equals NULL. Used by cli_error_cb's repeated-error check.
fn zstr_equal(a: *mut z::zend_string, b: *mut z::zend_string) -> bool {
    unsafe {
    if crate::zend_type_core::ptr_is_absent(a.is_null()) || crate::zend_type_core::ptr_is_absent(b.is_null()) {
        return crate::zend_type_core::ptr_is_absent(a.is_null()) && crate::zend_type_core::ptr_is_absent(b.is_null());
    }
    let (la, lb) = ({ (*a).len }, { (*b).len });
    if la != lb {
        return false;
    }
    let sa = { php_zend_helpers::c_slice((*a).val.as_ptr() as *const u8, la) };
    let sb = { php_zend_helpers::c_slice((*b).val.as_ptr() as *const u8, lb) };
    sa == sb
    }
}

/// Read a zend_string's bytes, length-aware (round 25).
/// `CStr::from_ptr` stops at the first NUL, which silently truncates
/// messages that legitimately contain NUL bytes — GH-22905's
/// ReflectionException messages embed "foo\0bar" in the class name,
/// and the oracle prints the NUL through (zend_string is
/// length-aware). The 26 gh22905 .phpt tests all failed on this: the
/// harness printed `Class "foo` and dropped the rest of the message,
/// the stack trace and the `\n  thrown` line. Use this wherever a
/// message / filename / trace zend_string is turned into Rust text.
fn zstr_bytes<'a>(s: *mut z::zend_string) -> &'a [u8] {
    unsafe {
    if crate::zend_type_core::ptr_is_absent(s.is_null()) {
        b""
    } else {
        php_zend_helpers::c_slice((*s).val.as_ptr() as *const u8, (*s).len)
    }
    }
}

/// Round 54: clear PG(last_error_*) — C's clear_last_error
/// (main/main.c:1328), called at request shutdown
/// (php_free_request_globals, main.c:1755, and php_request_shutdown
/// step 15, main.c:2083). The harness clears it at the START of
/// the next request instead: the -S server logs the response AFTER
/// run_script_file returns (after the tail), so clearing in the
/// tail would wipe the fatal/parse error the access log must print
/// (php_cli_server_log_response appends it). Clearing here is
/// observably identical — the log for request N reads N's error
/// before N+1 starts, and error_get_last() in N's shutdown
/// functions (which run inside the tail) still sees it. Called
/// from request_startup (every PHP request) and from the server's
/// handle_connection (every connection — static/404/501 requests
/// never start a PHP request, so the startup clear would not run
/// for them and a previous request's fatal would leak into their
/// log lines).
pub fn clear_last_error() {
    unsafe {
    let cg = mm::core_globals.as_ptr();
    if crate::zend_type_core::ptr_is_present((*cg).last_error_message.is_null()) {
        zend_string_release(std::mem::transmute((*cg).last_error_message));
        (*cg).last_error_message = std::ptr::null_mut();
    }
    if crate::zend_type_core::ptr_is_present((*cg).last_error_file.is_null()) {
        zend_string_release(std::mem::transmute((*cg).last_error_file));
        (*cg).last_error_file = std::ptr::null_mut();
    }
    }
}

/// Round 54: the fatal-error suffix for the -S access log — C's
/// php_cli_server_log_response (sapi/cli/php_cli_server.c:1197-1205,
/// 1232-1242) appends " - %s in %s on line %d" with
/// PG(last_error_message/file/lineno) when the last error's type is
/// in E_FATAL_ERRORS (E_ERROR | E_CORE_ERROR | E_COMPILE_ERROR |
/// E_USER_ERROR | E_RECOVERABLE_ERROR | E_PARSE — Zend/zend_errors.h:47,
/// so parse errors count too). Returns None when there is no stored
/// error or it is not fatal (warnings, notices, deprecations).
/// The message is the raw string cli_error_cb stored — for an
/// uncaught exception that is "Uncaught Error: ... in file:1\nStack
/// trace:\n#0 {main}\n  thrown", so the log line ends with
/// "...#0 {main}\n  thrown in file on line 1", exactly like C.
pub fn last_fatal_error() -> Option<(String, String, i32)> {
    unsafe {
    let cg = mm::core_globals.as_ptr();
    if crate::zend_type_core::ptr_is_absent((*cg).last_error_message.is_null()) || (*cg).last_error_type & z::E_FATAL_ERRORS == 0
    {
        return None;
    }
    let msg = String::from_utf8_lossy(zstr_bytes(std::mem::transmute(
        (*cg).last_error_message,
    )))
    .into_owned();
    let file = if crate::zend_type_core::ptr_is_absent((*cg).last_error_file.is_null()) {
        String::new()
    } else {
        String::from_utf8_lossy(zstr_bytes(std::mem::transmute((*cg).last_error_file)))
            .into_owned()
    };
    Some((msg, file, (*cg).last_error_lineno))
    }
}

/// CLI error callback: mirror main/main.c php_error_cb's plain-text
/// display path (display_errors=1, html_errors=0) — "\n{label}: {msg} in
/// {file} on line {n}\n" — but write into the same OUTPUT capture as
/// echo, so errors interleave with script output in execution order
/// (the default callback writes to real stderr, which would put every
/// error before the script's output in the merged .phpt stream).
fn cli_error_cb(
    type_0: ::core::ffi::c_int,
    error_filename: *mut z::zend_string,
    error_lineno: u32,
    message: *mut z::zend_string,
) {
    unsafe {
    // Round 18: mirror php_error_cb (main/main.c:1389) — in
    // EH_THROW mode (set by zend_replace_error_handling, e.g. the
    // SplFileObject constructor around its stream open), warnings
    // become exceptions instead of being displayed: the warning
    // text (already prefixed with the function context by
    // php_error_docref) is thrown as EG(exception_class). Fatal
    // errors stay fatal, and notices/deprecations are untouched.
    // This runs BEFORE the error_reporting gate below: C throws
    // regardless of display. Without it `new SplFileObject` on a
    // missing file printed the warning AND threw "Cannot open
    // file", while the oracle only throws the RuntimeException
    // whose message IS the warning text (bug55701).
    let type_ = type_0 & z::E_ALL;
    if (*ea::executor_globals.as_ptr()).error_handling == z::EH_THROW {
        match type_ {
            t if t == z::E_WARNING
                || t == z::E_CORE_WARNING
                || t == z::E_COMPILE_WARNING
                || t == z::E_USER_WARNING =>
            {
                if crate::zend_type_core::ptr_is_absent((*ea::executor_globals.as_ptr()).exception.is_null()) {
                    // Per-module struct copies: the pointers need a
                    // transmute (same pattern as the printf wiring).
                    ex::zend_throw_error_exception(
                        std::mem::transmute((*ea::executor_globals.as_ptr()).exception_class),
                        std::mem::transmute(message),
                        0,
                        type_,
                    );
                }
                return;
            }
            _ => {}
        }
    }
    // Round 19: mirror php_error_cb's last-error store
    // (main/main.c:1389, translated main_main.rs:5379-5391). The
    // store runs BEFORE the error_reporting/display gates and is
    // gated only on `display` (not a repeated error while
    // ignore_repeated_errors is on) — so `@$a = $b` still lands in
    // error_get_last() even though the warning is suppressed. The
    // round-16 gate below returned early for suppressed errors, so
    // error_get_last() always returned NULL. Fatal errors land
    // here too, so the shutdown function in error_get_last_002
    // sees the fatal (zif_error_get_last reads these fields plus
    // EG(last_fatal_error_backtrace)). In EH_THROW mode the return
    // above already fired, so thrown warnings are not stored —
    // like C.
    // Round 71: `display` is C's repeated-error check
    // (main/main.c:1373-1390) — same message AND (same file+line,
    // unless ignore_repeated_source) as the last stored error
    // means "already shown, drop it". C computes it once and uses
    // it for the store AND for the whole display/log block
    // (main/main.c:1432: `display && (...)`); the harness only
    // used it for the store, so a repeated warning was still
    // displayed AND logged. Hoist it to the function scope so the
    // log condition and `show` below can gate on it too.
    let display = {
        let cg = mm::core_globals.as_ptr();
        if (*cg).ignore_repeated_errors && crate::zend_type_core::ptr_is_present((*cg).last_error_message.is_null()) {
            let same_msg =
                zstr_equal(std::mem::transmute((*cg).last_error_message), message);
            let same_src = (*cg).ignore_repeated_source
                || ((*cg).last_error_lineno == error_lineno as i32
                    && zstr_equal(
                        std::mem::transmute((*cg).last_error_file),
                        error_filename,
                    ));
            !(same_msg && same_src)
        } else {
            true
        }
    };
    {
        let cg = mm::core_globals.as_ptr();
        if display && crate::zend_type_core::ptr_is_present(message.is_null()) {
            // clear_last_error (main_main.rs:5316): release the old
            // strings. The translated fn is private; inline it.
            if crate::zend_type_core::ptr_is_present((*cg).last_error_message.is_null()) {
                zend_string_release(std::mem::transmute((*cg).last_error_message));
                (*cg).last_error_message = std::ptr::null_mut();
            }
            if crate::zend_type_core::ptr_is_present((*cg).last_error_file.is_null()) {
                zend_string_release(std::mem::transmute((*cg).last_error_file));
                (*cg).last_error_file = std::ptr::null_mut();
            }
            // A NULL filename stores "Unknown", like C (which
            // substitutes the known string before the store).
            let file_zstr: *mut z::zend_string = if crate::zend_type_core::ptr_is_absent(error_filename.is_null()) {
                std::mem::transmute(zend_string_init(
                    "Unknown".as_ptr() as *const c_char,
                    7,
                    false,
                ))
            } else {
                std::mem::transmute(zend_string_copy(std::mem::transmute(error_filename)))
            };
            (*cg).last_error_type = type_;
            (*cg).last_error_message =
                std::mem::transmute(zend_string_copy(std::mem::transmute(message)));
            (*cg).last_error_file = std::mem::transmute(file_zstr);
            (*cg).last_error_lineno = error_lineno as i32;
        }
    }
    // Round 506: mirror php_error_cb's OOM output discard
    // (main/main.c:1428-1431): while reporting a memory-limit
    // fatal, discard all output buffers (unless a handler is
    // running) so buffered content is not flushed ahead of the
    // fatal. The hand-written mirror lacked it, so ob content
    // leaked before the "Allowed memory size" fatal
    // (bug45392, oom_gzpassthru/readgzfile).
    if crate::zend_alloc::zend_alloc_in_memory_limit_error_reporting()
        && mo::php_output_get_status() & mo::PHP_OUTPUT_LOCKED == 0
    {
        mo::php_output_discard_all();
    }
    // Round 16: mirror php_error_cb (main/main.c) — only display when
    // the type is in EG(error_reporting) (or is a core error). Without
    // this, `@` and error_reporting(0) suppress nothing: lcg_value()
    // printed 200 deprecations the oracle suppresses.
    // Round 617: this gate must NOT return early either (same class
    // as the round-68 display_errors gate below). C's gate
    // (main/main.c:1434) only skips the display/log block; the fatal
    // tail ("Bail out if we can't recover") runs unconditionally.
    // The old `return` swallowed fatals raised while
    // error_reporting=0 — xdebug_do_eval sets exactly that around
    // zend_eval_string, so a DBGp eval of isset($this->a[0]::class)
    // (E_COMPILE_ERROR via zend_error_noreturn) returned from here
    // and hit zend_error_noreturn's abort() instead of bailing out
    // to xdebug's zend_first_try catch (Xdebug bug02381, the last
    // 895-suite difference). Gate the log and show blocks on
    // `reported` instead; the fatal tail below runs regardless.
    let reported = ((*ea::executor_globals.as_ptr()).error_reporting & type_) != 0
        || (type_ & (z::E_CORE_ERROR | z::E_CORE_WARNING)) != 0;
    // Round 17: the other half of php_error_cb's gate (main/main.c
    // 1366-1545): display only when display_errors is on, and log to
    // the SAPI log when log_errors is on. display_errors is a uint8
    // mode (php_get_display_errors_mode): 0 off, 1 stdout, 2 stderr
    // (PHP_DISPLAY_ERRORS_STDERR). The log line ("PHP {label}:  {msg}
    // in {file} on line {n}") goes through php_log_err_with_severity,
    // which calls (*sapi_module.as_ptr()).log_message (the CLI's eprintln) when
    // error_log is unset — straight to real stderr, at error time,
    // NOT the capture: in the oracle the log line precedes the
    // script's stdout. (Only 1 test in the 8 .phpt extensions sets
    // log_errors=1, and none set display_errors=0/stderr, so the
    // ordering divergence is negligible.) The syslog type is only
    // used by the syslog() path, which the harness never takes
    // (error_log is unset); the mapping below is C's anyway.
    let display_errors = (*mm::core_globals.as_ptr()).display_errors;
    let log_errors = (*mm::core_globals.as_ptr()).log_errors;
    // Round 66: mirror php_error_cb's outer gate (main/main.c:1422-1427,
    // translated main_main.rs:5417-5424): during module startup
    // (!module_initialized) the error proceeds even when display_errors
    // and log_errors are both off — C logs it (see the log condition
    // below) instead of dropping it. Without this a `-d display_errors=0
    // -d extension=nonexistent.so` run printed nothing while the oracle
    // logs "PHP Warning:  PHP Startup: ..." to stderr.
    // Round 68: this gate must NOT return early. C's gate only skips
    // the display/log block (main/main.c:1432-1523); the fatal tail
    // ("Bail out if we can't recover", main/main.c:1545+) runs
    // unconditionally afterwards. The old `return` swallowed fatals
    // when display_errors=0 and log_errors=0 (probed: `-d
    // display_errors=0 -d magic_quotes_gpc=1 -r 'echo 1;'` ran the
    // script and exited 0, while the oracle exits 1 with no output).
    // No early return is needed for the display/log half: with
    // display_errors=0 and log_errors=0 (and module_initialized) the
    // log condition below is already false and `show` is already
    // false, so both blocks skip on their own — the only effect of
    // removing the return is that the fatal tail below now runs.
    let label = z::zend_error_type_label(type_0);
    let msg = if crate::zend_type_core::ptr_is_absent(message.is_null()) {
        String::new()
    } else {
        // Round 25: length-aware, not CStr — see zstr_bytes.
        String::from_utf8_lossy(zstr_bytes(message)).into_owned()
    };
    let file = if crate::zend_type_core::ptr_is_absent(error_filename.is_null()) {
        String::from("Unknown")
    } else {
        // Round 25: length-aware, not CStr — see zstr_bytes.
        String::from_utf8_lossy(zstr_bytes(error_filename)).into_owned()
    };
    // Round 19: fatal-error backtraces (main/main.c php_error_cb).
    // zend_error() already fetched EG(last_fatal_error_backtrace)
    // for fatal types (Zend/zend.c:1536, when the
    // fatal_error_backtraces ini is on); php_error_cb appends
    // "\nStack trace:\n" + the trace to the display AND log lines.
    // The harness mirror never did this, so compile-time fatals
    // (redeclare class, enum __toString) and E_USER_ERROR fatals
    // printed without the trace the oracle shows (6
    // ReflectionEnum_toString tests). Parse errors have no trace:
    // E_PARSE is not in E_FATAL_ERRORS, so zend_error never fetches
    // one and the string stays empty. The trace string has no
    // trailing newline (zend_trace_to_string); the display formats
    // below add it, matching C's "%s%s\n" layout.
    // Round 42: the only gate beyond C's own (EG(active) plus a
    // fetched backtrace) is SUPPRESS_FATAL_BACKTRACE, which
    // run_script_inner sets for its startup sequence — C runs the
    // equivalent work at module startup with EG(active)==0, so no
    // backtrace is fetched there and the oracle prints no trace
    // (removed-directive E_CORE_ERRORs, browscap MINIT failure),
    // while the harness runs it after activation and the translated
    // zend_error would fetch the synthetic "#0 {main}". The
    // round-19 gate this replaces (in_compilation ||
    // current_execute_data) was too broad: a missing
    // auto_prepend/auto_append file fails in open_file_for_scanning,
    // before zend_compile sets in_compilation and with no execute
    // frame yet, so it swallowed the "#0 {main}" the oracle prints
    // for that fatal.
    let backtrace = if !SUPPRESS_FATAL_BACKTRACE.load(std::sync::atomic::Ordering::SeqCst)
        && (*ea::executor_globals.as_ptr()).active
        && ea::executor_globals.get()
            .last_fatal_error_backtrace
            .u1
            .type_info
            != z::IS_UNDEF as u32
    {
        let arr = (*ea::executor_globals.as_ptr()).last_fatal_error_backtrace.value.arr;
        let s = ex::zend_trace_to_string(
            std::mem::transmute::<*mut ea::HashTable, *const ex::HashTable>(arr),
            true,
        );
        if crate::zend_type_core::ptr_is_absent(s.is_null()) {
            String::new()
        } else {
            // Round 25: length-aware, not CStr — see zstr_bytes.
            String::from_utf8_lossy(zstr_bytes(std::mem::transmute(s))).into_owned()
        }
    } else {
        String::new()
    };
    let trace_suffix = if backtrace.is_empty() {
        String::new()
    } else {
        format!("\nStack trace:\n{backtrace}")
    };
    // Round 66: mirror php_error_cb's log condition (main/main.c:1489-1490,
    // translated main_main.rs:5464-5466): during module startup the error
    // is ALSO logged when display_startup_errors is off or display_errors
    // is off — that is how the oracle's `-d display_startup_errors=0`
    // (or `-d display_errors=0`) startup warning reaches stderr as a
    // "PHP Warning:  ..." log line even with log_errors=0.
    // Round 71: the log half of C's gate also needs `display`
    // (see the Round 71 note at the store above): a repeated
    // error is neither displayed nor logged.
    if reported
        && display
        && (log_errors
            || (!mm::php_get_module_initialized()
                && (!(*mm::core_globals.as_ptr()).display_startup_errors || crate::zend_type_core::value_is_zero(display_errors))))
    {
        let syslog_type = match type_ & z::E_ALL {
            t if t == z::E_ERROR
                || t == z::E_CORE_ERROR
                || t == z::E_COMPILE_ERROR
                || t == z::E_USER_ERROR
                || t == z::E_RECOVERABLE_ERROR => 3, // LOG_ERR
            t if t == z::E_WARNING
                || t == z::E_CORE_WARNING
                || t == z::E_COMPILE_WARNING
                || t == z::E_USER_WARNING => 4, // LOG_WARNING
            t if t == z::E_NOTICE || t == z::E_USER_NOTICE => 5, // LOG_NOTICE
            _ => 6, // LOG_INFO (deprecated, strict, parse)
        };
        let log = format!("PHP {label}:  {msg} in {file} on line {error_lineno}{trace_suffix}");
        // Round 25: C builds this line with spprintf %s
        // (main/main.c:1486), so a NUL in the message truncates it
        // there too — and CString::new would panic on it. Truncate
        // at the first NUL to stay faithful (and panic-free).
        let log = match log.find('\0') {
            Some(i) => &log[..i],
            None => &log[..],
        };
        let log_c = CString::new(log).unwrap();
        mm::php_log_err_with_severity(log_c.as_ptr(), syslog_type);
    }
    // Round 17 fix: log and display are independent in C (main/main.c
    // 1366-1545) — with log_errors=1 and display_errors=0 the error
    // is logged and NOT displayed. The capture write below must be
    // gated on display_errors, not just reached past the log block.
    // Round 66: mirror php_error_cb's display condition (main/main.c:1495,
    // translated main_main.rs:5488-5491): display_errors alone is not
    // enough — during module startup AND during request startup the error
    // is displayed only when display_startup_errors is on; only after
    // request startup (module_initialized && !during_request_startup) does
    // display_errors suffice. Without this a `-d display_startup_errors=0
    // -d extension=nonexistent.so` run displayed the warning on stdout
    // while the oracle only logs it to stderr. The gate wraps only the
    // display: the fatal tail below still runs for a suppressed fatal (C
    // bails out regardless of display — a removed-directive E_CORE_ERROR
    // with display_startup_errors=0 still exits 1). Under -S the display
    // is NOT dropped: C's php_printf at module startup falls through to
    // php_output_direct.get() (real stdout — the output layer is inactive, so
    // the cli-server ub_write's NULL client never sees it), in HTML
    // format since html_errors=1 under -S (probed with stdbuf -oL: the
    // -S console shows the extension warning and the auto_detect
    // deprecation; the earlier unbuffered probe lost them to stdio
    // buffering, not to the SAPI — round 50's lesson).
    // Round 18: C's php_error_cb (main/main.c) bails out on fatal
    // errors — computed here (before the show gate) so both the
    // display's else branch below and the fatal tail see it.
    let fatal = matches!(
        type_,
        t if t == z::E_ERROR
            || t == z::E_CORE_ERROR
            || t == z::E_COMPILE_ERROR
            || t == z::E_PARSE
            || t == z::E_USER_ERROR
            || t == z::E_RECOVERABLE_ERROR
    );
    // Round 71: `show` also needs `display` (repeated errors
    // are dropped before display — see the Round 71 note at the
    // store above).
    let show = reported
        && display
        && crate::zend_type_core::value_is_nonzero(display_errors)
        && ((mm::php_get_module_initialized() && !(*mm::core_globals.as_ptr()).during_request_startup)
            || (*mm::core_globals.as_ptr()).display_startup_errors);
    if show {
    if (*mm::core_globals.as_ptr()).xmlrpc_errors {
        // Round 70: mirror php_error_cb's xmlrpc branch
        // (main/main.c:1495, translated main_main.rs:5493-5506):
        // it wins over html_errors AND over display_errors=stderr
        // — the XML fault goes through php_printf (the output
        // layer), not real stderr. faultCode is
        // PG(xmlrpc_error_number); faultString is
        // "{label}:{msg} in {file} on line {line}{trace}" with no
        // space after the colon and no prepend/append. The
        // harness had no xmlrpc branch at all, so `-d
        // xmlrpc_errors=1` printed the plain-text warning (or,
        // with display_errors=stderr, the stderr line) while the
        // oracle prints the XML fault to stdout.
        let text = format!(
            "<?xml version=\"1.0\"?><methodResponse><fault><value><struct><member><name>faultCode</name><value><int>{}</int></value></member><member><name>faultString</name><value><string>{label}:{msg} in {file} on line {error_lineno}{trace_suffix}</string></value></member></struct></value></fault></methodResponse>",
            (*mm::core_globals.as_ptr()).xmlrpc_error_number
        );
        {
            mo::php_output_write(
                text.as_ptr() as *const ::core::ffi::c_char,
                text.len(),
            );
        }
    } else if display_errors == 2
        && !(*mm::core_globals.as_ptr()).html_errors
        && !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // PHP_DISPLAY_ERRORS_STDERR: real stderr, not the capture.
        // Round 52: C only takes this branch when html_errors is
        // false AND the SAPI name is cli/cgi/phpdbg AND the mode is
        // stderr (main/main.c:1506-1524) — with html_errors=1 the
        // HTML display runs via php_printf regardless of the mode,
        // and under SAPI "cli-server" the stderr branch never
        // applies (the harness SAPI name is "cli-server" exactly
        // when SERVER_MODE is on, round 35). The old code took it
        // unconditionally, so `-d display_errors=stderr` under -S
        // (or with html_errors=1 on the CLI) swallowed the warning
        // to the server's stderr instead of the response body.
        // C writes the same message to stderr via fprintf, WITHOUT
        // the leading "\n" the stdout path uses (main/main.c:141-147;
        // verified against the oracle: the stderr line starts
        // directly with "Warning:").
        eprintln!("{label}: {msg} in {file} on line {error_lineno}{trace_suffix}");
    } else
    // display_errors == 1 (stdout): the existing capture write below.
    // Round 18: an "Uncaught ..." fatal raised while an output
    // handler is running (inside php_output_end_all's callback,
    // OG(running) != NULL) is written into the handler's buffer in
    // C and discarded when the handler fails (the callback threw),
    // so the oracle never shows it — bug77751: the ob callback's
    // "Object not initialized" fatal is invisible in the oracle, but
    // the harness printed it straight to the capture. Skip the
    // capture write for such a fatal; the fatal tail below still
    // sets exit_status=255 and bails out. The suppression is
    // deliberately narrow (only the zend_exception_error "Uncaught"
    // report, only while a handler runs): other fatals raised
    // during the flush are shown — e.g. the output-buffering lock
    // fatal in ob_hl.php, which the oracle prints. Non-fatal errors
    // during the flush (e.g. the "Producing output..." deprecation)
    // are still shown: their handler succeeds and the buffer is
    // flushed.
    if !(fatal
        && msg.starts_with("Uncaught ")
        && crate::zend_type_core::ptr_is_present((*mo::output_globals.as_ptr()).running.is_null()))
    {
        // Round 70: PG(error_prepend_string/error_append_string)
        // are read once here for both display formats — the HTML
        // branch below and the plain-text branch (C's php_error_cb
        // reads them for both; the plain-text format is
        // "%s\n%s: %S in %s on line %d%s%s\n%s", main/main.c:1521).
        // NULL by default (STR_PRINT).
        let prepend: &[u8] = if crate::zend_type_core::ptr_is_absent((*mm::core_globals.as_ptr()).error_prepend_string.is_null()) {
            b""
        } else {
            { php_zend_helpers::c_cstr_from_ptr((*mm::core_globals.as_ptr()).error_prepend_string) }
                .to_bytes()
        };
        let append: &[u8] = if crate::zend_type_core::ptr_is_absent((*mm::core_globals.as_ptr()).error_append_string.is_null()) {
            b""
        } else {
            { php_zend_helpers::c_cstr_from_ptr((*mm::core_globals.as_ptr()).error_append_string) }
                .to_bytes()
        };
        if (*mm::core_globals.as_ptr()).html_errors {
            // Round 19: HTML error format (main/main.c:1498-1507).
            // Non-fatal: prepend + "<br />\n<b>{label}</b>:  {msg}
            // in <b>{file}</b> on line <b>{line}</b><br />{trace}\n"
            // + append, with the message RAW (%S, not escaped).
            // E_ERROR/E_PARSE only: the message IS escaped
            // (escape_html, ENT_COMPAT: & < > ") and there is no
            // trace. The message is written as raw bytes: it may
            // hold non-UTF-8 bytes (bug68996's "\xfc" filename),
            // which the lossy `msg` above would replace with
            // U+FFFD. prepend/append are PG(error_prepend_string/
            // error_append_string), NULL by default (STR_PRINT).
            let msg_raw: &[u8] = if crate::zend_type_core::ptr_is_absent(message.is_null()) {
                b""
            } else {
                {
                    php_zend_helpers::c_slice(
                        (*message).val.as_ptr() as *const u8,
                        (*message).len,
                    )
                }
            };
            let mut out: Vec<u8> = Vec::new();
            out.extend_from_slice(prepend);
            out.extend_from_slice(b"<br />\n<b>");
            out.extend_from_slice(label.as_bytes());
            out.extend_from_slice(b"</b>:  ");
            if type_ == z::E_ERROR || type_ == z::E_PARSE {
                for &b in msg_raw {
                    match b {
                        b'&' => out.extend_from_slice(b"&amp;"),
                        b'<' => out.extend_from_slice(b"&lt;"),
                        b'>' => out.extend_from_slice(b"&gt;"),
                        b'"' => out.extend_from_slice(b"&quot;"),
                        _ => out.push(b),
                    }
                }
                out.extend_from_slice(
                    format!(" in <b>{file}</b> on line <b>{error_lineno}</b><br />\n")
                        .as_bytes(),
                );
            } else {
                out.extend_from_slice(msg_raw);
                out.extend_from_slice(
                    format!(" in <b>{file}</b> on line <b>{error_lineno}</b><br />").as_bytes(),
                );
                if !backtrace.is_empty() {
                    out.extend_from_slice(b"\nStack trace:\n");
                    out.extend_from_slice(backtrace.as_bytes());
                }
                out.extend_from_slice(b"\n");
            }
            out.extend_from_slice(append);
            // Round 52: route the display through the translated
            // php_output_write (main/output.c) instead of the raw
            // capture write — C displays via php_printf, which runs
            // php_output_op: with no handler active that calls
            // php_output_header() (recording the output-start
            // file:line from the current execute position) and
            // php_header() → sapi_send_headers() (default
            // Content-type, headers_sent=1), and with a handler
            // active the text goes into the handler's buffer. The
            // old raw write bypassed all of that, so a warning with
            // no other output left headers_sent() false, reported
            // the output-start line of the first echo instead of
            // the warning's line, and let a later header() through
            // (probed: hs.php/hs2.php/hs3.php). With the output
            // layer inactive (startup/tail warnings) php_output_write
            // falls through to php_output_direct.get() → capture_write →
            // output_write, i.e. exactly the old destination
            // (real stdout while OUTPUT_ACTIVE is false), so the
            // round-49/50 startup behavior is unchanged.
            // PHP_OUTPUT_HANDLER_WRITE is 0x00, so the
            // php_output_lock_error gate inside php_output_op never
            // fires for a plain write — a non-fatal error raised
            // while a handler runs (the "Producing output..."
            // deprecation) is still shown, like C.
            {
                mo::php_output_write(
                    out.as_ptr() as *const ::core::ffi::c_char,
                    out.len(),
                );
            }
        } else {
            // Round 70: C's plain-text display (main/main.c:1521)
            // is "%s\n%s: %S in %s on line %d%s%s\n%s" — prepend
            // before the leading newline, append after the trailing
            // one. The harness only printed the middle, so `-d
            // error_prepend_string=<<PRE>>` (and append) were
            // silently ignored in plain-text mode while the oracle
            // wraps every error with them (warnings, fatals, parse
            // errors, startup warnings alike). The stderr branch
            // above stays bare: C's fprintf path has no
            // prepend/append (main/main.c:1506-1514).
            let mut out: Vec<u8> = Vec::new();
            out.extend_from_slice(prepend);
            out.extend_from_slice(
                format!("\n{label}: {msg} in {file} on line {error_lineno}{trace_suffix}\n")
                    .as_bytes(),
            );
            out.extend_from_slice(append);
            {
                mo::php_output_write(
                    out.as_ptr() as *const ::core::ffi::c_char,
                    out.len(),
                );
            }
        }
    }
    } // end if show (round 66): the fatal tail below runs even when hidden
    // Round 18: C's php_error_cb (main/main.c) bails out on fatal
    // errors — this mirror only did the display/log half, so
    // `trigger_error(..., E_USER_ERROR)` printed "Fatal error" and
    // kept running (the AFTER line printed, exit 0), and the
    // ob-handler lock fatal never stopped the gh20906 destructor
    // recursion (60s hang). Mirror php_error_cb's tail:
    // exit_status=255, restore the memory limit, mark objects
    // destructed, reset the compiler if compiling a fatal, then
    // zend_bailout() (unless E_DONT_BAIL). The bailout is guarded
    // on module_initialized as well as EG(bailout) (it is, by
    // run_script_inner): a fatal outside a request would
    // otherwise exit(-1) with the capture unflushed.
    // Round 73: the !display_errors 500 header branch is NOT
    // skipped anymore — the round-18 comment said "no HTTP
    // response code in the CLI", which is true for the plain CLI
    // (there the replace is invisible: no HTTP response is ever
    // sent, and C's SAPI.c does the same replace), but under -S
    // the oracle answers 500 to a fatal with display_errors=0
    // (probed: E_USER_ERROR, E_PARSE, E_RECOVERABLE_ERROR, and
    // ob_start()-buffered fatals all 500; display_errors=stderr,
    // already-sent headers, a script-set non-200 code, and
    // warnings all stay as they were). Mirror php_error_cb's
    // tail (main/main.c:1540-1551, translated
    // main_main.rs:5678): inside `if (module_initialized)`,
    // before the E_DONT_BAIL check, when `!PG(display_errors)
    // && !SG(headers_sent) &&
    // SG(sapi_headers).http_response_code == 200`, replace the
    // status line with "HTTP/1.0 500 Internal Server Error"
    // via sapi_header_op(SAPI_HEADER_REPLACE, ...) — the
    // hand-written sapi_header_op parses the HTTP/ line, sets
    // http_response_code=500 and stores the verbatim status
    // line, which the -S dispatch sends as-is (server_status_line).
    // Round 70: the module_initialized guard is load-bearing, not
    // belt-and-braces — C's tail (translated main_main.rs:5678ff)
    // sets exit_status=255 unconditionally but only bails inside
    // `if (module_initialized)`. The -d loop re-arms
    // module_initialized=false (php_harness_module_startup_begin,
    // round 17), so an E_ERROR raised while applying a -d value —
    // e.g. -d max_memory_limit=1/0 — must NOT bail: the oracle
    // prints the fatal, runs the script anyway (ini_get returns
    // "-1"), and exits 255. Without the guard the harness longjmps
    // out of the -d loop (rc 1, script never runs). The R68
    // removed-directive path is unaffected: module_initialized is
    // already true at the check point (module_startup_done runs
    // before it), so that E_CORE_ERROR still bails (rc 1).
    if fatal {
        // Round 25: mirror php_error_cb (main/main.c:1529-1531): an
        // E_CORE_ERROR before the modules are initialized — "bad
        // error in module startup - no way we can live with this" —
        // exits -2 (254), not the request-fatal 255. This is the
        // browscap MINIT failure path (a bad --INI-- browscap=...
        // aborts module startup). module_initialized is the
        // translated flag, flipped by
        // php_harness_module_startup_done at the end of
        // request_startup (and re-armed around the -d loop, which C
        // also runs during module startup).
        if type_ == z::E_CORE_ERROR && !mm::php_get_module_initialized() {
            std::process::exit(-2);
        }
        (*ea::executor_globals.as_ptr()).exit_status = 255;
        // Round 73: see the comment above — the 500 branch runs
        // before (and regardless of) the E_DONT_BAIL bailout
        // check below, exactly like C's tail.
        if mm::php_get_module_initialized()
            && crate::zend_type_core::value_is_zero(display_errors)
            && (*shim::sapi_globals.as_ptr()).headers_sent == 0
            && (*shim::sapi_globals.as_ptr()).sapi_headers.http_response_code == 200
        {
            let line = b"HTTP/1.0 500 Internal Server Error";
            let mut ctr = crate::ext_standard_head::sapi_header_line {
                line: line.as_ptr() as *const ::core::ffi::c_char,
                line_len: line.len(),
                c2rust_unnamed: crate::ext_standard_head::C2RustUnnamed_16 {
                    response_code: 0,
                },
            };
            crate::zend_alloc_shim::sapi_header_op(
                crate::ext_standard_head::SAPI_HEADER_REPLACE,
                &raw mut ctr as *mut ::core::ffi::c_void,
            );
        }
        if mm::php_get_module_initialized()
            && type_0 & z::E_DONT_BAIL == 0
            && crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).bailout.is_null())
        {
            crate::zend_alloc::zend_set_memory_limit((*mm::core_globals.as_ptr()).memory_limit as usize);
            zend_objects_store_mark_destructed(
                &raw mut (*ea::executor_globals.as_ptr()).objects_store,
            );
            if (*c::compiler_globals.as_ptr()).in_compilation
                && (type_ == z::E_COMPILE_ERROR || type_ == z::E_PARSE)
            {
                c::shutdown_compiler();
                c::zend_init_compiler_data_structures();
            }
            z::_zend_bailout(
                b"src/harness.rs\0" as *const u8 as *const c_char,
                line!() as u32,
            );
        }
    }
    }
}

/// Evaluate an ini `-d` value the way the ini parser does (round 16).
/// The CLI accumulates `-d` pairs into an ini buffer parsed by
/// zend_parse_ini_file (main/php_ini_builder.c), which evaluates bare
/// constants (`E_ALL`) and bitwise expressions (`E_ALL & ~E_DEPRECATED`)
/// before the on_modify handler sees the value. The harness used to
/// C's `atoi`, which zend_ini_do_op's get_int_val applies to string
/// operands (Zend/zend_ini_parser.y:163): skip leading whitespace, an
/// optional sign, then digits; stop at the first non-digit; a string
/// with no leading digits is 0. Wrapping i32, matching C's `int`.
fn ini_atoi(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i32 = 0;
    let mut any = false;
    while i < b.len() && b[i].is_ascii_digit() {
        any = true;
        v = v.wrapping_mul(10).wrapping_add((b[i] - b'0') as i32);
        i += 1;
    }
    if !any {
        return 0;
    }
    if neg {
        v.wrapping_neg()
    } else {
        v
    }
}

/// Format a double the way C's convert_to_string does: `%.14G` with
/// PG(precision) = 14 (the default; a -d precision=... override is
/// not consulted — no test does that). Used for double constants in
/// ini values (e.g. M_PI -> "3.1415926535898").
fn format_ini_double(d: f64) -> String {
    if d == 0.0 {
        return if d.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    if d.is_nan() {
        return "NAN".to_string();
    }
    if d.is_infinite() {
        return if d < 0.0 {
            "-INF".to_string()
        } else {
            "INF".to_string()
        };
    }
    let prec = 14usize;
    // Scientific form with `prec` significant digits.
    let sci = format!("{:.*e}", prec - 1, d.abs());
    let (mant, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let mut out = String::new();
    if d < 0.0 {
        out.push('-');
    }
    if exp < -4 || exp >= prec as i32 {
        // Scientific: d.dddde+XX (exponent at least two digits).
        let mut m = digits;
        while m.len() > 1 && m.ends_with('0') {
            m.pop();
        }
        out.push(m.chars().next().unwrap());
        if m.len() > 1 {
            out.push('.');
            out.push_str(&m[1..]);
        }
        out.push('e');
        out.push(if crate::zend_type_core::value_is_negative(exp) { '-' } else { '+' });
        out.push_str(&format!("{:02}", exp.abs()));
    } else if crate::zend_type_core::value_is_nonnegative(exp) {
        // Fixed: the point goes after exp+1 digits.
        let int_len = (exp + 1) as usize;
        if digits.len() > int_len {
            out.push_str(&digits[..int_len]);
            let frac = digits[int_len..].trim_end_matches('0');
            if !frac.is_empty() {
                out.push('.');
                out.push_str(frac);
            }
        } else {
            out.push_str(&digits);
            for _ in 0..(int_len - digits.len()) {
                out.push('0');
            }
        }
    } else {
        // 0.000ddd
        out.push_str("0.");
        for _ in 0..(-exp - 1) {
            out.push('0');
        }
        out.push_str(digits.trim_end_matches('0'));
    }
    out
}

/// Resolve one ini constant name to its string value, the way C's
/// zend_ini_get_constant does (Zend/zend_ini_parser.y:141): a name
/// containing ':' is never a constant (bug #26893); an unknown name
/// stays literal; anything else is converted to a string (longs as
/// decimal, strings verbatim, TRUE/FALSE as "1"/"", doubles as
/// %.14G).
fn ini_constant_string(name: &str) -> String {
    if name.contains(':') {
        return name.to_string();
    }
    let zv = match CString::new(name) {
        Ok(cname) => unsafe { zc::zend_get_constant_str(cname.as_ptr(), name.len()) },
        Err(_) => std::ptr::null_mut(),
    };
    if crate::zend_type_core::ptr_is_absent(zv.is_null()) {
        return name.to_string();
    }
    // Round 30: C parses -d at php_init_config time, when only
    // module-0 constants exist (Zend constants via
    // register_zend_constants_symbols(0) + main symbols via
    // register_main_symbols(0) — main/main.c:2321 before
    // php_init_config at :2327; extension MINITs run later in
    // zend_startup_modules). The fallback runs in run_script_inner's
    // -d loop, after request_startup registered everything, so a
    // bare extension constant (M_PI, DATE_ATOM, ...) would wrongly
    // resolve here while the oracle keeps it literal. The module
    // number rides in value.u2.constant_flags >> 8
    // (ZEND_CONSTANT_SET_FLAGS). Round 39 closed the old
    // documented exception: PHP_CLI_PROCESS_TITLE used to be
    // registered here with module 0 too (in request_startup),
    // while C registers it in do_cli after php_init_config — the
    // oracle keeps it literal while the fallback resolved it to
    // "1". It is now registered in run_script_inner, after the
    // -d loop, so it is invisible to this fallback on every path.
    let module_number = unsafe { (*zv).u2.constant_flags >> 8 };
    if crate::zend_type_core::value_is_nonzero(module_number) {
        return name.to_string();
    }
    let (type_info, lval, dval, str_0) =
        unsafe { ((*zv).u1.type_info, (*zv).value.lval, (*zv).value.dval, (*zv).value.str_0) };
    // IS_TRUE is 3 (zend_types.h); crate::zend happens not to export
    // it (it has IS_FALSE=2, IS_LONG=4, ...).
    const IS_TRUE: i32 = 3;
    match (type_info & 0xFF) as i32 {
        x if x == z::IS_LONG => lval.to_string(),
        x if x == z::IS_STRING => {
            if crate::zend_type_core::ptr_is_absent(str_0.is_null()) {
                name.to_string()
            } else {
                let s = unsafe { &*str_0 };
                let bytes =
                    unsafe { php_zend_helpers::c_slice(s.val.as_ptr() as *const u8, s.len) };
                String::from_utf8_lossy(bytes).into_owned()
            }
        }
        x if x == IS_TRUE => "1".to_string(),
        x if x == z::IS_FALSE => String::new(),
        x if x == z::IS_DOUBLE => format_ini_double(dval),
        _ => name.to_string(),
    }
}

/// Look up one `${VAR}` name the way C's zend_ini_get_var does
/// (Zend/zend_ini_parser.y:176): a configuration directive first,
/// then the process environment (via zend_getenv.get(), then libc getenv),
/// then the `:-` fallback, else "". In the harness zend_getenv is
/// sapi_getenv, which returns NULL for the CLI SAPI ((*sapi_module.as_ptr()).
/// getenv is never set — see its note), so the environment step goes
/// straight to libc getenv, exactly like the oracle.
fn ini_var_lookup(name: &str, fallback: Option<&str>) -> String {
    unsafe {
        if let Ok(n) = CString::new(name) {
            let name_zstr = zend_string_init(n.as_ptr(), name.len(), false);
            let found = ini::cfg_get_entry_ex(std::mem::transmute(name_zstr));
            zend_string_release(name_zstr);
            if crate::zend_type_core::ptr_is_present(found.is_null()) {
                let zv: *mut z::zval = std::mem::transmute(found);
                if ((*zv).u1.type_info & 0xFF) as i32 == z::IS_STRING {
                    let s: *mut z::zend_string = (*zv).value.str_0;
                    if crate::zend_type_core::ptr_is_present(s.is_null()) {
                        let bytes =
                            php_zend_helpers::c_slice((*s).val.as_ptr() as *const u8, (*s).len);
                        return String::from_utf8_lossy(bytes).into_owned();
                    }
                }
            }
        }
        if let Ok(n) = CString::new(name) {
            let p = libc::getenv(n.as_ptr());
            if crate::zend_type_core::ptr_is_present(p.is_null()) {
                let bytes = php_zend_helpers::c_cstr_from_ptr(p).to_bytes();
                return String::from_utf8_lossy(bytes).into_owned();
            }
        }
    }
    fallback.unwrap_or("").to_string()
}

/// Why the ini-value fallback gave up, and what the caller does.
enum IniParseFail {
    /// The value is a plain literal string in C (the scanner
    /// tokenizes the whole thing as TC_STRING/TC_RAW) — store it raw.
    Raw,
    /// The parser consumed operator tokens and then hit end-of-input
    /// with an operator pending (a trailing `&`/`|`/`^`, an unclosed
    /// quote or paren, a lone `~`/`!`, a bare `$` at end-of-input) —
    /// C prints a syntax error and stores NOTHING, so the caller
    /// must not apply the pair.
    Drop,
}

/// What kind of atom a parsed piece is: only a double-quoted atom
/// swallows the following gap (Zend/zend_ini_scanner.l:615: the
/// double-quote closing rule consumes trailing spaces/tabs).
#[derive(PartialEq, Clone, Copy)]
enum IniAtomKind {
    Normal,
    DoubleQuoted,
}

/// A grammar-faithful parser for one ini value, mirroring
/// Zend/zend_ini_scanner.l + zend_ini_parser.y (round 27, every rule
/// below oracle-probed). The ini grammar is much smaller than the old
/// eval_ini_expr assumed:
///
/// * the only operators are bitwise `| & ^` (one precedence level,
///   left-associative) and unary `~ !` prefixes
///   (zend_ini_parser.y:353-354; zend_ini_do_op uses atoi() on string
///   operands and formats the C `int` result with "%d");
/// * there is NO arithmetic: `1+2`, `2*3`, `1<<4` are literal
///   strings (VALUE_CHARS longest-match -> TC_STRING), as are `1e3`,
///   `0x10`, `0755`, `1.5`, `128M`, `0b101`, `1_000`;
/// * atoms concatenate with the gap preserved (`E_ALL E_WARNING` ->
///   "30719 2"), except after a double-quoted atom (`"a" "b"` ->
///   "ab", while `'a' 'b'` -> "a b");
/// * a TC_STRING literal is itself an expr operand (`1+2|4` -> "5",
///   `E_ALL:foo|E_WARNING` -> "2");
/// * a BOOL word mid-value ends the statement: the value so far,
///   INCLUDING the preceding gap, is stored (`E_ALL on` -> "30719 "
///   with a syntax error on stderr);
/// * after a complete expr, an unexpected operator char stores the
///   parsed-so-far prefix (bison's default reduction completes the
///   statement, then the leftover errors — e.g. `E_ALL!` -> "30719");
/// * `;` ends the value (comment rule; the gap before it is eaten,
///   `E_ALL ;foo` -> "30719"), `=` likewise;
/// * a trailing binary operator stores nothing (parse fails, entry
///   keeps its previous value — e.g. `E_ALL&`);
/// * `$` followed by any char except `{` is a literal dollar
///   (LITERAL_DOLLAR, two chars: `foo$;x` -> "foo$;x"), but a bare
///   `$` at end-of-input silently drops the whole pair (`foo$`).
///
/// Documented limitations (all pathological, no test covers them):
/// the fallback does not reproduce C's stderr "syntax error" line for
/// the prefix case — unobservable in the lib path (lib tests capture
/// script output, not process stderr; the CLI path runs the real
/// translated parser and already emits the line byte-for-byte, e.g.
/// `foo!=bar` -> "unexpected '!'", `E_ALL&` -> "unexpected
/// END_OF_LINE"); a `${...}` fallback default containing a single
/// quote or a `;` drops the pair (matching C), but a default
/// containing an unbalanced `"` inside a nested var is handled by
/// the balanced scan only approximately. Round 28 corrected two
/// notes that were wrong: a var value containing operator chars is
/// NOT re-tokenized by C — the expansion is a single atom
/// (cfg_var_ref; probed: `E_ALL|${X}` with X=`2&3` -> 30719 on both
/// sides), and a value whose first char is non-alnum AND which
/// contains a `"` is now parsed through the builder-wrapped grammar
/// (was: returned raw). Registration order: the fallback resolves any
/// constant the harness has registered by request time, while C's
/// -d parser only sees constants registered before php_init_config
/// (core ones: E_*, PHP_VERSION, PHP_INT_MAX...); late ones from
/// standard MINIT (M_PI, DIRECTORY_SEPARATOR, PHP_EOL) stay literal
/// in the oracle but resolve here — unobservable in tests, since no
/// ini value uses a late constant.
struct IniValueParser<'a> {
    chars: &'a [u8],
    pos: usize,
    stopped_at_bool: bool,
}

impl<'a> IniValueParser<'a> {
    fn new(s: &'a str) -> Self {
        IniValueParser {
            chars: s.as_bytes(),
            pos: 0,
            stopped_at_bool: false,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.chars.len()
            && (self.chars[self.pos] == b' ' || self.chars[self.pos] == b'\t')
        {
            self.pos += 1;
        }
    }

    /// Is this byte a VALUE_CHAR (Zend/zend_ini_scanner.l:373)?
    /// Everything except `$ = space tab newline ; & | ^ ~ ( ) ! " '`
    /// and NUL — `$` is handled separately (LITERAL_DOLLAR).
    fn is_value_char(c: u8) -> bool {
        !matches!(
            c,
            b'$' | b'=' | b' ' | b'\t' | b'\n' | b'\r' | b';' | b'&' | b'|' | b'^' | b'~'
                | b'(' | b')' | b'!' | b'"' | b'\'' | 0
        )
    }

    /// Scan the VALUE_CHARS+ run starting at `from`, returning its
    /// length in bytes. A `$` followed by any char except `{` is a
    /// LITERAL_DOLLAR and consumes two bytes (`foo$;x` is one run);
    /// a `$` followed by `{` ends the run (a var ref starts there),
    /// and a bare `$` at end-of-input ends the run too (it drops the
    /// whole pair in C — see parse_value).
    fn value_char_run_len(&self, from: usize) -> usize {
        let mut i = from;
        while i < self.chars.len() {
            let c = self.chars[i];
            if c == b'$' {
                if i + 1 >= self.chars.len() {
                    break;
                }
                if self.chars[i + 1] == b'{' {
                    break;
                }
                i += 2;
            } else if Self::is_value_char(c) {
                i += 1;
            } else {
                break;
            }
        }
        i - from
    }

    /// Is there a BOOL_TRUE/BOOL_FALSE/NULL_NULL token at the cursor?
    /// The BOOL rule (zend_ini_scanner.l:491-499) matches the word
    /// plus trailing spaces and wins ties against CONSTANT (it comes
    /// first in the file) — so it is a BOOL token exactly when its
    /// length (word + trailing spaces) is >= the VALUE_CHARS+ run
    /// length from here. Returns the stored value ("1" or "").
    fn bool_token_here(&self) -> Option<String> {
        let start = self.pos;
        let word_end = {
            let mut i = start;
            while i < self.chars.len()
                && (self.chars[i].is_ascii_alphanumeric() || self.chars[i] == b'_')
            {
                i += 1;
            }
            i
        };
        if word_end == start {
            return None;
        }
        let word = std::str::from_utf8(&self.chars[start..word_end]).ok()?;
        let is_true = matches!(
            word.to_ascii_lowercase().as_str(),
            "true" | "on" | "yes"
        );
        let is_false = matches!(
            word.to_ascii_lowercase().as_str(),
            "false" | "off" | "no" | "none" | "null"
        );
        if !is_true && !is_false {
            return None;
        }
        let mut j = word_end;
        while j < self.chars.len() && (self.chars[j] == b' ' || self.chars[j] == b'\t') {
            j += 1;
        }
        let bool_len = j - start;
        let run_len = self.value_char_run_len(start);
        if bool_len >= run_len {
            Some(if is_true { "1".to_string() } else { String::new() })
        } else {
            None
        }
    }

    /// Is there an atom (or a parenthesized expr) at the cursor?
    /// Identifiers, numbers, quotes, `${...}`, `(` and VALUE_CHAR
    /// runs all start one. Operators (`& | ^ ~ !`), `)`, `=`, `;`,
    /// a BOOL token, a newline, and a bare `$` at end-of-input do
    /// not. (A bare `$` at end-of-input must NOT count as an atom:
    /// its VALUE_CHAR run is empty, so parse_atom would consume
    /// zero bytes and parse_concat would spin forever.)
    fn atom_starts_here(&self) -> bool {
        // (bool_token_here does its own whitespace handling; the
        // caller is expected to have skipped whitespace already —
        // parse_concat does skip_ws before calling this.)
        if self.pos >= self.chars.len() {
            return false;
        }
        if self.bool_token_here().is_some() {
            return false;
        }
        // A bare `$` at end-of-input starts no token (the
        // LITERAL_DOLLAR needs a following char).
        if self.chars[self.pos] == b'$' && self.pos + 1 >= self.chars.len() {
            return false;
        }
        !matches!(
            self.chars[self.pos],
            b';' | b'=' | b'&' | b'|' | b'^' | b'~' | b'!' | b')' | b'\n' | b'\r'
        )
    }

    /// Parse a whole value: an optional leading BOOL token (a bare
    /// bool word is a complete statement — `on x` -> "1"), then an
    /// expr, then the remainder rule (prefix on an unexpected
    /// operator/`=`/`;`, Drop on a bare `$` at end, Raw otherwise).
    fn parse_value(&mut self) -> Result<String, IniParseFail> {
        self.skip_ws();
        if let Some(b) = self.bool_token_here() {
            return Ok(b);
        }
        if !self.atom_starts_here() {
            return Err(IniParseFail::Raw);
        }
        let v = self.parse_expr()?;
        if self.stopped_at_bool {
            return Ok(v);
        }
        self.skip_ws();
        if self.pos >= self.chars.len() {
            return Ok(v);
        }
        match self.chars[self.pos] {
            // Operator chars / '=' / ';' after a complete expr: C
            // stores the prefix (then errors on the leftover). The
            // fallback stores the prefix without the stderr line
            // (documented limitation).
            b'!' | b'=' | b'~' | b'(' | b')' | b'&' | b'|' | b'^' | b';' => Ok(v),
            // Round 28: a newline ends the statement like `;` does
            // (the statement is complete, bison's default reduction
            // stores the prefix): `E_ALL\nfoo` -> "30719", `foo\nbar`
            // -> "foo" (oracle -d probes). `~"a"\nb` is NOT this arm
            // — there the newline sits inside a quoted segment, so
            // the parse fails and stores nothing (Drop, above).
            b'\n' | b'\r' => Ok(v),
            // A bare `$` at end-of-input silently drops the pair.
            b'$' if self.pos + 1 >= self.chars.len() => Err(IniParseFail::Drop),
            _ => Err(IniParseFail::Raw),
        }
    }

    /// expr := unary (('|'|'&'|'^') unary)* — all three at one
    /// precedence level, left-associative (zend_ini_parser.y:353).
    fn parse_expr(&mut self) -> Result<String, IniParseFail> {
        let mut v = self.parse_unary()?;
        loop {
            if self.stopped_at_bool {
                break;
            }
            self.skip_ws();
            let op = match self.chars.get(self.pos) {
                Some(b'|') => b'|',
                Some(b'&') => b'&',
                Some(b'^') => b'^',
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_unary()?;
            let (a, b) = (ini_atoi(&v), ini_atoi(&rhs));
            let r = match op {
                b'|' => a | b,
                b'&' => a & b,
                _ => a ^ b,
            };
            v = r.to_string();
        }
        Ok(v)
    }

    /// unary := ('~' | '!') unary | concat. `~`/`!` bind tighter
    /// than the binary ops (zend_ini_parser.y:354).
    fn parse_unary(&mut self) -> Result<String, IniParseFail> {
        self.skip_ws();
        if self.pos < self.chars.len() && self.chars[self.pos] == b'~' {
            self.pos += 1;
            let v = self.parse_unary()?;
            return Ok((!ini_atoi(&v)).to_string());
        }
        if self.pos < self.chars.len() && self.chars[self.pos] == b'!' {
            self.pos += 1;
            let v = self.parse_unary()?;
            return Ok(if ini_atoi(&v) == 0 {
                "1".to_string()
            } else {
                "0".to_string()
            });
        }
        self.parse_concat()
    }

    /// var_string_list: atoms concatenated with the gap preserved,
    /// except after a double-quoted atom (its closing rule eats the
    /// trailing spaces). A BOOL token ahead ends the list with the
    /// gap INCLUDED (`E_ALL on` -> "30719 "); any other non-atom
    /// rewinds the gap (it belongs to the end-of-value/comment rule).
    fn parse_concat(&mut self) -> Result<String, IniParseFail> {
        self.skip_ws();
        if !self.atom_starts_here() {
            return Err(IniParseFail::Drop);
        }
        let mut out = String::new();
        let (first, mut prev_kind) = self.parse_atom()?;
        out.push_str(&first);
        loop {
            let gap_start = self.pos;
            self.skip_ws();
            if self.bool_token_here().is_some() {
                if prev_kind != IniAtomKind::DoubleQuoted {
                    out.push_str(
                        std::str::from_utf8(&self.chars[gap_start..self.pos]).unwrap_or(""),
                    );
                }
                self.stopped_at_bool = true;
                return Ok(out);
            }
            if !self.atom_starts_here() {
                self.pos = gap_start;
                return Ok(out);
            }
            if prev_kind != IniAtomKind::DoubleQuoted {
                out.push_str(
                    std::str::from_utf8(&self.chars[gap_start..self.pos]).unwrap_or(""),
                );
            }
            let (text, kind) = self.parse_atom()?;
            out.push_str(&text);
            prev_kind = kind;
        }
    }

    /// One atom. Called only when atom_starts_here() is true.
    fn parse_atom(&mut self) -> Result<(String, IniAtomKind), IniParseFail> {
        self.skip_ws();
        let c = self.chars[self.pos];
        // Parenthesized expr.
        if c == b'(' {
            self.pos += 1;
            let v = self.parse_expr()?;
            self.skip_ws();
            if self.pos < self.chars.len() && self.chars[self.pos] == b')' {
                self.pos += 1;
                return Ok((v, IniAtomKind::Normal));
            }
            return Err(IniParseFail::Drop);
        }
        // Double-quoted string.
        if c == b'"' {
            self.pos += 1;
            return match self.scan_double_quoted(true) {
                Some(s) => Ok((s, IniAtomKind::DoubleQuoted)),
                None => Err(IniParseFail::Drop),
            };
        }
        // Single-quoted string: raw content, no escapes, no var
        // expansion (zend_ini_scanner.l:389).
        if c == b'\'' {
            self.pos += 1;
            let start = self.pos;
            while self.pos < self.chars.len() && self.chars[self.pos] != b'\'' {
                self.pos += 1;
            }
            if self.pos >= self.chars.len() {
                return Err(IniParseFail::Drop);
            }
            let s = String::from_utf8_lossy(&self.chars[start..self.pos]).into_owned();
            self.pos += 1;
            return Ok((s, IniAtomKind::Normal));
        }
        // Variable reference.
        if c == b'$' && self.chars.get(self.pos + 1) == Some(&b'{') {
            return match self.parse_var_ref() {
                Some(s) => Ok((s, IniAtomKind::Normal)),
                None => Err(IniParseFail::Drop),
            };
        }
        // Identifier / number / VALUE_CHAR run. The scanner takes the
        // longest match, ties broken by rule order (CONSTANT/NUMBER
        // before VALUE_CHARS): if the VALUE_CHARS+ run is longer
        // than the structured token, the atom is the literal run
        // (`E_ALL:foo`, `1+2`, `128M`); if they tie, the structured
        // token wins (`E_ALL` -> constant, `1.5` -> "1.5").
        let run_len = self.value_char_run_len(self.pos);
        if c.is_ascii_alphabetic() || c == b'_' {
            let mut i = self.pos;
            while i < self.chars.len()
                && (self.chars[i].is_ascii_alphanumeric() || self.chars[i] == b'_')
            {
                i += 1;
            }
            let ident_len = i - self.pos;
            if run_len > ident_len {
                let s =
                    String::from_utf8_lossy(&self.chars[self.pos..self.pos + run_len]).into_owned();
                self.pos += run_len;
                return Ok((s, IniAtomKind::Normal));
            }
            let name = std::str::from_utf8(&self.chars[self.pos..i])
                .map_err(|_| IniParseFail::Drop)?;
            let s = ini_constant_string(name);
            self.pos = i;
            return Ok((s, IniAtomKind::Normal));
        }
        if c.is_ascii_digit() || (c == b'.' && self.chars.get(self.pos + 1).is_some_and(|d| d.is_ascii_digit()))
            || (c == b'-' && self.chars.get(self.pos + 1).is_some_and(|d| d.is_ascii_digit()))
        {
            let num_len = self.scan_number_len();
            if run_len > num_len {
                let s =
                    String::from_utf8_lossy(&self.chars[self.pos..self.pos + run_len]).into_owned();
                self.pos += run_len;
                return Ok((s, IniAtomKind::Normal));
            }
            let s = String::from_utf8_lossy(&self.chars[self.pos..self.pos + num_len])
                .into_owned();
            self.pos += num_len;
            return Ok((s, IniAtomKind::Normal));
        }
        // Any other VALUE_CHAR start (`,`, `:`, `#`, `[`, `+`, ...):
        // the whole run is one literal TC_STRING. (A zero-length
        // run here would consume nothing and spin parse_concat
        // forever — atom_starts_here already excludes those
        // positions, but fail closed anyway.)
        if crate::zend_type_core::value_is_zero(run_len) {
            return Err(IniParseFail::Drop);
        }
        let s = String::from_utf8_lossy(&self.chars[self.pos..self.pos + run_len]).into_owned();
        self.pos += run_len;
        Ok((s, IniAtomKind::Normal))
    }

    /// Length of the NUMBER token at the cursor
    /// (NUMBER = [-]?LNUM | DNUM, zend_ini_scanner.l:363-367).
    /// Returns 0 when no number starts here.
    fn scan_number_len(&self) -> usize {
        let mut i = self.pos;
        if self.chars.get(i) == Some(&b'-') {
            i += 1;
        }
        let int_start = i;
        while i < self.chars.len() && self.chars[i].is_ascii_digit() {
            i += 1;
        }
        let int_len = i - int_start;
        if crate::zend_type_core::value_is_positive(int_len) {
            // LNUM, optionally followed by . + digits (DNUM).
            if self.chars.get(i) == Some(&b'.') {
                i += 1;
                while i < self.chars.len() && self.chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            return i - self.pos;
        }
        // DNUM starting with '.': .digits
        if self.chars.get(self.pos) == Some(&b'.') {
            let mut j = self.pos + 1;
            while j < self.chars.len() && self.chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > self.pos + 1 {
                return j - self.pos;
            }
        }
        0
    }

    /// Scan double-quoted content starting at the cursor (just after
    /// the opening quote, or at the start of a builder-quoted value).
    /// Escapes per zend_ini_escape_string (Zend/zend_ini_scanner.c:
    /// 287): `\"` -> `"`, `\\` -> `\`, `\$` -> `$`, anything else
    /// keeps the backslash; `${...}` splices in expanded. A closing
    /// `"` ends the scan. With require_close=true, reaching
    /// end-of-input without a quote fails (None); with false, the
    /// content so far is returned. The `C:\path\` special case
    /// (scanner.l: ST_DOUBLE_QUOTES): a `\"` at end-of-input or
    /// before a newline closes the string instead of escaping.
    fn scan_double_quoted(&mut self, require_close: bool) -> Option<String> {
        // Byte buffer: the content is arbitrary bytes (a var value or
        // a quoted literal can hold non-ASCII UTF-8, which must pass
        // through unchanged — pushing bytes as chars would corrupt
        // multi-byte sequences).
        let mut out: Vec<u8> = Vec::new();
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            match c {
                b'"' => {
                    self.pos += 1;
                    return Some(String::from_utf8_lossy(&out).into_owned());
                }
                b'\\' => {
                    if self.pos + 1 >= self.chars.len() {
                        out.push(b'\\');
                        self.pos += 1;
                        continue;
                    }
                    let e = self.chars[self.pos + 1];
                    // `\"` at end-of-input or before a newline is a
                    // closing quote (Windows-path special case).
                    if e == b'"'
                        && (self.pos + 2 >= self.chars.len()
                            || self.chars[self.pos + 2] == b'\n'
                            || self.chars[self.pos + 2] == b'\r')
                    {
                        out.push(b'\\');
                        self.pos += 2;
                        return Some(String::from_utf8_lossy(&out).into_owned());
                    }
                    match e {
                        b'"' | b'\\' | b'$' => out.push(e),
                        _ => {
                            out.push(b'\\');
                            out.push(e);
                        }
                    }
                    self.pos += 2;
                }
                b'$' if self.chars.get(self.pos + 1) == Some(&b'{') => {
                    let v = self.parse_var_ref()?;
                    out.extend_from_slice(v.as_bytes());
                }
                _ => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
        if require_close {
            None
        } else {
            Some(String::from_utf8_lossy(&out).into_owned())
        }
    }

    /// Parse `${NAME}` or `${NAME:-default}` at the cursor (which
    /// must be at `$`, next `{`). The name follows the ST_VARNAME
    /// rules (zend_ini_scanner.l:434): LABEL_CHARs, `:` allowed
    /// unless followed by `-`, leading/trailing whitespace eaten.
    /// Returns None when the reference is malformed (unclosed, bad
    /// name, or a malformed default).
    fn parse_var_ref(&mut self) -> Option<String> {
        // Consume `${`.
        self.pos += 2;
        let name_start = self.pos;
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            // LABEL_CHAR excludes = \n \r \t ; & | ^ $ ~ ( ) { } ! " [ ] NUL.
            if matches!(
                c,
                b'=' | b'\n' | b'\r' | b'\t' | b';' | b'&' | b'|' | b'^' | b'$' | b'~' | b'('
                    | b')' | b'{' | b'}' | b'!' | b'"' | b'[' | b']' | 0
            ) {
                break;
            }
            // `:` ends the name only when followed by `-`.
            if c == b':' && self.chars.get(self.pos + 1) == Some(&b'-') {
                break;
            }
            self.pos += 1;
        }
        let name_raw = std::str::from_utf8(&self.chars[name_start..self.pos]).ok()?;
        let name = name_raw.trim_matches(|c| c == ' ' || c == '\t');
        if name.is_empty() {
            return None;
        }
        if self.pos < self.chars.len() && self.chars[self.pos] == b'}' {
            self.pos += 1;
            return Some(ini_var_lookup(name, None));
        }
        if self.chars.get(self.pos) == Some(&b':')
            && self.chars.get(self.pos + 1) == Some(&b'-')
        {
            // Round 29: C's scanner quirk for one-char varnames with a
            // `:-` fallback (zend_ini_scanner.l:434): the <ST_VARNAME>
            // LABEL_CHAR rule matches a single char, then checks
            // whether the next two chars are `:-`; when the scanned
            // name is exactly one char the check fires and the scanner
            // returns TC_FALLBACK without ever returning TC_VARNAME,
            // so the parse errors and the entry keeps its previous
            // value (`${X:-E_ALL}` errors on the oracle, while
            // `${XY:-E_ALL}`, `${ X:-E_ALL}` and `${X :-E_ALL}` all
            // resolve — the raw name text is 2+ chars there). A
            // one-char name WITHOUT a fallback (`${X}`) parses fine,
            // so only this branch is affected; the `}` branch above
            // is untouched. Nested fallbacks inherit this through
            // parse_var_string_list_text -> parse_var_ref.
            if crate::zend_type_core::value_is_one(name_raw.len()) {
                return None;
            }
            self.pos += 2;
            let default = self.scan_default_text()?;
            // The cursor is at the closing `}`.
            if self.pos >= self.chars.len() || self.chars[self.pos] != b'}' {
                return None;
            }
            self.pos += 1;
            let fallback = parse_var_string_list_text(&default)?;
            return Some(ini_var_lookup(name, Some(&fallback)));
        }
        None
    }

    /// Scan a `${...:-default}` body starting at the cursor, up to
    /// (not consuming) its closing `}`. Returns the raw default text,
    /// or None when it is malformed: end-of-input without a close,
    /// a `;` or a single quote (neither is allowed in a fallback),
    /// or an unbalanced quote. Nested `${...}` nest (depth-tracked);
    /// `$` + any char is a LITERAL_DOLLAR consuming two bytes — so
    /// `$}` eats the closing brace and the var never closes.
    fn scan_default_text(&mut self) -> Option<String> {
        let start = self.pos;
        let mut depth = 0usize;
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            match c {
                b'}' => {
                    if crate::zend_type_core::value_is_zero(depth) {
                        return Some(
                            String::from_utf8_lossy(&self.chars[start..self.pos]).into_owned(),
                        );
                    }
                    depth -= 1;
                    self.pos += 1;
                }
                b'$' => {
                    if self.chars.get(self.pos + 1) == Some(&b'{') {
                        depth += 1;
                        self.pos += 2;
                    } else if self.pos + 1 < self.chars.len() {
                        // LITERAL_DOLLAR: consumes the next char too.
                        self.pos += 2;
                    } else {
                        return None;
                    }
                }
                b'"' => {
                    // Skip a double-quoted span (escapes respected).
                    self.pos += 1;
                    let mut closed = false;
                    while self.pos < self.chars.len() {
                        match self.chars[self.pos] {
                            b'\\' => {
                                self.pos += 2.min(self.chars.len() - self.pos);
                            }
                            b'"' => {
                                self.pos += 1;
                                closed = true;
                                break;
                            }
                            _ => self.pos += 1,
                        }
                    }
                    if !closed {
                        return None;
                    }
                }
                b'\'' | b';' => return None,
                b'\\' => {
                    // `\` + any char is one FALLBACK_CHAR pair.
                    self.pos += 2.min(self.chars.len() - self.pos);
                }
                _ => self.pos += 1,
            }
        }
        None
    }
}

/// Process a `${...:-default}` body: a var_string_list, not an expr
/// (Zend/zend_ini_parser.y:457). Its pieces are FALLBACK_CHAR runs
/// (which include spaces and `|` — `${X:-E_ALL|E_WARNING}` stays
/// literal), nested `${...}` refs, and `"..."` quoted parts. A run
/// that is exactly one identifier resolves as a constant
/// (`${X:-E_ALL}` -> "30719"); anything else stays literal. Returns
/// None when the default is malformed (single quote, `;`, unclosed
/// quote or var).
fn parse_var_string_list_text(text: &str) -> Option<String> {
    let mut p = IniValueParser::new(text);
    let mut out = String::new();
    let mut prev_double_quoted = false;
    loop {
        // A double-quoted part's closing rule eats the following
        // spaces (like at the top level), so skip them here before
        // deciding what comes next (`"a" "b"` -> "ab" in a fallback
        // too; `"a" x` -> "ax", while `x "b"` -> "x b").
        if prev_double_quoted {
            p.skip_ws();
        }
        if p.pos >= p.chars.len() {
            return Some(out);
        }
        let c = p.chars[p.pos];
        if c == b'"' {
            p.pos += 1;
            let s = p.scan_double_quoted(true)?;
            out.push_str(&s);
            prev_double_quoted = true;
            continue;
        }
        if c == b'\'' || c == b';' {
            return None;
        }
        if c == b'$' && p.chars.get(p.pos + 1) == Some(&b'{') {
            let v = p.parse_var_ref()?;
            out.push_str(&v);
            prev_double_quoted = false;
            continue;
        }
        // A FALLBACK_CHAR run: everything except `$` (unless a
        // LITERAL_DOLLAR pair), `;`, `"`, `'`, `}`, `\` (unless a
        // backslash pair), newline. Note: unlike the top level,
        // spaces are part of the run.
        let start = p.pos;
        while p.pos < p.chars.len() {
            let d = p.chars[p.pos];
            if d == b'$' {
                if p.chars.get(p.pos + 1) == Some(&b'{') {
                    break;
                }
                if p.pos + 1 < p.chars.len() {
                    p.pos += 2;
                } else {
                    return None;
                }
            } else if matches!(d, b';' | b'"' | b'\'' | b'}' | b'\n' | b'\r') {
                break;
            } else if d == b'\\' {
                p.pos += 2.min(p.chars.len() - p.pos);
            } else {
                p.pos += 1;
            }
        }
        if p.pos == start {
            return None;
        }
        let run = &p.chars[start..p.pos];
        let run_str = String::from_utf8_lossy(run).into_owned();
        // A run that is exactly one identifier is a constant.
        let is_ident = !run_str.is_empty()
            && (run_str.as_bytes()[0].is_ascii_alphabetic() || run_str.as_bytes()[0] == b'_')
            && run_str
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if is_ident {
            out.push_str(&ini_constant_string(&run_str));
        } else {
            out.push_str(&run_str);
        }
        prev_double_quoted = false;
    }
}

/// Normalize one raw -d value the way C's ini parser would, for the
/// lib-test path (which never saw the startup buffer — see
/// resolve_ini_value). Returns None when C would store nothing (a
/// parse failure with an operator pending).
///
/// Pipeline (each step oracle-probed, see IniValueParser):
/// 1. php_ini_builder's quote rule (main/php_ini_builder.c:63-81):
///    a value whose first char is not alnum and not a quote is
///    wrapped in double quotes by the builder, and the wrapped
///    string is parsed through the normal grammar (round 28: a
///    `"` mid-value closes the quoted segment and the tail is
///    re-tokenized — `~"a"` -> "~a", ` "a"b` -> " ab", `~a"b` ->
///    Drop; leading spaces kept verbatim, `${VAR}` expanded,
///    `~E_ALL` stays literal).
/// 2. Whole-value bool word (round 26): `true|on|yes` -> "1",
///    `false|off|no|none|null` -> "".
/// 3. The grammar-faithful parser (bitwise-only exprs, quoted
///    atoms, var refs, concatenation, prefix/drop rules).
/// This must NOT move into apply_ini_entry: ini_set() stores the
/// raw string (auto_detect_line_endings_2 expects string(2) "on");
/// only the parser normalizes.
fn normalize_ini_value_fallback(raw_value: &str) -> Option<String> {
    if raw_value.is_empty() {
        return Some(String::new());
    }
    let first = raw_value.as_bytes()[0];
    if !first.is_ascii_alphanumeric() && first != b'"' && first != b'\'' {
        // Round 28: parse the builder-wrapped value (`"` + raw +
        // `"`) through the normal grammar instead of scanning the
        // raw value as one quoted atom. C's php_ini_builder_define
        // literally wraps the value in double quotes (main/
        // php_ini_builder.c:63-81), and the ini scanner re-tokenizes
        // the result: a `"` mid-value closes the quoted segment and
        // the tail is parsed as grammar (atoms, operators, more
        // quoted segments). Scanning the whole raw value as one
        // quoted atom returned the raw string for `~"a"` (oracle:
        // "~a"), `"a"b` (oracle: " ab"), `~"a" "b"` (oracle: "~a b")
        // and `~a"b` (oracle: parse error, stores nothing — the
        // wrapped `"~a"b"` leaves its trailing `"` as an unclosed
        // string, which swallows the rest of the buffer; the wrapped
        // parse fails the same way -> Drop, so the pair is skipped
        // and the entry keeps its previous value, like C).
        let wrapped = format!("\"{raw_value}\"");
        let mut p = IniValueParser::new(&wrapped);
        match p.parse_value() {
            Ok(v) => return Some(v),
            Err(IniParseFail::Drop) => return None,
            // Unreachable: the wrapped value starts with a quote,
            // so its first atom always parses or Drops. Fall through
            // to the raw parse rather than inventing a value.
            Err(IniParseFail::Raw) => {}
        }
    }
    if let Some(b) = normalize_ini_bool_word(raw_value) {
        return Some(b);
    }
    let mut p = IniValueParser::new(raw_value);
    match p.parse_value() {
        Ok(v) => Some(v),
        Err(IniParseFail::Drop) => None,
        Err(IniParseFail::Raw) => {
            // A literal string in C: the scanner eats the whitespace
            // around it (the `=` rule eats leading spaces, the
            // end-of-value rule eats trailing ones).
            Some(
                raw_value
                    .trim_matches(|c| c == ' ' || c == '\t')
                    .to_string(),
            )
        }
    }
}

/// Round 37: compile a file-backed primary script through the translated
/// `zend_compile_file.get()` (Zend/zend_language_scanner.l: `open_file_for_scanning`),
/// the path C's `php_execute_script` takes. Returns None when the file
/// could not be opened with plain `fopen` (the caller falls back to
/// `zend_compile_string.get()` on the bytes the bin already read); Some(op_array)
/// otherwise — including Some(NULL) on a compile error, which must NOT
/// fall back (the parse error is already recorded in EG(exception)).
/// The file is opened with plain `fopen`, like C's `cli_seek_file_begin`
/// (sapi/cli/php_cli.c), NOT the PHP stream wrapper: the wrapper enforces
/// `open_basedir`, which C's CLI does not apply to the primary script
/// (bug24313 / bug41655_1 set `open_basedir` outside the test dir and
/// must still run). `opened_path` is filled from the resolved real path,
/// like `php_execute_script`'s `expand_filepath` fill, so the compiled
/// filename stays the real path (round 33). `primary_script` is set like
/// `cli_seek_file_begin` does. The handle is destroyed right after
/// compile, like the translated `compile_filename` does for includes.
fn compile_file_primary(
    filename: &str,
    resolved: Option<&str>,
) -> Option<*mut c::zend_op_array> {
    unsafe {
    let fname_c = CString::new(filename).ok()?;
    let fp = libc::fopen(fname_c.as_ptr(), b"rb\0".as_ptr() as *const c_char);
    if crate::zend_type_core::ptr_is_absent(fp.is_null()) {
        return None;
    }
    let mut fh: s::zend_file_handle = std::mem::zeroed();
    zs::zend_stream_init_fp(
        std::mem::transmute(&mut fh),
        fp as *mut zs::FILE,
        fname_c.as_ptr(),
    );
    if let Some(path) = resolved {
        let cpath = CString::new(path).unwrap();
        fh.opened_path =
            std::mem::transmute(zend_string_init(cpath.as_ptr(), path.len(), false));
    }
    fh.primary_script = true;
    // Round 517: compile through the zend_compile_file.get() pointer,
    // like C's php_execute_script — with OPcache up the primary
    // script is cached/optimized too (and phar's hook sees a
    // phar:// main script); the direct s::compile_file call
    // bypassed both hooks. The pointer is wired in
    // request_startup (base -> phar -> persistent when started).
    let compile = (*c::zend_compile_file.as_ptr()).expect("zend_compile_file wired");
    let op_array = compile(std::mem::transmute(&mut fh), s::ZEND_REQUIRE);
    // The scanner module's extern declaration of this fn is private;
    // call the public definition in zend_stream.rs instead (same
    // function, same layout — the handle pointer is transmuted).
    zs::zend_destroy_file_handle(std::mem::transmute(&mut fh));
    Some(op_array)
    }
}

/// Round 40: compile bytes through the translated `zend_compile_file.get()`
/// on an anonymous temp stream (`tmpfile`), the path C takes for stdin
/// scripts (sapi/cli/php_cli.c: `zend_stream_init_fp(&file_handle,
/// stdin, "Standard input code")` + `php_execute_script`) and for
/// lint (main/main.c: `php_lint_script` → `zend_compile_file.get()`) —
/// NOT `zend_compile_string.get()`. The string path is wrong for both:
/// `compile_string` returns NULL for an empty source (Zend/
/// zend_language_scanner.l:805), so empty stdin exited 255 silently
/// and `php -l` on an empty file reported "Errors parsing"; and it
/// forces the internal encoding (`zend_prepare_string_for_scanning`),
/// so a UTF-8 stdin script under a CP932 internal encoding was
/// never converted and an EUC-JP stdin script died outright (the
/// bin's `read_to_string` fails on non-UTF-8 bytes). The file path
/// (`open_file_for_scanning`) runs `zend_multibyte_set_filter(NULL)`
/// so the encoding is detected and converted, and handles empty
/// input like an empty file (probed: `-f empty.php` already worked).
/// The bytes go through `tmpfile`, not `fmemopen`: the translated
/// stdio fsizer does `fstat(fileno(stream))`, and an fmemopen
/// stream has no fd (`fileno` returns -1, fstat fails, fixup
/// fails with "Failed opening required" — probed in C), while a
/// tmpfile stream has a real fd. `zend_destroy_file_handle`
/// closes the stream (via the llist dtor / `zend_file_handle_dtor`
/// → fclose), like `compile_file_primary` above, so no explicit
/// fclose here. `primary_script` is set like C does for the stdin
/// handle (php_cli.c:916) and `cli_seek_file_begin` does for files.
fn compile_bytes_via_file(bytes: &[u8], filename: &str) -> *mut c::zend_op_array {
    unsafe {
    let fp = libc::tmpfile();
    if crate::zend_type_core::ptr_is_absent(fp.is_null()) {
        return std::ptr::null_mut();
    }
    if !bytes.is_empty() {
        libc::fwrite(
            bytes.as_ptr() as *const libc::c_void,
            1,
            bytes.len(),
            fp,
        );
        libc::rewind(fp);
    }
    let fname_c = CString::new(filename).unwrap();
    let mut fh: s::zend_file_handle = std::mem::zeroed();
    zs::zend_stream_init_fp(
        std::mem::transmute(&mut fh),
        fp as *mut zs::FILE,
        fname_c.as_ptr(),
    );
    fh.primary_script = true;
    let op_array = s::compile_file(&mut fh, s::ZEND_REQUIRE);
    // Same private-extern note as compile_file_primary above.
    zs::zend_destroy_file_handle(std::mem::transmute(&mut fh));
    std::mem::transmute(op_array)
    }
}

/// The `zend_compile_string.get()` path (string sources: `-r`, stdin, eval,
/// lib tests). Kept as a helper so `eval_code_unit` can fall back to it
/// when the file open fails.
/// Round 88: `after_open_tag` selects the compile position. C feeds
/// -r/-B/-R/-E code to zend_eval_string, which compiles with
/// ZEND_COMPILE_POSITION_AFTER_OPEN_TAG (Zend/zend_execute_API.c:1389)
/// — the scanner starts in ST_IN_SCRIPTING with no open tag. The
/// harness used to compile everything at AT_OPEN_TAG, so the bin
/// wrapped the code in `<?php ` (6 bytes) to satisfy it — and that
/// shifted `__COMPILER_HALT_OFFSET__` by exactly 6 (probed: oracle
/// 54, Rust 60 for the same -r code). Raw user code (-r/-B/-R/-E)
/// now compiles AFTER_OPEN_TAG with no wrap; snippets and lib-test
/// code keep AT_OPEN_TAG (they carry their own `<?php` prefix).
fn compile_string_path(
    src: *mut crate::zend_string::zend_string,
    compile_filename: &str,
    after_open_tag: bool,
) -> *mut c::zend_op_array {
    unsafe {
    // Call through the `zend_compile_string.get()` pointer, the real engine
    // dispatch path (set by request_startup above).
    let compile = (*c::zend_compile_string.as_ptr()).expect("zend_compile_string wired");
    let fname = CString::new(compile_filename).unwrap();
    compile(
        src as *mut c::zend_string,
        fname.as_ptr(),
        if after_open_tag {
            s::ZEND_COMPILE_POSITION_AFTER_OPEN_TAG as c::zend_compile_position
        } else {
            s::ZEND_COMPILE_POSITION_AT_OPEN_TAG as c::zend_compile_position
        },
    )
    }
}

/// Round 42: expand a script path the way eval_code_unit does
/// (translated expand_filepath — lexical, realpath-cache
/// populating), or None when it does not resolve. Shared by
/// eval_code_unit and the auto_prepend/auto_append
/// pre-registration below. A NUL in the name resolves to None
/// (the old inline code panicked in CString::new instead).
fn expand_path(filename: &str) -> Option<String> {
    unsafe {
    let cname = CString::new(filename).ok()?;
    let mut realbuf = vec![0 as c_char; 4096];
    let real = mfw::expand_filepath(cname.as_ptr(), realbuf.as_mut_ptr());
    if crate::zend_type_core::ptr_is_absent(real.is_null()) {
        None
    } else {
        Some(
            { php_zend_helpers::c_cstr_from_ptr(real) }
                .to_string_lossy()
                .into_owned(),
        )
    }
    }
}

/// Round 42: register a primary script's real path in
/// EG(included_files) BEFORE the auto_prepend file runs — the
/// block php_execute_script_ex runs before the prepend
/// (main/main.c:2647-2657), so get_included_files() inside the
/// prepend already lists the main script first (probed: [main,
/// prepend] for -f). The -S server does NOT pre-register: its
/// dispatch handle is a FILENAME handle, and the C condition is
/// `primary_file->type != ZEND_HANDLE_FILENAME` — probed: a
/// served prepend sees [prepend] only, the served script sees
/// [prepend, main]. So this is gated on !SERVER_MODE. The
/// stdin / "Command line *" names are never registered (same
/// skip rule as eval_code_unit's own registration, which runs
/// again after compile — a duplicate add is a no-op).
fn register_primary_included_file(filename: &str) {
    unsafe {
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 547: CGI's primary handle is a filename handle
        // too (php_fopen_primary_script), so no pre-registration.
        return;
    }
    if matches!(
        filename,
        "Standard input code"
            | "Command line code"
            | "Command line begin code"
            | "Command line run code"
            | "Command line end code"
    ) {
        return;
    }
    if let Some(path) = expand_path(filename) {
        let zstr = zend_string_init(path.as_ptr() as *const c_char, path.len(), false);
        let added = h::zend_hash_add_empty_element(
            std::mem::transmute(&raw mut (*ea::executor_globals.as_ptr()).included_files),
            std::mem::transmute(zstr),
        );
        if crate::zend_type_core::ptr_is_absent(added.is_null()) {
            // Duplicate key: the hash did not take ownership.
            zend_string_release(std::mem::transmute(zstr));
        }
    }
    }
}

/// Round 42: compile a file by NAME through the translated
/// `zend_compile_file.get()` on a filename handle (the
/// `zend_stream_init_filename` path C's php_execute_script_ex
/// uses for auto_prepend/auto_append files) — NOT the plain-
/// fopen path compile_file_primary uses for the primary script.
/// The filename handle goes through the stream wrapper, so the
/// name resolves via include_path (probed: a prepend found in
/// include_path runs) and a missing file prints C's "Failed
/// opening required" warning+fatal (probed: rc 255, main
/// skipped). The translated `compile_filename` helper
/// (require's machinery) builds the handle, compiles, registers
/// opened_path in EG(included_files) and destroys the handle;
/// the filename string is copied by init_filename_ex, so the
/// caller's copy is released here.
fn compile_file_by_name(filename: &[u8]) -> *mut c::zend_op_array {
    unsafe {
    let fname = zend_string_init(filename.as_ptr() as *const c_char, filename.len(), false);
    let op = s::compile_filename(s::ZEND_REQUIRE, std::mem::transmute(fname));
    zend_string_release(std::mem::transmute(fname));
    std::mem::transmute(op)
    }
}

/// Round 42: read PG(auto_prepend_file)/PG(auto_append_file)
/// (main/main.c:852: OnUpdateString into core_globals.get()). Unset
/// or empty → None, matching C's `PG(x) && PG(x)[0]` guard in
/// php_execute_script_ex. Returned as bytes: the value is a C
/// string, and the filename handle below takes raw bytes + len.
fn auto_prepend_append() -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    unsafe {
    let read = |p: *mut c_char| -> Option<Vec<u8>> {
        if crate::zend_type_core::ptr_is_absent(p.is_null()) {
            return None;
        }
        let b = { php_zend_helpers::c_cstr_from_ptr(p) }.to_bytes();
        if b.is_empty() {
            None
        } else {
            Some(b.to_vec())
        }
    };
    (
        read((*mm::core_globals.as_ptr()).auto_prepend_file),
        read((*mm::core_globals.as_ptr()).auto_append_file),
    )
    }
}

/// Round 42: execute one auto_prepend/auto_append file the way
/// C's zend_execute_script(ZEND_REQUIRE, ...) does — compile by
/// name (include_path resolution, "Failed opening required" on
/// a missing file) then execute. Returns (forced, aborted):
/// aborted is true when the step FAILED — compile NULL,
/// uncaught exception, OR unwind-exit (zend_exception_error
/// returns FAILURE even for unwind-exit: "further execution
/// should still be aborted" — probed: exit() in the prepend
/// skips the main script, exit() in the main skips the append).
/// The display name is the lossy decode; the compile step uses
/// the raw bytes.
fn execute_auto_file(path: &[u8], cli_mode: bool) -> (Option<i32>, bool, bool) {
    let name = String::from_utf8_lossy(path);
    eval_code_unit_full("", &name, cli_mode, false, None, Some(path), false)
    }

/// Round 43: VCWD_CHDIR_FILE(filename) — chdir to the directory
/// holding `filename`, returning the previous cwd for the restore.
/// None when there is no directory part (chdir(".") would be a
/// no-op) or the cwd cannot be saved / the chdir fails (C ignores
/// the chdir result too, but only restores when it saved a cwd).
fn chdir_to_script_dir(filename: &str) -> Option<std::path::PathBuf> {
    let parent = std::path::Path::new(filename).parent()?;
    if parent.as_os_str().is_empty() {
        return None;
    }
    let old = std::env::current_dir().ok()?;
    std::env::set_current_dir(parent).ok()?;
    Some(old)
}

/// Round 42: mirrors php_execute_script_ex's prepend → primary
/// → append chain (main/main.c:2673-2681). Each step is a
/// zend_execute_script(ZEND_REQUIRE, ...); a step that returns
/// FAILURE skips the rest. `primary` is the already-chosen eval
/// for the main script (Execute path or one -F line). Returns
/// the "forced" exit code of the last step that produced one
/// (like eval_code_unit), or None — the caller reads
/// EG(exit_status) after the tail, as usual — plus the decline
/// signal (round 43): true when the primary completed normally
/// with return value exactly `false` AND the append (if any)
/// also completed without aborting, i.e. the whole dispatch
/// succeeded in C's sense (php_execute_script_ex returned
/// SUCCESS with retval IS_FALSE). A prepend/primary/append abort
/// means no decline, even if the primary returned false before
/// a later step failed — C only tests retval when result is
/// SUCCESS (sapi/cli/php_cli_server.c:2301-2306).
fn execute_with_auto_files(
    primary: impl FnOnce() -> (Option<i32>, bool, bool),
    cli_mode: bool,
) -> (Option<i32>, bool) {
    let (pre, app) = auto_prepend_append();
    let mut forced = None;
    if let Some(pre) = &pre {
        let (f, aborted, _) = execute_auto_file(pre, cli_mode);
        if f.is_some() {
            forced = f;
        }
        if aborted {
            return (forced, false);
        }
    }
    let (f, aborted, retval_is_false) = primary();
    if f.is_some() {
        forced = f;
    }
    if aborted {
        return (forced, false);
    }
    if let Some(app) = &app {
        let (f, aborted, _) = execute_auto_file(app, cli_mode);
        if f.is_some() {
            forced = f;
        }
        if aborted {
            return (forced, false);
        }
    }
    (forced, retval_is_false)
    }

/// Round 43: one php_execute_script_ex dispatch — the unit the
/// Execute arm runs for a file-backed primary script: register
/// the primary in included_files, chdir to its directory (unless
/// no_chdir), run the prepend → primary → append chain, restore
/// the cwd. Returns (forced, declined) — the chain's forced exit
/// code plus its decline signal (see execute_with_auto_files).
/// C's php_execute_script_ex chdirs to the primary script's
/// directory before the prepend (main/main.c:2636-2643) unless
/// SAPI_OPTION_NO_CHDIR is set — the CLI sets it
/// (php_cli.c:674), so -f/stdin/-F/-r never chdir; the -S server
/// does not (the router dispatch sets it only for the router,
/// php_cli_server.c:2296-2299), so served scripts run with cwd =
/// their own directory and restore it after the append
/// (main/main.c:2703-2712). The harness chain never did this: a
/// served script's relative reads resolved against the server's
/// launch cwd (probed: /sub/index.php read rel.txt from the
/// launch dir, not from sub/). Gated on chdir_to_script (server
/// dispatch only, router excluded — probed: the oracle router
/// runs with the launch cwd). The restore runs on the normal
/// path only: a fatal longjmps past C's restore too (the
/// dispatch's zend_try catches it and the server survives —
/// probed), so the cwd stays at the dead script's dir until the
/// next dispatch chdirs it elsewhere; the next served script
/// chdirs first, and the router is the only path that can
/// observe it.
fn execute_file_script(
    code: &str,
    filename: &str,
    cli_mode: bool,
    resolve_filename: bool,
    stdin_bytes: Option<&[u8]>,
    via_filename: Option<&[u8]>,
    chdir_to_script: bool,
    // Round 88: compile string code AFTER_OPEN_TAG (see
    // compile_string_path) — threaded from run_script_inner.
    after_open_tag: bool,
) -> (Option<i32>, bool) {
    register_primary_included_file(filename);
    let chdir_old = if chdir_to_script {
        chdir_to_script_dir(filename)
    } else {
        None
    };
    let (forced, declined) = execute_with_auto_files(
        || {
            eval_code_unit_full(code, filename, cli_mode, resolve_filename, stdin_bytes, via_filename, after_open_tag)
        },
        cli_mode,
    );
    if let Some(old) = chdir_old {
        let _ = std::env::set_current_dir(&old);
    }
    (forced, declined)
    }

/// Round 32: compile + optimize + execute ONE code string inside
/// the current request, mirroring zend_eval_string_ex(code, NULL,
/// filename, 1) — the unit C's PROCESS_STDIN loop evaluates per
/// line (and the unit the Execute path runs once). Returns
/// Some(255) when a compile error or uncaught exception was
/// printed (the caller then sets EG(exit_status)=255, which is
/// what stops C's `while (EG(exit_status) == SUCCESS)` loop —
/// probed: after a throw in -R code the next line never runs, but
/// -E still does), and None when the unit completed normally
/// (including unwind-exit and a handler-swallowed exception) — the
/// caller then reads EG(exit_status) AFTER request_tail, which may
/// itself set 255 for a swallowed shutdown exception (bug77751,
/// round 18). Does NOT run request_tail and does NOT restore
/// EG(bailout): the caller runs both once at the end, so the loop
/// can eval many units in one request. A true fatal (E_ERROR
/// longjmp) bypasses this entirely via the sigsetjmp catch in
/// run_script_inner — like C's do_cli try, which also skips -E on
/// a real fatal.
/// Round 42: the second return value is the php_execute_script
/// abort signal — true when the unit FAILED in
/// zend_execute_script's sense (compile NULL, uncaught
/// exception, or unwind-exit; zend_exception_error returns
/// FAILURE even for unwind-exit), false when it completed
/// normally or its exception was swallowed by a handler. The
/// auto_prepend/auto_append chain (execute_with_auto_files)
/// needs it: exit() in the prepend must skip the main script
/// even though the exit code itself comes out as None.
/// Round 43: the third return value is whether the unit's return
/// value is exactly `false` — the -S router-decline test (C's
/// dispatch_router: decline = Z_TYPE(retval) == IS_FALSE).
/// It is false on every abort path (a return value only exists
/// when the unit completed normally) and is only read for the
/// primary unit of a router dispatch (see execute_with_auto_files).
/// `via_filename` selects the filename-handle compile path for
/// auto_prepend/auto_append files (see compile_file_by_name);
/// None keeps the existing string / fp-file / stdin-bytes
/// selection.
fn eval_code_unit_full(
    code: &str,
    filename: &str,
    cli_mode: bool,
    resolve_filename: bool,
    stdin_bytes: Option<&[u8]>,
    via_filename: Option<&[u8]>,
    // Round 88: compile string code AFTER_OPEN_TAG (see
    // compile_string_path) — true only for raw -r/-B/-R/-E code.
    after_open_tag: bool,
) -> (Option<i32>, bool, bool) {
    unsafe {
    // Round 49: C clears PG(during_request_startup) at the top of
    // php_execute_script (main/main.c:2634) — from here on, errors
    // attribute to the running code, not "PHP Request Startup".
    // Every execute path funnels through here (Execute arm,
    // PROCESS_STDIN loop, auto_prepend/auto_append chain), so this
    // is the one place to clear the flag request_startup set (see
    // the per-request boundary there). The lint path never calls
    // this function, so a lint compile error keeps the startup
    // attribution, like C's do_cli lint (which never executes).
    // Idempotent: the prepend/primary/append chain calls this
    // three times per request; only the first clear matters.
    (*mm::core_globals.as_ptr()).during_request_startup = false;
    // Round 33: C's php_execute_script compiles the primary script
    // via zend_compile_file.get() with the file handle's opened_path —
    // the expanded real path (main/main.c: php_execute_script
    // fills opened_path via expand_filepath when unset; do_cli's
    // cli_seek_file_begin likewise). The harness compiled via
    // zend_compile_string.get() with the path as given, so parse errors
    // named the relative path and __FILE__ was relative too
    // (probed: oracle `-f bad.php` names the absolute path,
    // `./bad.php` and `../probe-r33/bad.php` canonicalize, and
    // __FILE__ is absolute; the -F file behaves the same).
    // Resolve ONLY when the caller knows a real file was opened
    // (the CLI's -f path via run_script_file, the -F file in the
    // PROCESS_STDIN arm). C resolves because it OPENS the file;
    // eval'd code (zend_eval_string: -r, -B/-R/-E, and the
    // lib-test "test.php" stand-in) keeps the name as given.
    // The first attempt resolved unconditionally here — wrong:
    // the translated expand_filepath resolves LEXICALLY
    // (virtual_file_ex with CWD_FILEPATH joins the cwd even for
    // nonexistent names), so "Command line run code" became
    // "/.../Command line run code" and lib-test "test.php"
    // became absolute, breaking 7 tests. Gate on the flag.
    // The lint path does NOT resolve (probed round 31: oracle `-l
    // bad.php` names "bad.php") — it never calls this function.
    // Resolve with the translated expand_filepath (not
    // std::fs::canonicalize): like C it also populates the
    // realpath cache (see the included_files block below).
    let resolved: Option<String> = if resolve_filename {
        expand_path(filename)
    } else {
        None
    };
    let compile_filename: &str = resolved.as_deref().unwrap_or(filename);
    // Round 38: the zend_string for the compile_string path is built
    // lazily, only when that path is actually taken — the compile_file
    // path never needs it, and building it up front panicked
    // (CString::new().unwrap() -> NulError) on any file containing an
    // embedded NUL byte. Probed: the oracle serves `A\0garbageB` for
    // such a file (the scanner treats the NUL as inline HTML); the
    // CLI -f and the -S server both died with the panic instead.
    // Built from the raw pointer, not a CString: the buffer is
    // length-delimited (zend_string_init copies len bytes), so an
    // embedded NUL is fine here too — this also covers NUL bytes in
    // stdin code, which CString::new would likewise reject.
    let mut src: *mut crate::zend_string::zend_string = std::ptr::null_mut();
    // Round 37: file-backed scripts (CLI `-f` via run_script_file, the
    // `-F` file in the PROCESS_STDIN arm) compile through the translated
    // `zend_compile_file.get()` (Zend/zend_language_scanner.l:
    // `open_file_for_scanning`), the path C's `php_execute_script`
    // takes — NOT `zend_compile_string.get()`. That matters for
    // `zend.multibyte`: `open_file_for_scanning` runs
    // `zend_multibyte_set_filter(NULL)`, so the script encoding is
    // detected from the file (BOM / `zend.script_encoding`) and the
    // whole buffer is converted to the internal encoding before
    // scanning, while `zend_prepare_string_for_scanning` (the
    // compile_string path) forces the internal encoding. Compiling a
    // UTF-8 file through `compile_string` with a CP932 internal
    // encoding mangles it into a parse error (zend_multibyte-02) and
    // skips the conversion entirely for EUC-JP / ISO-8859-1
    // (zend_multibyte-03/-05/-13). String sources (`-r`, stdin, eval,
    // lib tests) keep `compile_string` — the oracle treats them the
    // same way (`zend_prepare_string_for_scanning`).
    // Round 71: whether this unit compiled through the FILE path
    // (zend_compile_file.get()) or the STRING path
    // (zend_compile_string.get()). Only the file path runs through
    // zend_execute_scripts, which calls the user exception
    // handler for an uncaught exception (Zend/zend.c:2003-2004);
    // the string path runs through zend_eval_stringl_ex, which
    // goes straight to zend_exception_error
    // (Zend/zend_execute_API.c:1438-1445, handle_exceptions=1)
    // and never calls the handler. The harness called the handler
    // for every unit, so `-r 'set_exception_handler(...); throw
    // ...'` swallowed the exception (rc 0) while the oracle
    // fatals (rc 255). File-compiled: auto_prepend/auto_append
    // (via_filename), stdin scripts (stdin_bytes — C runs stdin
    // through php_execute_script on an fp handle,
    // sapi/cli/php_cli.c:915), -f/-F (resolve_filename). String:
    // -r/-B/-R/-E and the lib-test stand-ins.
    let mut file_compiled = false;
    let op_array: *mut c::zend_op_array = if let Some(bytes) = via_filename {
        // Round 42: an auto_prepend/auto_append file compiles by
        // name through the stream wrapper (see
        // compile_file_by_name) — `code` is unused on this path.
        file_compiled = true;
        compile_file_by_name(bytes)
    } else if let Some(bytes) = stdin_bytes {
        // Round 40: a stdin script compiles through
        // `zend_compile_file.get()` on the raw bytes (see
        // `compile_bytes_via_file`) — the path C's CLI takes for
        // stdin. `code` is unused on this path (the bin passes "").
        file_compiled = true;
        compile_bytes_via_file(bytes, compile_filename)
    } else if resolve_filename {
        match compile_file_primary(filename, resolved.as_deref()) {
            Some(op) => {
                file_compiled = true;
                op
            }
            // Unreachable in practice (the bin already read the file),
            // but keep today's behavior instead of failing outright.
            None => {
                src = zend_string_init(code.as_ptr() as *const c_char, code.len(), false);
                compile_string_path(src, compile_filename, after_open_tag)
            }
        }
    } else {
        src = zend_string_init(code.as_ptr() as *const c_char, code.len(), false);
        compile_string_path(src, compile_filename, after_open_tag)
    };
    if crate::zend_type_core::ptr_is_absent(op_array.is_null()) {
        if cli_mode {
            // C's zenderror throws a ParseError exception instead of
            // printing; the caller prints it via zend_exception_error
            // (like zend_eval_stringl does). Without this the CLI
            // exits 255 with no message at all.
            if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
                let ex_obj = (*ea::executor_globals.as_ptr()).exception;
                ex::zend_exception_error(std::mem::transmute(ex_obj), z::E_PARSE);
            }
            return (Some(255), true, false);
        }
        assert!(crate::zend_type_core::ptr_is_present(op_array.is_null()), "compile_string returned NULL for {code:?}");
    }
    // Round 19: the main script is compiled via zend_compile_string.get(),
    // so its op_array type is ZEND_EVAL_CODE — but a file-compiled
    // primary script is ZEND_USER_FUNCTION, and
    // get_active_function_name returns "main" only for
    // ZEND_USER_FUNCTION (it prints "Unknown" for eval code). Without
    // this, warnings raised in the main script read "Warning:
    // Unknown:" instead of "Warning: main():" (4 serialization
    // tests). Set it right after compile, before the optimizer
    // copies the struct (the optimizer preserves the type).
    { (*op_array).type_0 = c::ZEND_USER_FUNCTION as u8; }
    // Round 19: mirror php_execute_script (main/main.c:2656) —
    // register the primary script's real path in EG(included_files),
    // so get_included_files() lists it first (the include machinery
    // already adds included files; only the main script was missing).
    // C only does this when the file was opened from a path (not
    // stdin: filename is "Standard input code", and not -r: "Command
    // line code" fails expand_filepath) and uses the expanded real
    // path. Round 33: reuse the resolution above (same path,
    // already canonicalized); a NULL return (unresolvable) adds
    // nothing, like C.
    if filename != "Standard input code"
        && filename != "Command line code"
        && filename != "Command line begin code"
        && filename != "Command line run code"
        && filename != "Command line end code"
    {
        if let Some(path) = &resolved {
            let zstr = zend_string_init(path.as_ptr() as *const c_char, path.len(), false);
            let added = h::zend_hash_add_empty_element(
                std::mem::transmute(&raw mut (*ea::executor_globals.as_ptr()).included_files),
                std::mem::transmute(zstr),
            );
            if crate::zend_type_core::ptr_is_absent(added.is_null()) {
                // Duplicate key: the hash did not take ownership.
                zend_string_release(std::mem::transmute(zstr));
            }
        }
    }
    // Round 76: the optimizer does NOT run here any more (the
    // round-10 `zend_optimize_script(script, -1, 0)` call is gone).
    // C's CLI never optimizes: `zend_optimize_script` is only
    // called by ext/opcache, and CLI defaults to
    // `opcache.enable_cli=0` — verified this round: even with
    // `opcache.enable_cli=1` the oracle leaves the CLI scripts
    // list empty and does not merge echoes. Running it here
    // produced observable divergences that no per-function
    // carve-out can fix in general: round 73's SCCP folding of
    // `serialize(1/3)` (startup `serialize_precision` baked into
    // the folded constant, `ini_set` then had no effect) and this
    // round's block-pass compression of consecutive constant
    // ECHOs (Zend/Optimizer/block_pass.c: "compress consecutive
    // ECHO's") — `echo "ab"; echo "cd";` became one write, so a
    // chunk_size=2 output handler saw `abcd` once instead of
    // `ab` then `cd`. `eval()` and `include` never ran it (C's
    // `zend_optimize` returns early for ZEND_EVAL_CODE, and the
    // harness never called it on included files), which is why
    // those paths already matched. The translated optimizer
    // modules stay in the crate (they are still exercised by
    // nothing in CLI mode, exactly like C's CLI) and
    // `zend_optimizer_startup()` still runs once in
    // `request_startup` — harmless, it only builds the
    // func_info database.
    // Round 625: queue the main op_array for destruction in
    // request_tail (see MAIN_OP_ARRAYS).
    MAIN_OP_ARRAYS.lock().unwrap().push(op_array as usize);
    let mut retval: e::zval = std::mem::zeroed();
    e::zend_execute(op_array as *mut e::zend_op_array, &mut retval);
    // Round 506: mirror zend_execute_script (Zend/zend.c:1999-2002) —
    // a delayed OOM queued by an allocation that crossed the soft
    // limit is delivered here when no VM interrupt / call check
    // delivered it during execution (concat/SplFixedArray clone as
    // the last statement, gzpassthru/simplexml loops that stop on
    // ZEND_HAS_OOM and return). The harness never delivered it: the
    // script exited 0 with no fatal and the output buffers flushed
    // whole. zend_handle_delayed_oom prints the "Allowed memory
    // size" fatal (discarding output buffers via php_error_cb) and
    // leaves an unwind-exit exception, which the cli_mode branch
    // below must report as the fatal it is (exit 255), not as a
    // plain exit() — track that it fired.
    let delayed_oom_fired = (*ea::executor_globals.as_ptr()).delayed_oom.state as u32 != 0;
    if delayed_oom_fired {
        crate::zend_alloc::zend_handle_delayed_oom();
    }
    // Round 43: the script's return value (IS_UNDEF when it never
    // returned — throw, exit(), or no return statement). Only the
    // exact `false` matters (the router-decline test); read it now,
    // before the exception paths below clear the slot.
    let retval_is_false = retval.u1.type_info == z::IS_FALSE as u32;
    if crate::zend_type_core::ptr_is_present(src.is_null()) {
        zend_string_release(src);
    }
    if cli_mode && crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
        // Round 17: exit()/die() throws an unwind-exit exception
        // (zend_ce_unwind_exit, via zend_throw_unwind_exit from
        // zif_exit). C's php_execute_simple_script returns
        // EG(exit_status) for it — 0 by default, or the exit()/die()
        // argument — instead of printing a fatal and exiting 255.
        // Round 32: clear the exception slot (C's
        // zend_eval_stringl_ex clears it via zend_exception_error,
        // which just NULLs it for unwind-exit, no print): the loop
        // evals the next unit with a clean slot, or the VM unwinds
        // immediately and the -E code never runs (probed: exit(3)
        // in -R still runs -E, while the throw path — which clears
        // via zend_exception_error — already did).
        let ex_obj = (*ea::executor_globals.as_ptr()).exception;
        if ex::zend_is_unwind_exit(std::mem::transmute(ex_obj)) {
            (*ea::executor_globals.as_ptr()).exception = std::ptr::null_mut();
            // Round 506: an unwind-exit left by the delayed-OOM
            // delivery above is a fatal (zend_exception_error
            // returns FAILURE for it and do_cli exits 255), not an
            // exit() carrying EG(exit_status).
            if delayed_oom_fired {
                return (Some(255), true, false);
            }
            return (None, true, retval_is_false);
        }
        // Uncaught exception: mirror php_execute_script, which calls
        // zend_exception_error and exits 255. Print it before the
        // request tail (C prints the fatal before RSHUTDOWN flushes
        // the output buffers), then return the full capture.
        // Round 19: mirror zend_execute_script (Zend/zend.c:2004)
        // first — an uncaught exception goes to the user exception
        // handler, if one is set, before the fatal is printed. The
        // handler runs with the exception as its argument; if it
        // throws, the NEW exception is what gets printed (bug76536:
        // the handler re-throws, so the fatal is the second
        // ErrorException, "thrown in" the handler, with the
        // handler-invocation frame in its trace); if it returns
        // normally the exception is swallowed and the request ends
        // with EG(exit_status) instead of a fatal (a handler that
        // only logs lets the script "succeed" with exit 0). The
        // translated zend_user_exception_handler is faithful to C
        // (including the early return for unwind-exit, already
        // handled above) and the bailout inside it longjmps to the
        // catch above when the handler's throw is printed via
        // zend_throw_exception_internal, so the code after it only
        // runs when no fatal was printed.
        // Round 71: the handler call above is zend_execute_scripts
        // behavior — file-compiled units only (see `file_compiled`
        // at the compile selection above). String-compiled units
        // (-r/-B/-R/-E, eval'd code) go through
        // zend_eval_stringl_ex, which never calls the handler.
        if file_compiled
            && (*ea::executor_globals.as_ptr()).user_exception_handler.u1.type_info
                != z::IS_UNDEF as u32
        {
            z::zend_user_exception_handler();
        }
        if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
            let ex_obj = (*ea::executor_globals.as_ptr()).exception;
            ex::zend_exception_error(std::mem::transmute(ex_obj), z::E_ERROR);
            return (Some(255), true, retval_is_false);
        }
        // The handler swallowed the exception: fall through to the
        // normal return below; the exit code is EG(exit_status).
    }
    (None, false, retval_is_false)
    }
}

/// Round 42: thin wrapper over eval_code_unit_full preserving
/// the old return contract (Some(255) = fatal printed, None =
/// completed normally incl. unwind-exit) for the -B/-R/-F/-E
/// and Execute call sites that do not need the abort signal.
fn eval_code_unit(
    code: &str,
    filename: &str,
    cli_mode: bool,
    resolve_filename: bool,
    stdin_bytes: Option<&[u8]>,
    // Round 88: compile string code AFTER_OPEN_TAG (see
    // compile_string_path) — true for raw -B/-R/-E code.
    after_open_tag: bool,
) -> Option<i32> {
    eval_code_unit_full(code, filename, cli_mode, resolve_filename, stdin_bytes, None, after_open_tag).0
    }

/// Round 32: set $argn (the line, trailing \n/\r stripped) and
/// $argi (the 1-based line index) in EG(symbol_table) for one
/// PROCESS_STDIN line (php_cli.c:1015-1018: ZVAL_STRINGL/ZVAL_LONG
/// + zend_hash_str_update). The update copies the zvals (addrefing
/// the string), so the stack zvals are left to leak like the
/// harness's other per-request CStrings — the CLI is short-lived.
fn set_argn_argi(line: &[u8], index: i64) {
    unsafe {
    let mut argn = h::_zval_struct {
        value: h::_zend_value { lval: 0 },
        u1: h::C2RustUnnamed_0 { type_info: 0 },
        u2: h::C2RustUnnamed { next: 0 },
    };
    let zstr = zend_string_init(line.as_ptr() as *const c_char, line.len(), false);
    argn.value.str_0 = std::mem::transmute(zstr);
    argn.u1.type_info = z::IS_STRING_EX as u32;
    h::zend_hash_str_update(
        std::mem::transmute(&raw mut (*ea::executor_globals.as_ptr()).symbol_table),
        b"argn\0".as_ptr() as *const c_char,
        4,
        &raw mut argn,
    );
    let mut argi = h::_zval_struct {
        value: h::_zend_value { lval: 0 },
        u1: h::C2RustUnnamed_0 { type_info: 0 },
        u2: h::C2RustUnnamed { next: 0 },
    };
    argi.value.lval = index;
    argi.u1.type_info = z::IS_LONG as u32;
    h::zend_hash_str_update(
        std::mem::transmute(&raw mut (*ea::executor_globals.as_ptr()).symbol_table),
        b"argi\0".as_ptr() as *const c_char,
        4,
        &raw mut argi,
    );
    }
}

/// Round 68: the deprecated/removed-directive check, extracted from
/// run_script_inner (see there for the history). C runs it at the end
/// of php_module_startup (main/main.c:2432-2497, "Check for deprecated
/// directives"), AFTER `module_initialized = true` (main.c:2426) and
/// after every MINIT, reading the php.ini / -d values with
/// cfg_get_long() from (*configuration_hash.as_ptr()). Once per process, like C's
/// one php_module_startup: a second run would re-print the
/// allow_url_include deprecation (and, in the lib-test process, the
/// guard also keeps the later run_script_inner calls from re-firing
/// it). The flag is set before the loop runs: an E_CORE_ERROR bails
/// out of the process (CLI rc 1, -S exit 1), so no re-entry can
/// observe a half-run state.
static DIRECTIVE_CHECKS_DONE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn check_deprecated_removed_directives() {
    unsafe {
    if DIRECTIVE_CHECKS_DONE.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    // Round 18: deprecated/removed-directive check (main/main.c,
    // php_module_startup, "Check for deprecated directives").
    // The harness never calls php_module_startup, so -d
    // allow_url_include=1 was silent (highlight_file.phpt expects
    // "Deprecated: Directive 'allow_url_include' is deprecated in
    // Unknown on line 0" first). An E_CORE_ERROR here bails out via
    // the installed EG(bailout), like C's zend_try/zend_catch
    // around the loop. The "Unknown on line 0" origin comes free:
    // no script is executing yet. The check calls zend_error
    // directly (not php_error_docref), so php_verror never
    // attributes it to "PHP Startup" — the oracle's fatal has no
    // such prefix either.
    let directive_checks: [(::core::ffi::c_int, *const c_char, *const c_char); 19] = [
        (
            z::E_DEPRECATED,
            b"Directive '%s' is deprecated\0" as *const u8 as *const c_char,
            b"allow_url_include\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"allow_call_time_pass_reference\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"asp_tags\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"define_syslog_variables\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"highlight.bg\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"magic_quotes_gpc\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"magic_quotes_runtime\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"magic_quotes_sybase\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"register_globals\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"register_long_arrays\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"safe_mode\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"safe_mode_gid\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"safe_mode_include_dir\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"safe_mode_exec_dir\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"safe_mode_allowed_env_vars\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"safe_mode_protected_env_vars\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"zend.ze1_compatibility_mode\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"track_errors\0" as *const u8 as *const c_char,
        ),
        (
            z::E_CORE_ERROR,
            b"Directive '%s' is no longer available in PHP\0" as *const u8
                as *const c_char,
            b"disable_classes\0" as *const u8 as *const c_char,
        ),
    ];
    for (level, phrase, name) in directive_checks {
        // Round 19: C reads these with cfg_get_long() (main/main.c),
        // i.e. from configuration_hash.get() — the raw php.ini / -d values,
        // NOT the live ini entries. That matters for removed
        // directives, which have no entry at all: -d magic_quotes_gpc=1
        // must still fatal (get_cfg_var_variation8), and it only
        // lands in configuration_hash.get() (via php_init_config's
        // ini_entries parse). Round 18 used zend_ini_long() on the
        // live table because the hash was never filled; now that
        // php_init_config runs (see request_startup), use the C
        // source. cfg_get_long sets the out-param to 0 and returns
        // FAILURE when the key is absent, so a missing directive
        // reads 0 exactly like the old path.
        let mut value: z::zend_long = 0;
        if crate::zend_type_core::ptr_is_present(name.is_null()) {
            let _ = ini::cfg_get_long(name, &mut value);
        }
        if crate::zend_type_core::value_is_nonzero(value) {
            z::zend_error(level, phrase, name);
        }
    }
    }
}

fn run_script_inner(
    code: &str,
    filename: &str,
    ini: &[(&str, &str)],
    cli_mode: bool,
    argv: &[String],
    cli_run_mode: CliRunMode<'_>,
    resolve_filename: bool,
    stdin_bytes: Option<&[u8]>,
    // Round 60: compile the primary by filename through the stream
    // wrapper (see eval_code_unit_full's via_filename) instead of
    // the pre-read code — Some only for a -S router the dispatch
    // could not read (missing file, or a directory: the stream
    // wrapper's S_ISREG check fails); None everywhere else.
    via_filename: Option<&[u8]>,
    // Round 43: chdir to the primary script's directory around the
    // Execute chain (see the Execute arm) — true only for -S served
    // scripts; the CLI never chdirs (SAPI_OPTION_NO_CHDIR) and the
    // router dispatch must not either.
    chdir_to_script: bool,
    // Round 43: the -S router decline target (see DeclineTarget) —
    // Some only for a router dispatch; None everywhere else.
    decline: Option<DeclineTarget<'_>>,
    // Round 88: compile string code AFTER_OPEN_TAG (see
    // compile_string_path) — true only for raw -r code via
    // run_script_named_raw; the -B/-R/-E units pass true directly
    // at their eval_code_unit calls below.
    compile_after_open_tag: bool,
) -> (Vec<u8>, i32) {
    unsafe {
    let _mm = crate::init_mm_for_tests();
    if cli_mode {
        // Route engine errors into the output capture (see cli_error_cb).
        z::zend_error_cb.set(Some(cli_error_cb));
    }
    // Round 42: suppress the fatal backtrace for the startup
    // sequence below (see SUPPRESS_FATAL_BACKTRACE); cleared just
    // before the mode dispatch, so the script phase shows it.
    SUPPRESS_FATAL_BACKTRACE.store(true, std::sync::atomic::Ordering::SeqCst);
    // Round 43: same boundary for the startup-failure exit code
    // (see STARTUP_PHASE): a fatal bailing out before the mode
    // dispatch is a startup failure (rc 1), not a request fatal.
    STARTUP_PHASE.store(true, std::sync::atomic::Ordering::SeqCst);
    // Round 44: reset the execute-phase headers-sent flag (see
    // ROUTER_HEADERS_SENT) — the Execute arm sets it after the
    // primary dispatch; a request that never executes (lint,
    // strip, --ini) must not see a stale true from an earlier
    // request.
    ROUTER_HEADERS_SENT.store(false, std::sync::atomic::Ordering::SeqCst);
    // Round 506: same reset for SERVER_DISCARD_HEADERS (see its
    // definition) — set in the Execute arm when a router
    // declines to a static file, so the request tail's
    // sapi_send_headers discards instead of writing the router
    // header block ahead of the static dispatch.
    SERVER_DISCARD_HEADERS.store(false, std::sync::atomic::Ordering::SeqCst);
    // Round 49: same reset for STARTUP_OUTPUT_SENT (see the
    // X-Powered-By block) — a request with no POST overrun must
    // not inherit a stale true from an earlier request.
    STARTUP_OUTPUT_SENT.store(false, std::sync::atomic::Ordering::SeqCst);
    // Round 18: the fatal-error bailout. C's CLI wraps execute in
    // zend_first_try/zend_catch (sapi/cli/php.c do_cli); php_error_cb
    // longjmps there on fatal errors (see the cli_error_cb tail).
    // The harness never installed one, so fatals fell through and
    // execution continued (or the gh20906 destructor/ob recursion
    // ran until the 60s timeout). Install EG(bailout) over the whole
    // request (startup, compile, execute, tail); the catch branch
    // below runs the tail once (guarded by TAIL_ENTERED) and returns
    // the capture with EG(exit_status) (255, set before bailing).
    // The catch branch must explicitly drop(_mm): the MM MutexGuard
    // held across the request would otherwise leak and deadlock the
    // next request. No fatal can occur inside request_startup's
    // Once closures in practice (no user code runs there), so the
    // longjmp-out-of-Once hazard is accepted; see NOTES.md round 18.
    let mut __bailout: ea::sigjmp_buf = [ea::__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: ea::__sigset_t { __val: [0; 16] },
    }; 1];
    let __orig_bailout = (*ea::executor_globals.as_ptr()).bailout;
    (*ea::executor_globals.as_ptr()).bailout = &raw mut __bailout;
    TAIL_ENTERED.store(false, std::sync::atomic::Ordering::SeqCst);
    if __sigsetjmp(&raw mut __bailout as *mut ea::__jmp_buf_tag, 0) != 0 {
        // Bailed out from a fatal error.
        (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
        request_tail();
        drop(_mm);
        // Round 43: a bailout during the startup sequence is a
        // startup failure (see STARTUP_PHASE) — C exits 1, not
        // the request-fatal 255 in EG(exit_status).
        let rc = if STARTUP_PHASE.load(std::sync::atomic::Ordering::SeqCst) {
            1
        } else {
            (*ea::executor_globals.as_ptr()).exit_status
        };
        return (OUTPUT.lock().unwrap().clone(), rc);
    }
    activate_interned_strings();
    // Round 25: in cli_mode, enable live output BEFORE request_startup
    // so startup errors stream like the oracle CLI prints them. A
    // `-d auto_detect_line_endings=on` deprecation fires once, at
    // registration, and the oracle shows it before the script output.
    // Round 49: the capture is cleared inside request_startup, at
    // the per-request boundary (after INI registration, before
    // sapi_activate) — the deprecation is dropped from the capture
    // (it streamed already) while the post_max_size warning, fired
    // later in sapi_activate(), is kept. e2e tests (cli_mode=false)
    // keep capturing without streaming.
    // Round 50: the gate used to be cli_mode alone, but the -S
    // dispatch calls run_script_file, which hardcodes cli_mode=true
    // (the -S server runs the same execute path as -f), so every
    // served response body was duplicated to the server console —
    // the oracle's -S stdout carries only error displays. Gate on
    // !SERVER_MODE as well; startup warnings still reach the
    // console on both SAPIs through output_write's inactive branch
    // (OUTPUT_ACTIVE), not through streaming.
    if cli_mode
        && !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 552: FastCGI output goes to the client socket
        // (output_write's fcgi route), never streamed to the
        // server process's stdout.
        OUTPUT_STREAMING.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    request_startup();
    // Round 40: C's do_cli sets CG(skip_shebang) = 1 right after
    // php_request_startup (sapi/cli/php_cli.c:936), so CLI scripts
    // — and their includes, which compile through the same file
    // path — drop a leading `#!` line instead of echoing it as
    // inline HTML. The harness never set it, so both `-f` and
    // stdin scripts printed the shebang (probed). The `-S`
    // server never sets it (probed: served shebang files print
    // the `#!` line on both sides), so this is gated on CLI mode
    // and NOT server mode. Assigned per request, not just set:
    // lib tests share one process, and a server-mode request
    // must see it cleared again.
    (*c::compiler_globals.as_ptr()).skip_shebang = if CGI_MODE
        .load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 547: CGI gates the shebang skip on
        // cgi.check_shebang_line (cgi_main.c do_repeat).
        { crate::cgi::check_shebang_line() }
    } else {
        cli_mode && !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
    };
    // Round 19: live output for cli_mode (see output_write): the CLI
    // must stream like C's SAPI, or interactive children deadlock
    // waiting for output the child only emits at exit. Enabled
    // before request_startup since round 25 (above); the e2e tests
    // (cli_mode=false) keep capturing.
    // Round 17: thread the CLI argv into the request (sapi/cli/php.c
    // do_cli): SG(request_info).argc/argv = [php_self, args...] with
    // argv[0] the script path as given, and CLI_PHP_SELF.get() /
    // CLI_SCRIPT_FILENAME.get() for sapi_cli_register_variables. The
    // CStrings are leaked (per request, a few KB at most — the
    // harness already leaks per call elsewhere). Must be set before
    // php_hash_environment below, which registers $argv/$argc and
    // activates the auto-globals ($_SERVER comes from
    // register_server_variables).
    let script_path = argv.first().map(|s| s.as_str()).unwrap_or(filename);
    // Round 33: C's do_cli sets SG(request_info).argc/argv in pass
    // 2 — the immediate modes (-i/-m, php_cli.c:639) print before
    // pass 2 runs, so argc is 0 and argv NULL there (no $argv/$argc
    // anywhere: php_build_argv returns early on argc==0 and
    // php_auto_globals_create_server only copies argv/argc into
    // $_SERVER when argc!=0). The bin passes an empty argv for -i;
    // do NOT force a script_path entry here (the old code did,
    // giving -i $argv=["Standard input code"]).
    // Round 625: free the previous request's argv CStrings.
    free_tracked_cstrings(&ARGV_CSTRINGS);
    if let Some((ptr, len, cap)) = ARGV_VEC.lock().unwrap().take() {
        drop(Vec::from_raw_parts(ptr as *mut *mut c_char, len, cap));
    }
    let (argc, argv_ptr) = if argv.is_empty() {
        (0, std::ptr::null_mut())
    } else {
        let mut argv_ptrs: Vec<*mut c_char> = Vec::with_capacity(argv.len());
        for a in argv {
            argv_ptrs.push(tracked_cstring(
                &ARGV_CSTRINGS,
                CString::new(a.as_str()).unwrap(),
            ));
        }
        let argc = argv_ptrs.len() as ::core::ffi::c_int;
        let (ptr, len, cap) = (
            argv_ptrs.as_mut_ptr(),
            argv_ptrs.len(),
            argv_ptrs.capacity(),
        );
        std::mem::forget(argv_ptrs);
        *ARGV_VEC.lock().unwrap() = Some((ptr as usize, len, cap));
        (argc, ptr)
    };
    (*shim::sapi_globals.as_ptr()).request_info.argc = argc;
    (*shim::sapi_globals.as_ptr()).request_info.argv = argv_ptr;
    crate::zend_alloc_shim::CLI_PHP_SELF.set(tracked_cstring(
        &ARGV_CSTRINGS,
        CString::new(script_path).unwrap(),
    ));
    // Round 33: CLI_SCRIPT_FILENAME.get() is the script FILE (C's
    // script_filename, set only when a file was opened via
    // cli_seek_file_begin; "filenames are empty for stdin",
    // sapi_cli_register_variables) — NOT php_self. The harness
    // set both from script_path, so -r/stdin/-R/-i all showed
    // "Standard input code"/"Command line code" while the oracle
    // shows "". A real file path (or the lib-test "test.php"
    // stand-in, which the argv test expects verbatim) passes
    // through; the magic literals become "".
    // Round 77: when the compile filename is a magic literal but
    // argv[0] (php_self) is a real path, a file WAS opened for
    // this request — C's do_repeat opens script_file before the
    // mode switch even when the mode then evals -r code, so `-f
    // file.php -r '...'` shows SCRIPT_FILENAME=file.php while
    // __FILE__ stays "Command line code" (probed). Fall back to
    // script_path (argv[0]) then; the magic literals stay "".
    let script_filename = if matches!(
        filename,
        "Standard input code"
            | "Command line code"
            | "Command line begin code"
            | "Command line run code"
            | "Command line end code"
    ) {
        if matches!(
            script_path,
            "Standard input code"
                | "Command line code"
                | "Command line begin code"
                | "Command line run code"
                | "Command line end code"
                | ""
        ) {
            ""
        } else {
            script_path
        }
    } else {
        filename
    };
    crate::zend_alloc_shim::CLI_SCRIPT_FILENAME.set(tracked_cstring(
        &ARGV_CSTRINGS,
        CString::new(script_filename).unwrap(),
    ));
    // Round 505: C's do_cli sets SG(request_info).path_translated =
    // translated_path ? translated_path : php_self (php_cli.c:925),
    // where translated_path is VCWD_REALPATH(script_file) (:901-904).
    // The harness never set it, so sapi_get_stat() returned NULL and
    // getmyinode()/getlastmod() were always false in CLI
    // (sapi/cli/tests/bug61546.phpt; get_current_user too, via
    // php_statpage). Server mode sets its own translated path in
    // cli_server dispatch — do not overwrite it here.
    if !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 547: CGI sets path_translated itself
        // (init_request_info / the driver's -f/positional arm).
        let path_translated = if script_filename.is_empty() {
            script_path.to_string()
        } else {
            std::fs::canonicalize(script_filename)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|_| script_filename.to_string())
        };
        (*shim::sapi_globals.as_ptr()).request_info.path_translated = tracked_cstring(
            &ARGV_CSTRINGS,
            CString::new(path_translated).unwrap(),
        );
    }
    // CLI `-d` overrides (see `run_script_named`). Values pass
    // through normalize_ini_value_fallback first: the C CLI parses
    // -d pairs as ini syntax, so `error_reporting=E_ALL` arrives
    // as "30719", not "E_ALL".
    // Round 17: re-arm the module-startup flags around the loop (see
    // php_harness_module_startup_begin): C applies -d during module
    // startup, so ini errors raised here are attributed to "PHP
    // Startup", not "Unknown" (the assert.* deprecation origin).
    // Also via apply_ini_entry (ACTIVATE stage — see its note on the
    // persistent-string heap corruption at STARTUP stage).
    mm::php_harness_module_startup_begin();
    for (name, value) in ini {
        // Round 25: resolve the pair through the startup buffer when
        // it went through php_init_config (configuration_hash.get() holds
        // the parser-normalized value: "on" -> "1", E_ALL -> "30719");
        // fall back to the raw pair for the lib-test path, where the
        // startup buffer never saw it. C's CLI never re-applies -d
        // per request — the value is already the entry's global value
        // from registration, and the request-end deactivate restores
        // any runtime ini_set — so a pair that went through the
        // startup buffer is SKIPPED here, except the five
        // HARDCODED_INI names (request_startup re-applies those per
        // request, so a -d override of one must be re-applied after
        // it). Skipping matters beyond the re-fire: some on_modify
        // handlers NORMALIZE the value (date.timezone stores "UTC"
        // for an invalid value), so the entry never holds the raw
        // config value and an equality check alone cannot skip it —
        // re-applying fired the "Invalid date.timezone value"
        // warning a second time (4 date_default_timezone tests).
        let (value, in_config) = resolve_ini_value(name, value);
        if in_config
            && !matches!(
                *name,
                "html_errors"
                    | "implicit_flush"
                    | "output_buffering"
                    | "max_execution_time"
                    | "max_input_time"
            )
        {
            continue;
        }
        // Round 28: a pair NOT in configuration_hash.get() in the CLI /
        // server path ((*sapi_module.as_ptr()).ini_entries is set: set_ini_entries
        // ran) went through the startup buffer but the parse stored
        // nothing for it — either its own parse failed, or an earlier
        // pair's failure swallowed it (an unclosed quote eats the rest
        // of the buffer: `-d default_charset=~a"b -d
        // error_reporting=E_ALL` leaves error_reporting "" in the
        // oracle, while the loop used to apply the fallback "30719").
        // C's CLI never re-applies -d per request, so the entry keeps
        // its previous value: skip. Only the lib-test path
        // (ini_entries NULL — the startup buffer never saw the pair)
        // uses the fallback.
        if !in_config && crate::zend_type_core::ptr_is_present((*shim::sapi_module.as_ptr()).ini_entries.is_null()) {
            continue;
        }
        // Round 27: resolve_ini_value returns None when C's ini
        // parser stores nothing for the pair (a trailing binary
        // operator, an unclosed quote/paren — e.g. `E_ALL&`): the
        // entry keeps its previous value, so skip the pair.
        let Some(value) = value else { continue };
        let value = value.as_str();
        let n = CString::new(*name).unwrap();
        let cur = zi::zend_ini_string(n.as_ptr(), name.len(), 0);
        if crate::zend_type_core::ptr_is_present(cur.is_null()) {
            let cur_s = { php_zend_helpers::c_cstr_from_ptr(cur) };
            if cur_s.to_bytes() == value.as_bytes() {
                continue;
            }
        }
        // Round 17: a failed -d is SILENT in the C CLI — no
        // "cannot set ini" message. Unknown names are accepted into
        // configuration_hash.get(), and known names with invalid values
        // fail inside their own on_modify (which already warned, e.g.
        // the date.timezone "Invalid ... value" warning); the CLI
        // prints nothing extra for either. The harness used to
        // eprintln here, which broke the date.timezone and session
        // .phpt tests that pass -d values C rejects.
        let _rc = apply_ini_entry(name, value);
    }
    mm::php_harness_module_startup_done();
    // Round 39: PHP_CLI_PROCESS_TITLE is registered by the CLI SAPI
    // itself (sapi/cli/php_cli.c:939, per request, flags 0, value
    // `is_ps_title_available() == PS_TITLE_SUCCESS` — true on
    // Linux (prctl)) in do_cli AFTER php_request_startup(), so it
    // must be registered AFTER the -d loop above — the round-30
    // fallback (ini_constant_string) resolves module-0 constants,
    // and C's -d parsing runs before the constant exists, so the
    // oracle keeps it literal in -d values while the old
    // request_startup registration resolved it to "1" on the
    // lib-test path. It is also CLI-only: the -S server never
    // registers it (do_cli never runs there), so the oracle under
    // -S reports defined() = false — gate on !SERVER_MODE, like
    // the `dl` gating from round 36.
    if !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        zc::zend_register_bool_constant(
            b"PHP_CLI_PROCESS_TITLE\0".as_ptr() as *const c_char,
            21,
            true,
            0,
            CORE_MODULE_NUMBER,
        );
    }
    // Round 46: moved here from request_startup — C registers
    // the STDIN/STDOUT/STDERR constants in do_cli AFTER
    // php_request_startup (sapi/cli/php_cli.c:939), i.e. after
    // PHP_CLI_PROCESS_TITLE above, so Core ends ...PHP_BINARY,
    // PHP_CLI_PROCESS_TITLE, STDIN, STDOUT, STDERR in
    // getConstants. Same gating as before (CLI script arms
    // only: no -S server, no reflection mode).
    if !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !REFLECTION_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        cli_register_file_handles();
    }
    // Round 18: zend_disable_functions (main/main.c:2409,
    // php_module_startup) — deletes the disable_functions list
    // from CG(function_table). The harness never calls
    // php_module_startup, so -d disable_functions was silently
    // ignored (ArrayObject asort/ksort/... kept working, 6 tests,
    // plus ReflectionFunction_isDisabled_basic). Must run after
    // the -d loop (the value is only visible then) and per
    // request (the function table is rebuilt per request). The
    // translated fn is a no-op for a NULL/empty list.
    let df = zi::zend_ini_string(
        b"disable_functions\0".as_ptr() as *const c_char,
        17,
        0,
    );
    api::zend_disable_functions(df);
    // Round 68: the deprecated/removed-directive check used to live
    // here, after the -d loop. It now runs in request_startup's
    // module-startup region (check_deprecated_removed_directives),
    // mirroring C's php_module_startup tail — see there.
    // Round 18: zend_call_stack_init() (Zend/zend_call_stack.c,
    // called from zend_activate after the ini refresh) — computes
    // EG(stack_base)/EG(stack_limit) from the detected stack (or the
    // zend.max_allowed_stack_size / zend.reserved_stack_size ini
    // values, defaults 0/49152 from the Zend table). The module was
    // translated long ago and the VM loop already checks
    // zend_call_stack_overflowed(stack_limit) on every iteration,
    // but the harness never called the init, so stack_limit stayed
    // NULL and the check never fired: infinite recursion (gh20906's
    // __destruct/ob cycle, or plain `new A` in __destruct) ran until
    // the native Rust stack overflowed (SIGABRT) or the 60s .phpt
    // timeout. With the init wired, the VM throws "Maximum call
    // stack size of 8339456 bytes ... reached" exactly like C.
    // It MUST run after the -d loop above, not in request_startup:
    // C applies -d at module startup, before zend_activate computes
    // the limit; the harness applies -d after request_startup, and
    // the on_modify handlers only update the size numbers — a
    // `-d zend.max_allowed_stack_size=256K` test would otherwise
    // still run with the 8 MiB default limit. Round 620: the
    // /proc/self/maps scan inside is not cheap at -S request
    // rates (vfscanf/strtoull showed in the profile), and the
    // result only depends on the two ini values and the main
    // thread stack, so cache it per process keyed by the ini
    // pair; a changed value re-runs the init exactly as before.
    {
        // Keyed by thread too: the detected stack base/limit
        // are per-thread (lib tests run scripts on many
        // threads; applying the main thread's cached limit
        // there fatals compilation). Server workers are
        // forked processes on their main thread, so they hit.
        static CALL_STACK_CACHE: Mutex<
            Option<(std::thread::ThreadId, i64, u64, usize, usize)>,
        > = Mutex::new(None);
        let key = (
            std::thread::current().id(),
            (*ea::executor_globals.as_ptr()).max_allowed_stack_size,
            (*ea::executor_globals.as_ptr()).reserved_stack_size,
        );
        let mut cache = CALL_STACK_CACHE.lock().unwrap();
        match *cache {
            Some((tid, max_allowed, reserved, base, limit))
                if (tid, max_allowed, reserved) == key =>
            {
                (*ea::executor_globals.as_ptr()).stack_base =
                    base as *mut std::ffi::c_void;
                (*ea::executor_globals.as_ptr()).stack_limit =
                    limit as *mut std::ffi::c_void;
            }
            _ => {
                crate::zend_call_stack::zend_call_stack_init();
                *cache = Some((
                    key.0,
                    key.1,
                    key.2,
                    (*ea::executor_globals.as_ptr()).stack_base as usize,
                    (*ea::executor_globals.as_ptr()).stack_limit as usize,
                ));
            }
        }
    }
    // Round 506: re-apply the script memory limit in server
    // mode (the tail lifted it for the startup region — see
    // request_tail). After the -d loop so PG(memory_limit)
    // holds the -d value; forced, because real_size may
    // already exceed it from startup allocations and
    // zend_set_memory_limit would refuse.
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 552: same lift/re-apply cycle for the FastCGI
        // accept loop's requests.
        crate::zend_alloc::zend_mm_force_memory_limit(
            (*mm::core_globals.as_ptr()).memory_limit as usize,
        );
    }
    // Round 48: mirror php_request_startup's X-Powered-By
    // (main/main.c, translated in main_main.rs:6079): `if
    // (PG(expose_php) && !SG(headers_sent))
    // sapi_add_header_ex("X-Powered-By: PHP/" PHP_VERSION, ..., 1, 1)`
    // — i.e. sapi_header_op(SAPI_HEADER_REPLACE, ...). It lived in
    // request_startup since round 36, but that runs BEFORE the -d
    // loop above, so a `-d expose_php=0` was not yet applied and
    // the oracle (which parses -d in php_init_config, before
    // php_request_startup) sent no X-Powered-By under -S while
    // the harness still sent it (probed). Moved here, after the
    // -d loop — the same reason the round-37 output-handler
    // block sits here. On the plain CLI the CLI header
    // handler discards it (sapi_header_add_op frees instead of
    // storing), so headers_list() stays empty there, like C. The
    // version comes from mm::PHP_VERSION, not a literal.
    // Round 49: this block now sits BEFORE php_hash_environment
    // below, matching C's php_request_startup order (X-Powered-By
    // at main.c:1949, output handler at 1953, php_hash_environment
    // at 1966) — the harness had it after, which put the
    // multipart post_max_size warning (fired by
    // php_hash_environment's eager $_POST creation) before the
    // header. And the gate gains STARTUP_OUTPUT_SENT: C's check
    // is `!SG(headers_sent)`, and a urlencoded/chunked over-limit
    // POST warns in sapi_activate — before this block — through
    // the output layer with no buffer active yet, which sends the
    // headers. Round 52: cli_error_cb now routes the display
    // through php_output_write, so the warning marks headers_sent
    // for real and the `crate::zend_type_core::value_is_zero(headers_sent)` conjunct alone would
    // suppress the header; STARTUP_OUTPUT_SENT is kept as a
    // second, independent record of the same fact (see
    // request_startup). The multipart warning fires after this
    // block, so it never suppresses the header — the oracle sends
    // X-Powered-By for it, and now so does the harness (probed).
    if (*mm::core_globals.as_ptr()).expose_php
        && (*shim::sapi_globals.as_ptr()).headers_sent == 0
        && !STARTUP_OUTPUT_SENT.load(std::sync::atomic::Ordering::SeqCst)
    {
        let version =
            { php_zend_helpers::c_cstr_from_ptr(mm::PHP_VERSION.as_ptr()) }
                .to_str()
                .unwrap_or("8.5.14-dev");
        let line = format!("X-Powered-By: PHP/{version}");
        let mut ctr = crate::ext_standard_head::sapi_header_line {
            line: line.as_ptr() as *const c_char,
            line_len: line.len(),
            c2rust_unnamed: crate::ext_standard_head::C2RustUnnamed_16 {
                response_code: 0,
            },
        };
        crate::zend_alloc_shim::sapi_header_op(
            crate::ext_standard_head::SAPI_HEADER_REPLACE,
            &raw mut ctr as *mut ::core::ffi::c_void,
        );
    }
    // Round 547: CGI no-headers (-q / -f / -l / -i / -v / -m):
    // cgi_main.c sets SG(headers_sent)=1 + request_info.no_headers
    // after php_request_startup (sapi_activate resets both), i.e.
    // after the X-Powered-By header above was stored — so
    // headers_list() still shows it under -q (probed), but
    // sapi_send_headers sends nothing.
    if CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && CGI_NO_HEADERS.load(std::sync::atomic::Ordering::SeqCst)
    {
        (*shim::sapi_globals.as_ptr()).headers_sent = 1;
        (*shim::sapi_globals.as_ptr()).request_info.no_headers = true;
    }
    // Round 37: mirror php_request_startup's output-handler startup
    // (main/main.c:1953-1963, translated in main_main.rs:6086): if the
    // `output_handler` ini is set, start it as the request's first
    // output handler; else if `output_buffering` is set, start a
    // default buffer; else if `implicit_flush`, enable it. C does this
    // inside php_request_startup, but the harness applies `-d` AFTER
    // request_startup, so the block must run after the -d loop above
    // (PG(output_handler) is only set then). Without it the ini
    // handler never started: mb_output_handler_pass's first
    // ob_end_flush() found no buffer, and htmlent's output was never
    // converted to HTML-ENTITIES (both set
    // output_handler=mb_output_handler in --INI--). The return value
    // is ignored, like C (a bad handler name just leaves no buffer).
    // The oh zval is released after the call, like C's zval_ptr_dtor:
    // the handler holds its own copy of the name (fcall_info_init).
    if crate::zend_type_core::ptr_is_present((*mm::core_globals.as_ptr()).output_handler.is_null())
        && { *(*mm::core_globals.as_ptr()).output_handler } != 0
    {
        let handler =
            { php_zend_helpers::c_cstr_from_ptr((*mm::core_globals.as_ptr()).output_handler) };
        let mut oh = h::_zval_struct {
            value: h::_zend_value { lval: 0 },
            u1: h::C2RustUnnamed_0 { type_info: 0 },
            u2: h::C2RustUnnamed { next: 0 },
        };
        let zstr = zend_string_init(
            handler.as_ptr(),
            handler.to_bytes().len(),
            false,
        );
        oh.value.str_0 = std::mem::transmute(zstr);
        oh.u1.type_info = z::IS_STRING_EX as u32;
        mo::php_output_start_user(
            std::mem::transmute(&mut oh),
            0,
            mo::PHP_OUTPUT_HANDLER_STDFLAGS,
        );
        zend_string_release(zstr);
    } else if (*mm::core_globals.as_ptr()).output_buffering != 0 {
        mo::php_output_start_user(
            std::ptr::null_mut(),
            if (*mm::core_globals.as_ptr()).output_buffering > 1 {
                (*mm::core_globals.as_ptr()).output_buffering as usize
            } else {
                0
            },
            mo::PHP_OUTPUT_HANDLER_STDFLAGS,
        );
    } else if (*mm::core_globals.as_ptr()).implicit_flush {
        mo::php_output_set_implicit_flush(1);
    }

    // Round 17: php_hash_environment (main/php_variables.c, called
    // from php_request_startup): registers $argv/$argc into
    // EG(symbol_table) from SG(request_info).argc/argv and activates
    // the auto-globals (php_auto_globals_create_server copies
    // $argc/$argv into $_SERVER['argc'/'argv'], and
    // sapi_cli_register_variables fills the rest of $_SERVER).
    // Round 49: runs after the output-handler block now, like C
    // (X-Powered-By at main.c:1949, output handler at 1953,
    // php_hash_environment at 1966) — its eager $_POST creation
    // fires the multipart post_max_size warning here, with
    // during_request_startup still set (cleared only when
    // execution starts, in eval_code_unit_full), so the warning
    // attributes to "PHP Request Startup" like the oracle.
    // It also sits after the X-Powered-By block (see above), so
    // that warning never suppresses the header — the oracle sends
    // X-Powered-By for it, and now so does the harness (probed).
    let _ = mv::php_hash_environment();
    // Round 488: zlib RINIT. C runs module RINITs in
    // zend_activate_modules, right AFTER php_hash_environment
    // (main.c:1968-1969); the other harness RINITs run earlier in
    // request_startup, but zlib's must run here: with
    // zlib.output_compression=1, php_zlib_output_encoding looks up
    // HTTP_ACCEPT_ENCODING in PG(http_globals)[TRACK_VARS_SERVER],
    // which is only a real array after php_hash_environment /
    // auto-global creation (running it in request_startup
    // segfaulted in zend_hash_str_find on a NULL table).
    let result = zb::zm_activate_zlib(0, ZLIB_MODULE_NUMBER);
    assert_eq!(result, zb::SUCCESS);
    // Round 489: session RINIT, same zend_activate_modules site
    // (auto_start reads cookies from PG(http_globals), populated
    // by php_hash_environment above).
    let result = sess::zm_activate_session(0, SESSION_MODULE_NUMBER);
    assert_eq!(result, sess::SUCCESS);
    // Round 610: xdebug RINIT, same zend_activate_modules
    // site (env config, library/base rinit, EXTENDED_STMT).
    let result = xdebug::zm_activate_xdebug(0, xdebug_module_number());
    assert_eq!(result, xdebug::SUCCESS);
    XDEBUG_RINIT_DONE.store(true, std::sync::atomic::Ordering::SeqCst);
    // Round 491: libxml RINIT, same zend_activate_modules site
    // (installs the generic error handler + filename IO defaults).
    let result = lx::zm_activate_libxml(0, LIBXML_MODULE_NUMBER);
    assert_eq!(result, lx::SUCCESS);
    // Round 528: ldap RINIT (tls_newctx = true, needed before
    // first connect and after TLS option changes) + pgsql RINIT
    // (default_link = NULL, num_links = num_persistent, field/
    // table oid hashes init), same zend_activate_modules site.
    let result = ldap::zm_activate_ldap(0, LDAP_MODULE_NUMBER);
    assert_eq!(result, ldap::SUCCESS);
    let result = pgsql::zm_activate_pgsql(0, PGSQL_MODULE_NUMBER);
    assert_eq!(result, pgsql::SUCCESS);
    // Round 531: soap RINIT (typemap/use_soap_error_handler/
    // error_code/error_object/sdl/soap_version/encoding/
    // class_map/features/ref_map reset; mem_cache and
    // decode_depth persist), same zend_activate_modules site.
    let result = soap::zm_activate_soap(0, SOAP_MODULE_NUMBER);
    assert_eq!(result, soap::SUCCESS);
    // Round 501: uri RINIT, same zend_activate_modules site. It
    // initialises the lexbor whatwg parser/idna/mraw statics
    // (zm_activate_uri_parser_whatwg); the harness never ran it
    // while those were abort stubs, so the first WhatWg\Url parse
    // dereferenced a NULL mraw once the real lexbor url/unicode
    // landed. The matching post-deactivate runs in request_tail
    // after the resource destroy, like C's
    // zend_post_deactivate_modules.
    let result = uri::zm_activate_uri(0, URI_MODULE_NUMBER);
    assert_eq!(result, uri::SUCCESS);
    // Round 537: tidy RINIT (starts the ob_tidyhandler output
    // handler when tidy.clean_output is on), same
    // zend_activate_modules site.
    let result = tidy::zm_activate_tidy(0, TIDY_MODULE_NUMBER);
    assert_eq!(result, tidy::SUCCESS);
    // Round 547: PG(modules_activated)=1 + SG(sapi_started)=1
    // at the end of php_request_startup (main/main.c:1970,1976),
    // after php_hash_environment and zend_activate_modules
    // (the RINIT block above).
    (*mm::core_globals.as_ptr()).modules_activated = true;
    (*shim::sapi_globals.as_ptr()).sapi_started = true;
    // Round 74: mirror do_cli's zend_is_auto_global($_SERVER)
    // (sapi/cli/php_cli.c:952) — C materializes $_SERVER in the
    // symbol table right after request startup, before dispatching
    // to any mode, so get_defined_vars() lists it in every CLI mode
    // (-r/-f/-B/-R/-E, stdin, -l...). The harness never did: with
    // auto_globals_jit=1 and register_argc_argv=0 (C's default,
    // main/main.c:842), $_SERVER registers JIT and is created only
    // on first access, so get_defined_vars() missed it (probed:
    // oracle -r/-f list _SERVER, Rust lists 6/8 vars without it).
    // The call goes after php_hash_environment above: the auto-globals
    // are activated there, and argc/argv are already set (run_script_inner
    // sets them before the -d loop), so php_auto_globals_create_server
    // copies $argv/$argc into $_SERVER, like C — do_cli sets argc/argv
    // before php_request_startup. The _str form is the same hash
    // lookup as the known-string call C makes. Gated on CLI mode and
    // NOT server mode: do_cli_server never calls it (probed: a served
    // get_defined_vars() lists no $_SERVER on either side).
    if cli_mode
        && !SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        && !CGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 547: cgi main never materializes $_SERVER
        // (php_hash_environment's auto-global activation is what
        // puts it in get_defined_vars there, like C).
        let _ = {
            c::zend_is_auto_global_str(
                b"_SERVER\0" as *const u8 as *const c_char,
                7,
            )
        };
    }
    // Round 42: the startup sequence is done — clear the fatal
    // backtrace suppression (see SUPPRESS_FATAL_BACKTRACE) so the
    // script phase below (compile + run, all modes) shows the
    // trace C shows for its fatals.
    SUPPRESS_FATAL_BACKTRACE.store(false, std::sync::atomic::Ordering::SeqCst);
    // Round 43: same boundary for STARTUP_PHASE — from here on a
    // fatal is a request fatal (rc 255), not a startup failure.
    STARTUP_PHASE.store(false, std::sync::atomic::Ordering::SeqCst);
    // Round 31: non-execute CLI modes (-l lint, --ini=diff,
    // --ri main) branch here, after the shared request setup
    // above (bailout, request_startup, -d loop, directive checks,
    // $argv) and before the compile — they never execute user
    // code. The tail + bailout restore mirror the Execute path's
    // returns below.
    match cli_run_mode {
        CliRunMode::Lint { sources } => {
            // C's php_lint_script (main/main.c:2818): compile via
            // zend_compile_file.get() inside zend_try; on an exception,
            // zend_exception_error prints it and the caller prints
            // "Errors parsing %s". The harness used to compile each
            // source via the same zend_compile_string.get() pointer as
            // the Execute path — wrong in the same two ways as the
            // stdin execute path (round 40): compile_string returns
            // NULL for an empty source, so `php -l` on an empty
            // file (or empty stdin) reported "Errors parsing" with
            // rc 255, and it forces the internal encoding, so a
            // multibyte file under a CP932 internal encoding
            // failed to parse at all. Each source now compiles
            // through zend_compile_file.get() on its raw bytes (see
            // compile_bytes_via_file), exactly like C. The
            // op_array is destroyed in C; the harness leaks it per
            // source like the Execute path leaks its op_array
            // (process-lifetime, the bin is short-lived).
            // zend_exception_error clears EG(exception) itself
            // (zend_exceptions.rs), so a later source compiles
            // cleanly after an earlier failure. The compile
            // filename is the path AS GIVEN (probed round 31:
            // oracle `-l bad.php` names "bad.php" — the lint path
            // does NOT resolve via expand_filepath; only the
            // execute path does); the display name is php_self
            // (as given, or "Standard input code").
            let mut lint_rc: i32 = 0;
            for item in sources {
                match item {
                    LintSource::OpenFailed { display } => {
                        eprintln!("Could not open input file: {display}");
                        lint_rc = 1;
                    }
                    LintSource::Source { code, compile_filename, display } => {
                        // Round 40: compile the raw bytes through
                        // zend_compile_file.get() (see above) — no
                        // zend_string is built at all, so a file
                        // with an embedded NUL byte still lints
                        // (the round-38 fix for the old
                        // CString::new().unwrap() panic is
                        // subsumed: the buffer is length-delimited
                        // through the file path too).
                        let op_array =
                            compile_bytes_via_file(code, compile_filename);
                        if crate::zend_type_core::ptr_is_absent(op_array.is_null()) {
                            if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
                                let ex_obj = (*ea::executor_globals.as_ptr()).exception;
                                ex::zend_exception_error(std::mem::transmute(ex_obj), z::E_PARSE);
                            }
                            output_write(format!("Errors parsing {display}\n").as_bytes());
                            lint_rc = 255;
                        } else {
                            output_write(
                                format!("No syntax errors detected in {display}\n").as_bytes(),
                            );
                        }
                    }
                }
            }
            request_tail();
            (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
            return (OUTPUT.lock().unwrap().clone(), lint_rc);
        }
        CliRunMode::IniDiff => {
            print_ini_diff_inner();
            request_tail();
            (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
            return (OUTPUT.lock().unwrap().clone(), 0);
        }
        CliRunMode::DisplayIniMain => {
            ini::display_ini_entries(std::ptr::null_mut());
            request_tail();
            (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
            return (OUTPUT.lock().unwrap().clone(), 0);
        }
        CliRunMode::ProcessStdin { begin, run, file, end } => {
            // Round 32: C's do_cli PROCESS_STDIN case
            // (php_cli.c:997-1052). Begin code once, then per stdin
            // line set $argn/$argi and eval the run code (or execute
            // the -F file per line), then end code once. The loop
            // runs while EG(exit_status)==SUCCESS: exit()/die() in
            // any unit stops the loop but -E still runs (probed:
            // exit(3) in -R, exit(5) in -B); a printed fatal
            // (uncaught exception / parse error) sets
            // EG(exit_status)=255 the same way (probed: the line
            // after a throw never runs). A true fatal (E_ERROR
            // longjmp) bypasses this arm via the sigsetjmp catch
            // above, like C's do_cli try — -E is skipped then too.
            // Stdin is read with read_until(b'\n') + manual
            // \n/\r stripping (C's php_stream_gets + the strip
            // loop at php_cli.c:1012-1014 strips ALL trailing
            // \n/\r; Rust's lines() would strip only one \r\n).
            // The -F file is executed via eval_code_unit with its
            // path as the filename (C re-opens + re-compiles it per
            // line via cli_seek_file_begin + php_execute_script;
            // the contents are read once by the bin, which already
            // verified the file opens).
            if let Some(b) = &begin {
                if let Some(forced) =
                    eval_code_unit(b, "Command line begin code", true, false, None, true)
                {
                    (*ea::executor_globals.as_ptr()).exit_status = forced;
                }
            }
            if (*ea::executor_globals.as_ptr()).exit_status == 0 {
                use std::io::BufRead;
                let stdin = std::io::stdin();
                let mut lines = stdin.lock();
                let mut index: i64 = 0;
                let mut buf: Vec<u8> = Vec::new();
                loop {
                    if (*ea::executor_globals.as_ptr()).exit_status != 0 {
                        break;
                    }
                    buf.clear();
                    // Round 505: read the line through the STDIN
                    // php_stream itself (C: php_stream_gets(
                    // s_in_process, NULL, 0), php_cli.c:1011), not
                    // std::io — the stream buffer is shared with
                    // the script's fread(STDIN, ...) (010.phpt).
                    // std::io remains the fallback when no CLI
                    // handles were registered (lib-test path).
                    if crate::zend_type_core::ptr_is_present((*S_IN_PROCESS.as_ptr()).is_null()) {
                        let mut line_len: usize = 0;
                        let line = ms::_php_stream_get_line(
                            S_IN_PROCESS.get(),
                            std::ptr::null_mut(),
                            0,
                            &raw mut line_len,
                        );
                        if crate::zend_type_core::ptr_is_absent(line.is_null()) {
                            break;
                        }
                        buf.extend_from_slice(php_zend_helpers::c_slice(
                            line as *const u8,
                            line_len,
                        ));
                        crate::zend_alloc::_efree(line as *mut ::core::ffi::c_void);
                    } else {
                        match lines.read_until(b'\n', &mut buf) {
                            Ok(0) => break,
                            Ok(_) => {}
                            Err(_) => break,
                        }
                    }
                    while matches!(buf.last(), Some(b'\n') | Some(b'\r')) {
                        buf.pop();
                    }
                    index += 1;
                    set_argn_argi(&buf, index);
                    if let Some(r) = &run {
                        if let Some(forced) =
                            eval_code_unit(r, "Command line run code", true, false, None, true)
                        {
                            (*ea::executor_globals.as_ptr()).exit_status = forced;
                        }
                    } else if let Some((path, contents)) = &file {
                        // Round 33: the -F file is a real file C
                        // re-opens per line — resolve its path.
                        // Round 42: C executes it per line via
                        // cli_seek_file_begin + php_execute_script
                        // (php_cli.c:1030-1035), so the
                        // auto_prepend/auto_append files run per
                        // line too (probed: PREPEND/MAIN/APPEND x2
                        // for two lines). $argn/$argi are set
                        // before the chain (set_argn_argi above),
                        // so the prepend sees them (probed:
                        // PRE-ARGN="hello"). -B/-R/-E are
                        // zend_eval_string and get none of this.
                        register_primary_included_file(path);
                        if let Some(forced) = execute_with_auto_files(
                            || {
                                eval_code_unit_full(contents, path, true, true, None, None, false)
                            },
                            true,
                        )
                        .0
                        {
                            (*ea::executor_globals.as_ptr()).exit_status = forced;
                        }
                    }
                }
            }
            if let Some(e) = &end {
                if let Some(forced) = eval_code_unit(e, "Command line end code", true, false, None, true) {
                    (*ea::executor_globals.as_ptr()).exit_status = forced;
                }
            }
            request_tail();
            (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
            return (OUTPUT.lock().unwrap().clone(), (*ea::executor_globals.as_ptr()).exit_status);
        }
        CliRunMode::Interactive => {
            // C prints the banner in do_cli after the param check
            // and module startup, before php_request_startup
            // (php_cli.c:874-877); the harness startup warnings
            // have already streamed by here, so the order matches
            // (probed: startup warning, then banner, then prompt).
            print!("Interactive shell\n\n");
            use std::io::Write;
            let _ = std::io::stdout().flush();
            let rc = match (*CLI_SHELL_CALLBACKS.as_ptr()).cli_shell_run {
                Some(run) => run(),
                // Unreachable: readline's MINIT installs it every
                // request; the bin only selects this mode with -a.
                None => 1,
            };
            request_tail();
            (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
            return (OUTPUT.lock().unwrap().clone(), rc);
        }
        CliRunMode::Execute => {}
    }

    // Round 32: the compile + optimize + execute unit lives in
    // eval_code_unit now (shared with the PROCESS_STDIN loop, which
    // evals one unit per line). A printed fatal comes back as
    // Some(255) and forces the exit code; anything else reads
    // EG(exit_status) AFTER the tail (round 18: the tail may set it
    // to 255 for a swallowed shutdown exception, bug77751).
    // Round 42: C's php_execute_script_ex (main/main.c) wraps file
    // and stdin scripts with the auto_prepend/auto_append files;
    // -r and lib-test eval paths (zend_eval_string) get none of
    // it — gate on the same two flags that select the
    // zend_compile_file.get() path (resolve_filename / stdin_bytes).
    // The -S server dispatches through run_script_file too
    // (resolve_filename=true), so served scripts get the chain
    // as well (probed: PREPEND/SERVED/APPEND).
    // Round 43: router dispatch (see `decline`) — the primary
    // here is the router script; if it declines, the served
    // script runs in this SAME request (C's dispatch_router
    // decline → dispatch_script, one request: the router's
    // variables leak into the served script, probed — the
    // R42 prepend/append and chdir behavior applies per
    // dispatch, so the prepend runs twice and the served script
    // chdirs to its own directory). The router also sets
    // CG(skip_shebang)=1 for the rest of the request
    // (php_cli_server.c:2298, never restored), so a declined
    // router's served script drops its shebang too.
    let is_router = decline.is_some();
    if is_router {
        (*c::compiler_globals.as_ptr()).skip_shebang = true;
    }
    let (forced, declined) = if resolve_filename || stdin_bytes.is_some() {
        execute_file_script(
            code,
            filename,
            cli_mode,
            resolve_filename,
            stdin_bytes,
            via_filename,
            chdir_to_script,
            compile_after_open_tag,
        )
    } else {
        (
            eval_code_unit(code, filename, cli_mode, resolve_filename, stdin_bytes, compile_after_open_tag),
            false,
        )
    };
    ROUTER_DECLINED.store(is_router && declined, std::sync::atomic::Ordering::SeqCst);
    // Round 506: C's decline-to-static path swaps send_headers
    // to sapi_cli_server_discard_headers for php_request_shutdown
    // (php_cli_server.c:2358-2370), so router headers not yet
    // sent during execution are discarded, never written ahead
    // of the static dispatch. Mirror with the flag the
    // cli-server send_headers checks (see SERVER_DISCARD_HEADERS).
    if declined && matches!(decline, Some(DeclineTarget::Static)) {
        SERVER_DISCARD_HEADERS.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    // Round 44: sample SG(headers_sent) at the end of the
    // execute phase (see ROUTER_HEADERS_SENT) — before
    // request_tail() below flushes any ob_start() buffers, whose
    // flush would set it too late (C discards the headers in
    // that case). The sample covers the whole router chain
    // (prepend + router + append): any of them writing through
    // the SAPI — echo, a warning, flush() — sends the headers.
    ROUTER_HEADERS_SENT.store(
        (*shim::sapi_globals.as_ptr()).headers_sent != 0,
        std::sync::atomic::Ordering::SeqCst,
    );
    let forced = if declined {
        match decline {
            Some(DeclineTarget::Script(code2, filename2)) => {
                let (forced2, _) =
                    execute_file_script(code2, filename2, cli_mode, true, None, None, true, false);
                forced2.or(forced)
            }
            _ => forced,
        }
    } else {
        forced
    };
    // Round 606 (H11): a printed fatal's 255 goes through
    // EG(exit_status) BEFORE the tail, exactly like C's
    // php_error_cb (main/main.c:1539) — do_cli returns
    // EG(exit_status) after php_request_shutdown, so a shutdown
    // function calling exit(2) overwrites the fatal's 255
    // (oracle-measured for OOM, uncaught Error and uncaught
    // Exception; PHPUnit's premature-end handler relies on it).
    // The old code kept 255 in `forced` and let it override
    // whatever the tail set, so the process exited 255 where
    // the oracle exits 2.
    if let Some(forced) = forced {
        (*ea::executor_globals.as_ptr()).exit_status = forced;
    }
    request_tail();
    // Round 18: restore EG(bailout) (stack slot, see above).
    (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
    let rc = (*ea::executor_globals.as_ptr()).exit_status;
    (OUTPUT.lock().unwrap().clone(), rc)
    }
}

/// The end-of-request tail (mirrors RSHUTDOWN pieces): flush output
/// buffers, run the pcre RSHUTDOWN, clear the tick-function list.
fn request_tail() {
    unsafe {
    // Round 55: C's cli-server dispatch suppresses the default
    // Content-Type for a 304 response (php_cli_server.c:2351-2353:
    // after dispatch_script, `if (SG(sapi_headers).
    // http_response_code == 304) SG(sapi_headers).
    // send_default_content_type = 0`) — but only for the
    // shutdown send: headers already sent during execution keep
    // the default (probed: echo + 304, flush() + 304, and
    // ob_end_flush() + 304 all keep "Content-type: text/html;
    // charset=UTF-8", while 304 with no output and 304 under
    // ob_start() without a flush omit it). This tail is the
    // shutdown send's choke point — the output flush below
    // (php_output_end_all) is what would add the default via
    // sapi_send_headers — so clear the flag here, before the
    // shutdown functions run (in C they run inside
    // php_request_shutdown, after the dispatch's check, so a
    // shutdown function that echoes also goes through the
    // post-check send and skips the default). Gated on
    // SERVER_MODE: C's CLI has no such check, and the flag is
    // only read by sapi_send_headers.
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst) {
        let sg = shim::sapi_globals.as_ptr();
        if (*sg).sapi_headers.http_response_code == 304 {
            (*sg).sapi_headers.send_default_content_type = 0;
        }
    }
    // Round 18: at most once per request (see TAIL_ENTERED) — the
    // fatal-error catch calls the tail again after a bailout, and a
    // second run would re-invoke user ob callbacks / re-deactivate.
    if TAIL_ENTERED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    // Round 489: php_request_shutdown sets EG(flags) |=
    // EG_FLAGS_IN_SHUTDOWN at entry (main/main.c); error origin
    // then reads "PHP Request Shutdown" instead of "Unknown"
    // (ext/session's RSHUTDOWN flush warnings exposed it).
    (*ea::executor_globals.as_ptr()).flags |= mm::EG_FLAGS_IN_SHUTDOWN as u8;
    // Round 506: php_request_shutdown resets EG(delayed_oom).state
    // to NONE at entry (main/main.c:1992) and again at the end
    // (main.c:2087, after shutdown_memory_manager). The harness
    // never reset it, so an OOM queued by a shutdown function
    // leaked into the next request in the same process (the -S
    // server: the next request's first zend_call_function saw
    // ZEND_HAS_OOM and unwound — oom_shutdown_function_next_request).
    (*ea::executor_globals.as_ptr()).delayed_oom.state = ea::ZEND_OOM_STATE_NONE;
    // Round 18: putenv_ht RSHUTDOWN (ext/standard/
    // basic_functions.c, PHP_RSHUTDOWN_FUNCTION(basic):
    // zend_hash_destroy(&BG(putenv_ht))) — the pair of the RINIT
    // init in request_startup. The destructors restore each var's
    // previous value, so a test's putenv() does not leak into the
    // next test in the same process.
    zend_hash_destroy(&raw mut (*bf::basic_globals.as_ptr()).putenv_ht);
    // Round 18: php_request_shutdown steps 1-2 (main/main.c:2006,
    // 2014) — call user shutdown functions, then __destruct().
    // The harness never ran either: register_shutdown_function
    // callbacks never fired and __destruct never ran at request
    // end (bug71891, bug79710). Both are translated and pub
    // (basic_functions.rs, zend.rs). They run before the output
    // flush below, like C (destructors may echo). Each installs
    // its own bailout; a fatal inside one lands in
    // run_script_inner's catch, which re-calls this tail — the
    // TAIL_ENTERED guard above makes that a no-op.
    // Round 549: php_request_shutdown step 0 (main/main.c:2002) —
    // fire observer end handlers still open after a bailout
    // (fatal/exit inside observed frames), before shutdown
    // functions. The harness tail never called it, so
    // ext/zend_test's observer_error_* end tags were missing
    // after fatals. EG(current_execute_data) is nulled first,
    // like C (it points into the bailed-out stack).
    if ob::zend_observer_fcall_op_array_extension.get() != -1 {
        (*ea::executor_globals.as_ptr()).current_execute_data = std::ptr::null_mut();
        ob::zend_observer_fcall_end_all();
    }
    bf::php_call_shutdown_functions();
    // Round 18: a shutdown function that throws (php_request_shutdown
    // step 1, main/main.c:2006) is NOT wrapped in a zend_try in C, so
    // the exception propagates and the CLI reports it as an uncaught
    // fatal with exit 255 (b77751d: the oracle prints it). Report it
    // here and clear it — otherwise a later throw during the
    // destructors/flush would print it again via
    // zend_throw_exception_internal's already-pending branch. An
    // unwind-exit (exit()/die() inside a shutdown function) is not
    // printed: it only carries the exit code, which is already in
    // EG(exit_status).
    if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
        let ex_obj = (*ea::executor_globals.as_ptr()).exception;
        if !ex::zend_is_unwind_exit(std::mem::transmute(ex_obj)) {
            ex::zend_exception_error(std::mem::transmute(ex_obj), z::E_ERROR);
            (*ea::executor_globals.as_ptr()).exit_status = 255;
        }
        (*ea::executor_globals.as_ptr()).exception = std::ptr::null_mut();
    }
    z::zend_call_destructors();
    // Round 17: zend_ini_deactivate (Zend/zend_ini.c, called from
    // zend_deactivate at request end) — restores every ini entry
    // modified during the request to its pre-request value, calling
    // each entry's on_modify with the orig value (so EG(error_reporting)
    // is restored by OnUpdateErrorReporting, assert.active by
    // OnUpdateActiveBool, ...). Without it a runtime error_reporting()
    // or assert_options() call leaked into the next request in the
    // shared test process (the d_startup_origin failure: the
    // assert_options test's error_reporting(E_ALL & ~E_DEPRECATED)
    // masked E_DEPRECATED for every later test). The restore does
    // NOT re-fire the assert deprecation: php_must_emit_ini_deprecation
    // is false at DEACTIVATE stage. -d values applied at ACTIVATE
    // stage are restored too, and re-applied by the next
    // request_startup / -d loop. The five HARDCODED_INI base values
    // (round 41) are never modified, so deactivate leaves them
    // alone and the next request_startup leaves them in place.
    // Round 50: C restores ini entries at php_request_shutdown
    // step 9 (main/main.c:2055, inside zend_deactivate) — AFTER the
    // output flush (step 3, php_output_end_all) and output
    // deactivation (step 6). An on_modify that warns while
    // restoring (e.g. auto_detect_line_endings back to "1" after a
    // runtime ini_set('1')) therefore goes through
    // php_output_direct.get() (real stdout), never into the response:
    // the oracle's served ade.php response is just the runtime
    // deprecation + "X", while the harness used to append the
    // restore deprecation to the response body. The harness runs
    // the restore here, before the flush, so flip OUTPUT_ACTIVE
    // off around it: its errors bypass the capture (and reach
    // stdout directly — the CLI prints them, like the oracle,
    // and the -S server console shows them, like the oracle's
    // line-buffered stdout) and the flag is restored before the
    // flush, whose ob callbacks still write into the capture.
    // Round 9: end output buffering for this request (mirrors
    // RSHUTDOWN's php_output_end_all, main/main.c:2018): flush any
    // buffers the script left open, so the next test starts at ob
    // level 0. (Not php_output_deactivate: it calls
    // php_output_header(), and php_header is still a gen-shim abort
    // stub — headers_sent is 1 here, but deactivate also frees the
    // handler stack, which php_output_activate rebuilds per request
    // anyway.)
    mo::php_output_end_all();
    // Round 488: zend_ini_deactivate runs here, AFTER the output
    // flush, like C (main.c step 9, after step 3 php_output_end_all).
    // It used to run before the flush (round 17, with the
    // OUTPUT_ACTIVE flip from round 50 keeping restore warnings out
    // of the capture); ext/zlib exposed why that is wrong: restoring
    // zlib.output_compression before the final flush flips
    // ZLIBG(output_compression) back to its pre-request value, so a
    // runtime ini_set(...,1) handler saw 0 at FINAL and passed the
    // output through uncompressed (ob_003), and ini_set(...,0) saw
    // the restored 1 and compressed anyway (ob_002). The flip stays
    // so restore warnings still bypass the capture.
    // Round 489: session RSHUTDOWN runs before the ini restore,
    // like C (zend_deactivate_modules inside zend_deactivate,
    // before zend_ini_deactivate): restoring session.* ini while
    // a session is still active warns "Session ini settings
    // cannot be changed when a session is active" at Unknown.
    // Round 548: temporary modules loaded with dl() this
    // request (EG(full_tables_cleanup) set by dl()) run their
    // RSHUTDOWN first, like C's reverse-registry
    // zend_deactivate_modules (they are the registry tail);
    // ext/dl_test's frameless CGI test dl()s in each of two
    // -T requests and the second used to fail "already
    // loaded" because neither this nor the post-deactivate
    // tail cleanup below ever ran.
    if (*ea::executor_globals.as_ptr()).full_tables_cleanup {
        api::zend_deactivate_temporary_modules();
    }
    sess::zm_deactivate_session(0, 0);
    // Round 516: SPL RSHUTDOWN (destroys the autoload-function
    // hash + extensions string) with the other deactivates,
    // before the ini restore like C's zend_deactivate_modules.
    // The harness never ran it, so registered autoloaders
    // leaked into the next request of a long-lived -S server
    // and eventually segfaulted it (see zm_activate_spl in
    // request_startup).
    spl::zm_deactivate_spl(0, 0);
    // Round 490: sockets RSHUTDOWN (frees strerror_buf, resets
    // last_error) with the other deactivates.
    sock::zm_deactivate_sockets(0, 0);
    // Round 491: libxml RSHUTDOWN + post-deactivate (dtors the
    // entity-loader callback, clears error list/buffer, unsets
    // the generic/structured error handlers).
    lx::zm_deactivate_libxml(0, 0);
    // Round 504: gd RSHUTDOWN (gdFontCacheShutdown, freetype
    // cache) with the other deactivates.
    gd::zm_deactivate_gd(0, 0);
    // Round 513: gmp RSHUTDOWN (clears the rand state if
    // gmp_random_* initialized it) with the other deactivates.
    gmp::zm_deactivate_gmp(0, 0);
    // Round 554: imagick RSHUTDOWN (zm_deactivate_imagick:
    // progress-callback cleanup) with the other deactivates,
    // before the ini restore like C's zend_deactivate_modules.
    imagick::zm_deactivate_imagick(0, imagick_module_number());
    // Round 610: xdebug RSHUTDOWN + post-deactivate
    // (develop/gcstats rshutdown stubs, base rshutdown,
    // submodule post-deactivate stubs, base/library
    // post-deactivate), before the ini restore like C's
    // zend_deactivate_modules + post-zend-deactivate.
    // Guarded: a startup fatal (removed directive) bails
    // before RINIT, and base post-deactivate destroys the
    // fiber-stacks hash RINIT allocates (segfault measured).
    if XDEBUG_RINIT_DONE.swap(false, std::sync::atomic::Ordering::SeqCst) {
        xdebug::zm_deactivate_xdebug(0, xdebug_module_number());
        xdebug::zm_post_zend_deactivate_xdebug();
    }
    // Round 518: intl RSHUTDOWN (zm_deactivate_intl: clears
    // current_collator/grapheme_iterator, resets global error)
    // with the other deactivates, before the ini restore.
    intl::zm_deactivate_intl(0, 0);
    // Round 526: pcntl RSHUTDOWN (reset handled signals to
    // SIG_DFL, destroy the signal table, free pending-signal
    // queue) + posix RSHUTDOWN (last_error = 0) with the other
    // deactivates, before the ini restore like C's
    // zend_deactivate_modules.
    #[cfg(unix)]
    {
        pcntl::zm_deactivate_pcntl(0, 0);
        posix::zm_deactivate_posix(0, 0);
    }
    // Round 528: pgsql RSHUTDOWN (release default link, destroy
    // field/table oid hashes, rollback persistent transactions)
    // with the other deactivates, before the ini restore like
    // C's zend_deactivate_modules. ldap/pdo_pgsql have no
    // RSHUTDOWN in their C module entries.
    pgsql::zm_deactivate_pgsql(0, 0);
    // Round 535: ffi RSHUTDOWN (destroys the callbacks and
    // weak_types hashes) with the other deactivates, before
    // the ini restore like C's zend_deactivate_modules.
    ffi::zm_deactivate_ffi(0, 0);
    // Round 508: filter RSHUTDOWN (dtors the raw GET/POST/COOKIE/
    // SERVER/ENV copies filter_input reads) with the other
    // deactivates, before the ini restore like C's
    // zend_deactivate_modules.
    filt::zm_deactivate_filter(0, 0);
    // Round 509: Phar RSHUTDOWN (releases the intercepted
    // functions flag, destroys the per-request fname/alias/
    // persist maps, frees cached_fp/cwd/openssl_privatekey)
    // with the other deactivates, before the ini restore like
    // C's zend_deactivate_modules.
    phar::zm_deactivate_phar(0, 0);
    // Round 537: tidy RSHUTDOWN (clean_output restored to
    // INI_ORIG_BOOL) with the other deactivates, before the
    // ini restore like C's zend_deactivate_modules.
    tidy::zm_deactivate_tidy(0, 0);
    // Round 541: pdo_dblib RSHUTDOWN (frees the globals
    // oserrstr/dberrstr/lastmsg error strings) with the other
    // deactivates, before the ini restore like C's
    // zend_deactivate_modules.
    pdodblib::zm_deactivate_pdo_dblib(0, 0);
    // Round 542: readline RSHUTDOWN (dtor _readline_completion
    // and, when set, rl_callback_handler_remove + dtor
    // _prepped_callback) with the other deactivates.
    readline::zm_deactivate_readline(0, 0);
    // Round 517: OPcache post-deactivate (accel_post_deactivate,
    // the module entry's post_deactivate_func: release the cached
    // cwd string, discard a bailout-left pending-ce cache, safe-
    // unlock SHM, counted/accelerator_enabled = false) plus the
    // extension deactivate hook (accel_deactivate -> JIT no-op).
    // C runs post-deactivate after zend_deactivate destroys
    // resources; the cwd string is request-allocated and the SHM
    // unlock must happen before the next request's RINIT reader-
    // enter, both satisfied here with the other deactivates. The
    // function itself no-ops when the accelerator never started.
    accel::accel_deactivate();
    accel::accel_post_deactivate();
    // Round 499: php_libxml_post_deactivate moved after the
    // resource destroy below (C: zend_post_deactivate_modules
    // runs after zend_deactivate destroys resources; resetting
    // the libxml filename handlers before a user stream's
    // stream_close let DOMDocument::loadXML read external
    // entities bypassing open_basedir — bug61367).
    OUTPUT_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
    zi::zend_ini_deactivate();
    OUTPUT_ACTIVE.store(true, std::sync::atomic::Ordering::SeqCst);
    // Round 50: the response is fixed once the buffers are flushed
    // (C shutdown step 3) — nothing after this point
    // (sapi_send_headers, the resource destroy, the RSHUTDOWN
    // mirrors) may write into it; their errors go straight to real
    // stdout, like C's post-deactivation (*php_output_direct.as_ptr()).
    OUTPUT_ACTIVE.store(false, std::sync::atomic::Ordering::SeqCst);
    // Round 18: exceptions from __destruct (step 2) and from the
    // output flush (step 3) are swallowed in C — both steps run
    // inside zend_try in php_request_shutdown (main/main.c:2014,
    // 2018) — so they must NOT be printed (bug77751: the oracle
    // prints nothing for an ob callback that throws, it just exits
    // 255). Clear any pending exception silently, but record the
    // failure in the exit code. Clearing here, right after the
    // flush, also stops a later throw during the resource destroy
    // from printing this exception via zend_throw_exception_internal's
    // already-pending branch.
    if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
        (*ea::executor_globals.as_ptr()).exception = std::ptr::null_mut();
        (*ea::executor_globals.as_ptr()).exit_status = 255;
    }
    // Round 18: send headers at request end (php_request_shutdown
    // step 6, main/main.c:2032: php_output_deactivate sends them).
    // The harness never calls php_output_deactivate (it would call
    // php_header, still a stub), so sapi_send_headers is called
    // directly — it is a no-op when headers were already sent, and
    // it runs a registered header callback (bug71891: the callback
    // echoes 'header'; a shutdown function it registers never
    // runs, because php_call_shutdown_functions already ran above
    // and php_free_shutdown_functions below only frees the list).
    crate::zend_alloc_shim::sapi_send_headers();
    // Round 18: php_request_shutdown step 7 + zend_deactivate
    // (main/main.c:2040, Zend/zend.c:1393) — free the shutdown
    // function list, then destroy the regular resource list.
    // The rsrc destroy runs each resource's dtor, so streams
    // left open at request end get their close callbacks
    // (gh15205_2: a user stream wrapper's stream_close must fire
    // even without an explicit fclose()). After the flush above:
    // destructors may have written to streams.
    bf::php_free_shutdown_functions();
    // Round 526: basic RSHUTDOWN's last_http_headers clear
    // (ext/standard/basic_functions.c PHP_RSHUTDOWN_FUNCTION(basic):
    // zval_ptr_dtor(&BG(last_http_headers))) runs inside C's
    // zend_deactivate_modules, BEFORE shutdown_executor closes the
    // resource list — so a user stream wrapper's stream_close at
    // request end sees http_get_last_response_headers() === null
    // (gh25693, only reachable once pcntl landed: its SKIPIF needs
    // pcntl_fork/posix_kill). The harness scattered the rest of
    // basic RSHUTDOWN (putenv_ht above) but never this line, and
    // the headers also leaked into the next request.
    crate::zend_variables::zval_ptr_dtor(
        &raw mut (*bf::basic_globals.as_ptr()).last_http_headers as *mut _,
    );
    (*bf::basic_globals.as_ptr()).last_http_headers.u1.type_info = z::IS_UNDEF as u32;
    // Round 18: close the regular resource list, then destroy it
    // (zend_deactivate: shutdown_executor's zend_close_rsrc_list,
    // then zend_destroy_rsrc_list). The close MUST come first: it
    // runs each resource's dtor (e.g. a user stream wrapper's
    // stream_close, gh15205_2) while the executor is still up —
    // C's comment on zend_close_rsrc_list says user handlers must
    // be called here, not in the destroy, "at that point the
    // executor has already shut down and the process would crash".
    // The first version of this tail called destroy without close
    // and corrupted the MM heap (spl+stream_filters in the shared
    // test process): the user close callbacks ran with the symbol
    // table already destroyed. After the close every entry is
    // marked type=-1, so the destroy only frees the structs.
    // Round 506: destroy the symbol table, like
    // zend_shutdown_executor_values' non-fast path
    // (Zend/zend_execute_API.c:291). Release C takes the fast
    // path and shutdown_memory_manager reclaims the whole heap
    // instead; the harness never shuts the MM down (its
    // per-request rebuild design keeps process state in the
    // heap), so user variables leaked every request — a served
    // script's $a of 12000 strings stayed allocated across
    // requests, real_size grew by chunks per request, and the
    // fourth heavy request hit the hard limit and killed the
    // server (gh24777). Destroying the table frees the values
    // (arrays/strings/superglobals; objects were already
    // destructed above) so their pages/chunks return to the
    // allocator and check_limit can free cached chunks. Guarded
    // on arData and zeroed after, so a tail that runs before
    // init_executor (startup fatal) or twice cannot double-free;
    // init_executor re-inits the table next request.
    // Server mode only: in the CLI/e2e in-process flow the
    // destroy corrupts the heap over many sequential requests
    // (probed: scanner A aborts with "zend_mm_heap corrupted"
    // after ~544 tests; resource/superglobal zvals in the
    // table outlive the tail's resource-list destroy in ways
    // the harness's leak-by-design lifecycle relied on). A
    // served request is a real request boundary, and the
    // symbol values must be freed there or heavy scripts leak
    // across requests (gh24777).
    if (SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst))
        && !(*ea::executor_globals.as_ptr()).symbol_table.c2rust_unnamed.arData.is_null()
    {
        // Round 552: a FastCGI request is the same real request
        // boundary as a served -S request; without the destroy,
        // user variables leak across accept-loop requests.
        crate::zend_hash::zend_hash_graceful_reverse_destroy(std::mem::transmute(
            &raw mut (*ea::executor_globals.as_ptr()).symbol_table,
        ));
        std::ptr::write_bytes(&raw mut (*ea::executor_globals.as_ptr()).symbol_table, 0, 1);
    }
    zend_close_rsrc_list(&raw mut (*ea::executor_globals.as_ptr()).regular_list);
    // Round 625: destroy user entries + main op_array(s) here,
    // mirroring C order (zend_shutdown_executor_values: symbol
    // table, close_rsrc_list, constants/functions/classes;
    // zend_deactivate then destroys the rsrc list and, later,
    // the object store). Resource-valued constants (STDOUT =
    // fopen(...) in amphp) dtor through the still-live rsrc
    // list; enum case objects through the still-live object
    // store. Both segfaulted/corrupted when this ran at the
    // arena free, after those destroys.
    destroy_user_entries_above_snapshot();
    destroy_main_op_arrays();
    zend_destroy_rsrc_list(&raw mut (*ea::executor_globals.as_ptr()).regular_list);
    // Round 625: collect reference cycles left by the symbol /
    // static / constant destroys above. Release C reclaims
    // them with the MM heap shutdown the harness cannot run;
    // without a collect, closure<->object cycles (framework
    // container/router graphs) leaked ~160KB/request in
    // probes and Laravel ~239KB/request. C's non-fast path
    // gc_collect_cycles.get()()s at the same point of
    // zend_shutdown_executor_values (debug builds).
    if long_lived_sapi() {
        crate::zend_gc::zend_gc_collect_cycles();
    }
    // Round 548: when dl() loaded a temporary module this
    // request, run the real zend_post_deactivate_modules
    // (full-tables-cleanup branch): it calls every module's
    // post_deactivate_func (libxml/uri included, so the hand
    // calls below are skipped to avoid running them twice)
    // and then destructs + unloads + unregisters the
    // temporary tail modules, so the next request in this
    // process can dl() the same extension again (C:
    // php_request_shutdown step 11).
    if (*ea::executor_globals.as_ptr()).full_tables_cleanup {
        api::zend_post_deactivate_modules();
    } else {
        lx::php_libxml_post_deactivate();
        // Round 501: uri post-deactivate (destroys the lexbor
        // whatwg parser/idna/mraw statics and zeroes them for
        // the next request in this process).
        uri::zm_post_zend_deactivate_uri();
    }
    // Round 14: mirror PHP_RSHUTDOWN_FUNCTION(pcre) — frees the
    // per-request gctx_zmm + the cached subpats tables.
    pc::zm_deactivate_pcre(0, 0);
    // Round 20: mirror PHP_RSHUTDOWN_FUNCTION(mysqli) — frees
    // MyG(error_msg) if a connect error set one.
    mi::zm_deactivate_mysqli(0, 0);
    // Round 36: mirror PHP_RSHUTDOWN_FUNCTION(mbstring) — frees the
    // per-request detect-order list, clears the http input
    // identification + last-used encoding, resets
    // internal_encoding_set.
    mb::zm_deactivate_mbstring(0, 0);
    // Round 488: mirror PHP_RSHUTDOWN_FUNCTION(zlib).
    zb::zm_deactivate_zlib(0, 0);
    // Round 14 (rest): mirror RSHUTDOWN's php_deactivate_ticks —
    // clears the tick-function list so one test's registered tick
    // functions don't leak into the next request.
    mt::php_deactivate_ticks();
    // Round 18: catch-all for exceptions raised by the remaining
    // shutdown steps (header callback, resource dtors): C swallows
    // them in zend_try and clears the pending exception in
    // shutdown_executor, exiting 255. Never let a pending exception
    // escape the tail — the next request would trip over it.
    if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).exception.is_null()) {
        (*ea::executor_globals.as_ptr()).exception = std::ptr::null_mut();
        (*ea::executor_globals.as_ptr()).exit_status = 255;
    }
    // Round 48: disarm the execution timer and deactivate Zend
    // signals (php_request_shutdown steps 4 and 16,
    // main/main.c:2025, 2095) — the pair of request_startup's
    // zend_set_timeout/zend_signal_activate. zend_unset_timeout
    // disarms ITIMER_PROF (no-op when timeout_seconds is 0, e.g.
    // after set_time_limit(0)); zend_signal_deactivate only flips
    // active=0 and drops any queued signals — like C it does NOT
    // restore the OS handlers, so a stray signal after the
    // request still reaches zend_signal_handler, which dispatches
    // to the original handlers activate copied in. Without the
    // disarm, the 30 s default timer armed at request start
    // would fire into a later request (or into idle time in a
    // lib-test process) and set vm_interrupt on unrelated code.
    ea::zend_unset_timeout();
    zsig::zend_signal_deactivate();
    // Round 506: in server mode, trim cached MM chunks and
    // re-apply the memory limit at request end, mirroring
    // php_request_shutdown step 15 (main/main.c:2083-2092:
    // shutdown_memory_manager + zend_set_memory_limit). The
    // full MM shutdown cannot run here (harness Once state
    // points into heap chunks; the next served request
    // corrupts — probed), so only shutdown's cached-chunk
    // trimming runs (zend_alloc::zend_mm_trim_cached_chunks).
    // Without it real_size stayed at the high-water mark
    // across served requests and a huge allocation after
    // heavy requests queued a delayed OOM (gh24777).
    if SERVER_MODE.load(std::sync::atomic::Ordering::SeqCst)
        || FCGI_MODE.load(std::sync::atomic::Ordering::SeqCst)
    {
        // Round 552: FastCGI accept-loop requests share this
        // long-lived cleanup (see the symbol-table destroy
        // above).
        // Round 507: destroy the big per-request executor/compiler
        // allocations init_executor/init_compiler re-create on
        // every request_startup, mirroring the non-fast path of
        // shutdown_executor (Zend/zend_execute_API.c:488-534) +
        // shutdown_compiler. In C the fast path skips these
        // because shutdown_memory_manager reclaims the whole
        // heap; the harness cannot shut the MM down (Once state
        // points into heap chunks, R506), so each allocation the
        // next request_startup replaces must be freed here or it
        // leaks into the heap and pins its chunk. Measured idle
        // leak before this round: +341,024 bytes/request, of
        // which the arena chain below is 65,536 and the VM stack
        // page (16K zvals) 262,144; the rest is the objects
        // store buckets, included-files/symtable-cache hashes,
        // handler stacks and friends destroyed here. Server
        // mode only, like the symbol-table destroy above; the
        // next request's init_executor/init_compiler re-create
        // every one of these.
        crate::zend_execute::zend_vm_stack_destroy();
        while (*ea::executor_globals.as_ptr()).symtable_cache_ptr
            > &raw mut (*ea::executor_globals.as_ptr()).symtable_cache
                as *mut *mut ea::zend_array
        {
            (*ea::executor_globals.as_ptr()).symtable_cache_ptr =
                (*ea::executor_globals.as_ptr()).symtable_cache_ptr.sub(1);
            let cached = *(*ea::executor_globals.as_ptr()).symtable_cache_ptr;
            if crate::zend_type_core::ptr_is_present(cached.is_null()) {
                zend_hash_destroy(std::mem::transmute(cached));
                crate::zend_alloc::_efree(cached as *mut std::ffi::c_void);
            }
        }
        if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).included_files.c2rust_unnamed.arData.is_null()) {
            zend_hash_destroy(std::mem::transmute(
                &raw mut (*ea::executor_globals.as_ptr()).included_files,
            ));
            std::ptr::write_bytes(&raw mut (*ea::executor_globals.as_ptr()).included_files, 0, 1);
        }
        crate::zend_stack::zend_stack_destroy(std::mem::transmute(
            &raw mut (*ea::executor_globals.as_ptr()).user_error_handlers_error_reporting,
        ));
        crate::zend_stack::zend_stack_destroy(std::mem::transmute(
            &raw mut (*ea::executor_globals.as_ptr()).user_error_handlers,
        ));
        crate::zend_stack::zend_stack_destroy(std::mem::transmute(
            &raw mut (*ea::executor_globals.as_ptr()).user_exception_handlers,
        ));
        crate::zend_lazy_objects::zend_lazy_objects_destroy(std::mem::transmute(
            &raw mut (*ea::executor_globals.as_ptr()).lazy_objects_store,
        ));
        crate::zend_objects_API::zend_objects_store_destroy(std::mem::transmute(
            &raw mut (*ea::executor_globals.as_ptr()).objects_store,
        ));
        if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).in_autoload.is_null()) {
            zend_hash_destroy(std::mem::transmute((*ea::executor_globals.as_ptr()).in_autoload));
            crate::zend_alloc::_efree(
                (*ea::executor_globals.as_ptr()).in_autoload as *mut std::ffi::c_void,
            );
            (*ea::executor_globals.as_ptr()).in_autoload = std::ptr::null_mut();
        }
        if (*ea::executor_globals.as_ptr()).ht_iterators
            != &raw mut (*ea::executor_globals.as_ptr()).ht_iterators_slots
                as *mut ea::HashTableIterator
        {
            crate::zend_alloc::_efree(
                (*ea::executor_globals.as_ptr()).ht_iterators as *mut std::ffi::c_void,
            );
            (*ea::executor_globals.as_ptr()).ht_iterators =
                &raw mut (*ea::executor_globals.as_ptr()).ht_iterators_slots
                    as *mut ea::HashTableIterator;
        }
        (*ea::executor_globals.as_ptr()).ht_iterators_used = 0;
        if crate::zend_type_core::ptr_is_present((*ea::executor_globals.as_ptr()).get_gc_buffer.start.is_null()) {
            crate::zend_alloc::_efree(
                (*ea::executor_globals.as_ptr()).get_gc_buffer.start as *mut std::ffi::c_void,
            );
            (*ea::executor_globals.as_ptr()).get_gc_buffer.start = std::ptr::null_mut();
            (*ea::executor_globals.as_ptr()).get_gc_buffer.cur = std::ptr::null_mut();
            (*ea::executor_globals.as_ptr()).get_gc_buffer.end = std::ptr::null_mut();
        }
        crate::zend_weakrefs::zend_weakrefs_shutdown();
        crate::zend_fibers::zend_fiber_shutdown();
        c::shutdown_compiler();
        // Round 507: php_request_shutdown step 14
        // (main/main.c:2075-2078) — destroy the per-request
        // stream wrapper/filter/error hash copies
        // (FG(stream_wrappers) etc., lazily copied from the
        // persistent globals during the request). The harness
        // never shut them down, so the copies leaked each
        // served request; the next request re-copies from the
        // persistent hashes php_init_stream_wrappers rebuilds
        // in request_startup.
        ms::php_shutdown_stream_hashes();
        // Round 507: destroy the compiler arena, like
        // zend_deactivate -> shutdown_compiler ->
        // zend_arena_destroy(CG(arena)) (Zend/zend.c:1393,
        // zend_compile.c). init_compiler creates a fresh 64 KiB
        // arena block chain on every request_startup and the
        // harness never destroyed the old one, so each served
        // request leaked the whole chain into the MM heap:
        // measured +341,024 bytes of memory_get_usage() per
        // idle served request, scattered across the heavy
        // request chunks so they never became empty/cached for
        // check_limit to free (gh24777). The chain holds this
        // request's compile/run-time-cache allocations (the
        // startup region re-registers every internal function
        // and class with EG(active) set, so their
        // run_time_cache/mutable-data allocations land in the
        // arena; the next request re-registers fresh copies, so
        // nothing reachable after this tail points into it).
        // Server mode only, like the symbol-table destroy
        // above: the CLI/e2e in-process flow keeps its
        // leak-by-design lifecycle. CG(arena) is nulled so a
        // second tail cannot double-free; init_compiler
        // re-creates it next request.
        let mut arena = (*c::compiler_globals.as_ptr()).arena;
        (*c::compiler_globals.as_ptr()).arena = std::ptr::null_mut();
        while crate::zend_type_core::ptr_is_present(arena.is_null()) {
            let prev = (*arena).prev;
            crate::zend_alloc::_efree(arena as *mut std::ffi::c_void);
            arena = prev;
        }
        crate::zend_alloc::zend_mm_trim_cached_chunks();
        // Lift the limit for the next request's startup region:
        // C's module-startup allocations are persistent and do
        // not count against the request limit, while the
        // harness re-runs its startup region in the MM heap
        // every served request — with the script's limit still
        // in force, startup allocations queue a delayed OOM
        // and RINITs fail (probed: uri RINIT assert after heavy
        // requests). run_script_inner re-applies
        // PG(memory_limit) after the -d loop, before execution.
        crate::zend_alloc::zend_mm_force_memory_limit(usize::MAX);
    }
    // Round 625: CLI/lib requests destroy the main op_array
    // here (the long-lived block above already did, before the
    // arena free; this is then a no-op).
    destroy_main_op_arrays();
    // Round 506: end-of-shutdown delayed-OOM reset (see the entry
    // reset above; main/main.c:2087).
    (*ea::executor_globals.as_ptr()).delayed_oom.state = ea::ZEND_OOM_STATE_NONE;
    }
}
// ---------------------------------------------------------------------------
// Built-in server support (round 19, -S; src/cli_server.rs).
//
// The server runs scripts through run_script_named (cli_mode=true,
// so output streams live to stdout as in the CLI and is also
// captured for the response body). Before each request the server
// calls set_server_request below; after it, server_response_headers
// reads the response code + headers the script stored in
// SG(sapi_headers), and server_after_request runs the per-request
// cleanup the single-request CLI flow never needed.
// ---------------------------------------------------------------------------

/// Round 19: server mode for the built-in server. When on,
/// request_startup wires NO header handler into sapi_module.get() (C's
/// cli-server SAPI has none), so sapi_header_add_op stores every
/// header in SG(sapi_headers) for the server to send; the CLI
/// handler would free them instead. Only ever set by the server
/// binary; the e2e tests and the plain CLI never touch it, so their
/// behaviour (headers_list() empty, like the oracle CLI) is
/// unchanged.
pub static SERVER_MODE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_server_mode(on: bool) {
    SERVER_MODE.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Round 547: CGI mode for the php-cgi binary (sapi/cgi). When
/// on, request_startup wires the cgi-fcgi SAPI (name/pretty,
/// no header handler, sapi_cgi_send_headers/flush/log_message/
/// register_variables/activate/deactivate/getenv/read_post/
/// read_cookies), INI_INIT registers the cgi.* ini table, the
/// registry gains cgi-fcgi between zip and redis (redis shifts
/// to #69), the apache_* functions register under it, and the
/// CLI-only pieces (HARDCODED_INI, PHP_CLI_PROCESS_TITLE,
/// STDIN/STDOUT/STDERR, cli_*_process_title, $_SERVER
/// materialization, shell callbacks) stay off — mirroring
/// cgi_main.c. Only ever set by src/bin/php-cgi.rs.
pub static CGI_MODE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_cgi_mode(on: bool) {
    CGI_MODE.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Round 547: dl() exists under php-cgi only in command-line
/// mode (cgi_main.c sets additional_functions only when
/// !cgi && !fastcgi && !bindpath). Set by the php-cgi driver
/// before module startup.
pub static CGI_DL: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_cgi_dl(on: bool) {
    CGI_DL.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Round 547: CGI no-headers for this request (-q, and implied
/// by -f/-l/-i/-v/-m in cgi_main.c). Applied in run_script_inner
/// after the X-Powered-By block (see there). The driver sets it
/// before each request; -T repeats re-set it per iteration.
pub static CGI_NO_HEADERS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_cgi_no_headers(on: bool) {
    CGI_NO_HEADERS.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Round 552: FastCGI mode for the php-cgi binary (-b bindpath
/// or a FastCGI listening socket on stdin; cgi_main.c's
/// `fastcgi || bindpath`). When on, output_write routes to
/// sapi_fcgi_ub_write while a request is in flight,
/// request_startup wires the sapi_fcgi_* callback overrides,
/// output never streams to the process stdout, and
/// request_tail runs the long-lived cleanup the -S server
/// needs (symbol-table/executor destroy, MM trim, memory-limit
/// lift/re-apply) so accept-loop requests do not leak into
/// each other. Only ever set by src/bin/php-cgi.rs, before
/// module startup.
pub static FCGI_MODE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_fcgi_mode(on: bool) {
    FCGI_MODE.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Round 67: module-startup-only mode for the -S server start
/// (see server_module_startup). While set, request_startup()
/// returns right after its module-startup region (after the
/// round-60 errno restore), before the per-request boundary.
/// Only ever set by server_module_startup itself, cleared before
/// it returns, so the first request runs the whole function.
static MODULE_STARTUP_ONLY: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Round 67: run the module-startup region of request_startup()
/// at -S process start (called from run_server, after
/// set_server_mode, before print_banner). C's main runs
/// php_module_startup before do_cli_server
/// (sapi/cli/php_cli.c:1355), so -d extension warnings, the
/// auto_detect deprecation and MINIT failures happen before the
/// banner; the harness used to run all of it lazily on the first
/// request (the Onces inside request_startup), so the server
/// printed the banner and listened first, and a failing browscap
/// killed the process on the first request instead of at startup
/// (rc 254, no banner — probed). The flag makes request_startup
/// return before the per-request boundary (no capture clear, no
/// php_output_activate, no sapi_activate, no timeout arming —
/// arming the ITIMER_PROF with no request running would fire
/// SIGPROF into the accept loop); the first request re-enters
/// request_startup with the flag clear and runs the whole
/// function, the Onces above skipping. A startup fatal inside
/// the region needs no bailout: EG(bailout) is NULL at server
/// start, so cli_error_cb's tail cannot longjmp, and the only
/// E_CORE_ERROR there (browscap MINIT failure) exits -2 directly
/// in cli_error_cb, matching the oracle's 254.
pub fn server_module_startup() {
    module_startup_only();
    }

/// Round 547: the module-startup-only call shared by the -S
/// server (server_module_startup above) and the php-cgi driver
/// (C's php_module_startup before the force_redirect check /
/// usage / request loop in cgi_main.c main).
pub fn module_startup_only() {
    unsafe {
    // Round 67: run_script_inner's pre-request_startup setup,
    // which the early call otherwise skips. The MM must be
    // started (start_memory_manager + interned_strings_init)
    // before any allocation in the module-startup region — without
    // it the first zend_startup_constants allocation segfaults
    // (the server path never ran init_mm_for_tests; only each
    // request's run_script_inner does). Hold the guard only for
    // this call: the first request re-locks it, and a guard held
    // across run_server would deadlock it. cli_error_cb must be
    // wired or startup warnings/fatals go through
    // zend_error_cb_default (no display_startup_errors gates, no
    // HTML format, no exit(-2) on browscap). The fatal backtrace
    // is suppressed for the call, like run_script_inner's startup
    // sequence (restored after: the first request re-arms it).
    // activate_interned_strings runs under the guard, in
    // run_script_inner's order (activation before module startup).
    let _mm = crate::init_mm_for_tests();
    z::zend_error_cb.set(Some(cli_error_cb));
    SUPPRESS_FATAL_BACKTRACE.store(true, std::sync::atomic::Ordering::SeqCst);
    activate_interned_strings();
    // Round 68: install a bailout around the module-startup region
    // (same shape as run_script_inner's): a removed-directive
    // E_CORE_ERROR from the directive check longjmps here, and C's
    // main() exits 1 when php_module_startup returns FAILURE
    // (sapi/cli/php_cli.c:1355-1359). Without it EG(bailout) is NULL
    // at server start, so cli_error_cb's fatal tail returns normally
    // after setting exit_status=255 and the server would print the
    // banner and listen. The only E_CORE_ERROR that can reach this
    // bailout is the directive check — a browscap MINIT failure
    // exits -2 directly in cli_error_cb before the bailout
    // (module_initialized is still false there). A longjmp out
    // skips the flag restores below, but the process exits 1
    // immediately, so no cleanup is needed.
    let mut __bailout: ea::sigjmp_buf = [ea::__jmp_buf_tag {
        __jmpbuf: [0; 8],
        __mask_was_saved: 0,
        __saved_mask: ea::__sigset_t { __val: [0; 16] },
    }; 1];
    let __orig_bailout = (*ea::executor_globals.as_ptr()).bailout;
    (*ea::executor_globals.as_ptr()).bailout = &raw mut __bailout;
    if __sigsetjmp(&raw mut __bailout as *mut ea::__jmp_buf_tag, 0) != 0 {
        // Fatal during module startup (removed directive): exit 1 like C.
        std::process::exit(1);
    }
    MODULE_STARTUP_ONLY.store(true, std::sync::atomic::Ordering::SeqCst);
    request_startup();
    (*ea::executor_globals.as_ptr()).bailout = __orig_bailout;
    MODULE_STARTUP_ONLY.store(false, std::sync::atomic::Ordering::SeqCst);
    SUPPRESS_FATAL_BACKTRACE.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Round 41: reflection mode for the CLI's --rf/--rc/--re/--rz/
/// --ri dispatch. When on, request_startup skips
/// cli_register_file_handles (same gating idiom as SERVER_MODE):
/// C's do_cli calls it only in the STANDARD / CLI_DIRECT /
/// PROCESS_STDIN arms, never in the reflection arms
/// (php_cli.c:1041-1130), so the oracle's `--re Core` has no
/// STDIN/STDOUT/STDERR constants. Only ever set by the CLI
/// binary's Mode::Reflection arm, before its run_snippet call;
/// the process then exits (or --repeat repeats the same
/// reflection), so it is never cleared. Lib tests never set it.
pub static REFLECTION_MODE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_reflection_mode(on: bool) {
    REFLECTION_MODE.store(on, std::sync::atomic::Ordering::SeqCst);
}

/// Round 42: suppress the fatal-error backtrace while the harness
/// runs its request-startup sequence (request_startup, the -d loop,
/// the removed-directive checks, $argv, output-handler startup).
/// C runs the equivalent work at module startup with
/// EG(active)==0, so zend_error() never fetches a backtrace there
/// (Zend/zend.c:1536) and the oracle prints no trace — e.g. the
/// removed-directive E_CORE_ERRORs ("Directive 'magic_quotes_gpc'
/// is no longer available in PHP") and the browscap MINIT failure
/// ("Unable to start standard module", 7 get_browser tests). The
/// harness runs the same work after activation (EG(active)==1), so
/// the translated zend_error DOES fetch one (empty array -> the
/// synthetic "#0 {main}"). run_script_inner sets this true on
/// entry and clears it just before the mode dispatch, so script
/// execution (compile + run, all modes) shows the trace C shows.
/// It replaces the round-19 `has_context` gate in cli_error_cb
/// (in_compilation || current_execute_data), which was too broad:
/// a missing auto_prepend/auto_append file fails in
/// open_file_for_scanning, before zend_compile sets in_compilation
/// and with no execute frame yet, so the gate swallowed the "#0
/// {main}" the oracle prints there. A bailout out of the startup
/// sequence (a directive E_CORE_ERROR) skips the clear, but the
/// request is exiting (rc 1 since round 43, see STARTUP_PHASE)
/// and the next run_script_inner call sets the flag again, so a
/// stale true cannot leak into a later script phase. Only
/// consulted by cli_error_cb (cli_mode only); lib tests never
/// install that callback.
pub static SUPPRESS_FATAL_BACKTRACE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Round 43: true while run_script_inner is still in its startup
/// sequence (request_startup, -d loop, directive checks, ...),
/// cleared just before the mode dispatch — the same boundary as
/// SUPPRESS_FATAL_BACKTRACE. A fatal that bails out during this
/// phase is a module/request-startup failure in C, not a request
/// fatal: php_module_startup failing returns FAILURE and main()
/// exits 1 (sapi/cli/php_cli.c:1354-1359), and do_cli's `err:`
/// label sets EG(exit_status) = 1 (php_cli.c:1199-1202). The
/// harness used to return 255 for these (the request-fatal code
/// the catch branch reads from EG(exit_status)) — probed:
/// `-d magic_quotes_gpc=1` (and every other removed directive)
/// exits 1 on the oracle, 255 here, with byte-identical output.
/// The catch branch returns 1 while this flag is set. A bailout
/// out of the startup sequence skips the clear, but the request
/// is exiting and the next run_script_inner call sets the flag
/// again, so a stale true cannot leak into a later script phase
/// (same reasoning as SUPPRESS_FATAL_BACKTRACE). The browscap
/// MINIT failure is unaffected: it exits -2 (254) directly from
/// cli_error_cb before any bailout (probed: 254 on both sides).
pub static STARTUP_PHASE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Round 48: process-wide Once for zend_signal_startup (see
/// request_startup) — C calls it once per process in do_cli
/// (sapi/cli/php_cli.c:1284); the harness has no do_cli entry,
/// so the first request_startup in the process runs it.
static SIGNAL_STARTUP: std::sync::Once = std::sync::Once::new();

/// Round 43: what a -S router dispatch does when the router
/// returns false. `Script(code, filename)` runs the served script
/// in the SAME harness request (C's dispatch_router decline →
/// dispatch_script, one request: the router's variables leak
/// into the served script, probed); `Static` means the
/// translated target is a static file — the harness only reports
/// the decline (see ROUTER_DECLINED) and the server falls
/// through to its static dispatch.
pub enum DeclineTarget<'a> {
    Script(&'a str, &'a str),
    Static,
    /// Round 53: the router declined to a script target whose file
    /// cannot be read (a NUL in the translated path — C's
    /// dispatch_script 400s on it, but the error page is queued
    /// behind the request shutdown's SAPI 200, so the client sees
    /// a 200 with just the router's output). Nothing runs on
    /// decline; the server sends the empty 200 itself. Still a
    /// router dispatch (is_router, ROUTER_DECLINED) — only the
    /// second execution is skipped (the `_` arm in the Execute
    /// arm below already covers it).
    Unreachable,
}

/// Round 43: set by the Execute arm when the primary file script
/// of a router dispatch completed normally with return value
/// exactly `false` — C's dispatch_router decline test
/// (sapi/cli/php_cli_server.c:2301-2306: decline =
/// Z_TYPE(retval) == IS_FALSE, only when the dispatch
/// succeeded). Read by the -S server after a router dispatch
/// whose target is a static file: a decline there falls through
/// to the static dispatch. (When the target is a script,
/// run_script_inner already ran it in the same request — see
/// `decline` — so the server never consults this flag then.)
/// Set on every Execute-arm run (false for non-router requests),
/// so a stale true cannot leak into a later request.
pub static ROUTER_DECLINED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Returns true when the last Execute-arm run declined (see
/// ROUTER_DECLINED). Only the -S server reads it, right after a
/// router dispatch.
pub fn router_declined() -> bool {
    ROUTER_DECLINED.load(std::sync::atomic::Ordering::SeqCst)
}

/// Round 44: whether the SAPI headers were already sent during
/// the execute phase of the last Execute-arm run — i.e. whether
/// SG(headers_sent) was set before request_tail ran. C's
/// cli-server SAPI sends the router's header block on the first
/// SAPI write of the router dispatch (php_output_header →
/// php_header → sapi_send_headers, main/output.c:1132), so a
/// router that echoes / warns / flush()es has its headers on the
/// wire before the static dispatch, while a silent router — or
/// one whose output stayed in an ob_start() buffer until the
/// request tail — has them discarded by C's decline path
/// (php_cli_server.c:2358-2370 swaps send_headers to the discard
/// fn for php_request_shutdown). The -S server reads this after
/// a router decline to a static file to decide whether the
/// response starts with the router's header block (sent) or with
/// the router's raw output (not sent — the ob content precedes
/// the static header block on the oracle, probed). Sampled right
/// after the primary dispatch in the Execute arm, next to
/// ROUTER_DECLINED; reset at the top of run_script_inner so a
/// stale true cannot leak into a later request.
pub static ROUTER_HEADERS_SENT: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Returns true when the last Execute-arm run sent its SAPI
/// headers during execution (see ROUTER_HEADERS_SENT). Only the
/// -S server reads it, right after a router dispatch.
pub fn router_headers_sent() -> bool {
    ROUTER_HEADERS_SENT.load(std::sync::atomic::Ordering::SeqCst)
}

/// Round 506: whether the cli-server send_headers must discard
/// instead of writing — C swaps in sapi_cli_server_discard_headers
/// for php_request_shutdown when a router declines to a static
/// file (php_cli_server.c:2358-2370), so a silent/ob-buffered
/// router's headers never reach the wire ahead of the static
/// dispatch. Set in the Execute arm on a static decline, reset
/// at the top of run_script_inner; read by
/// cli_server::sapi_cli_server_send_headers.
pub static SERVER_DISCARD_HEADERS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Returns true when send_headers must discard (see
/// SERVER_DISCARD_HEADERS). Only cli_server.rs reads it.
pub fn server_discard_headers() -> bool {
    SERVER_DISCARD_HEADERS.load(std::sync::atomic::Ordering::SeqCst)
}

/// Round 516: php_handle_aborted_connection (main/main.c:2761,
/// translated in main_main.rs) for cli_server::server_ub_write
/// — marks PG(connection_status) aborted, disables output,
/// and bails out of the script unless ignore_user_abort.
pub fn handle_aborted_connection() {
    mm::php_handle_aborted_connection();
    }

/// Round 49: whether any output was written to the capture during
/// request_startup's sapi_activate() — i.e. the post_max_size
/// overrun warning (the only output sapi_activate can produce).
/// In C that warning goes through php_error_cb → php_output_write
/// with no output buffer active yet, so the headers are sent
/// (php_output_header → sapi_send_headers) and php_request_startup's
/// X-Powered-By block (`expose_php && !headers_sent`) skips the
/// header. The harness's cli_error_cb writes straight to the
/// capture and never marks headers_sent, so the block would add
/// X-Powered-By anyway — probed: the oracle sends no X-Powered-By
/// for an over-limit urlencoded/chunked POST, the harness did.
/// Sampled around sapi_activate() in request_startup (the capture
/// is empty there — the clear just ran — so any growth is the
/// warning); reset at the top of run_script_inner; read by the
/// X-Powered-By block below. The multipart warning does NOT set
/// this: it fires later, in php_hash_environment, after the
/// X-Powered-By block — and the oracle sends X-Powered-By for it.
pub static STARTUP_OUTPUT_SENT: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Round 35: the server variables for the current request, in C's
/// registration order (sapi_cli_server_register_variables,
/// sapi/cli/php_cli_server.c:687-769 — DOCUMENT_ROOT, REMOTE_ADDR,
/// REMOTE_PORT, SERVER_SOFTWARE, SERVER_PROTOCOL, SERVER_NAME,
/// SERVER_PORT, REQUEST_URI, REQUEST_METHOD, SCRIPT_NAME,
/// SCRIPT_FILENAME, [PATH_INFO], PHP_SELF, [QUERY_STRING], then the
/// request headers). Built by build_server_vars in cli_server.rs
/// and set before run_script_named on every script dispatch; the
/// server register function (zend_alloc_shim.rs) reads them. This
/// replaces the old set_server_env transport, which put the vars
/// into the PROCESS ENVIRONMENT (std::env::set_var): they leaked
/// into $_ENV, phpinfo's Environment table and getenv() — C's
/// server registers them directly into $_SERVER and never touches
/// the environment (probed: getenv('DOCUMENT_ROOT') is false on
/// the oracle). One request at a time — the server is
/// single-threaded and sequential — so a plain Mutex<Vec> is
/// enough, like SERVER_BODY above. A static-file request never
/// reads it; a script dispatch overwrites the whole vec, so no
/// previous request's value can leak.
static SERVER_VARS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

pub fn set_server_vars(vars: Vec<(String, String)>) {
    *SERVER_VARS.lock().unwrap() = vars;
}

pub(crate) fn server_vars_snapshot() -> Vec<(String, String)> {
    SERVER_VARS.lock().unwrap().clone()
}

/// Round 36: the current request's headers in C's
/// `headers_original_case` form (sapi/cli/php_cli_server.c:1412,
/// 1718-1721) for `apache_request_headers()` / `getallheaders()`:
/// original-case names, first spelling kept, duplicate values joined
/// with ", " (a repeat spelled differently adds a new key carrying
/// the running joined value — gh16137). Built by the server's request
/// parser in cli_server.rs and set before run_script_named on every
/// script dispatch, next to SERVER_VARS. Same single-threaded
/// sequential-server reasoning as SERVER_VARS.
static REQUEST_HEADERS_ORIG: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

pub fn set_request_headers_orig(headers: Vec<(String, String)>) {
    *REQUEST_HEADERS_ORIG.lock().unwrap() = headers;
}

pub(crate) fn request_headers_orig_snapshot() -> Vec<(String, String)> {
    REQUEST_HEADERS_ORIG.lock().unwrap().clone()
}

/// Round 19: the request body for the server's
/// `(*sapi_module.as_ptr()).read_post` (main/SAPI.c: sapi_read_post_block reads
/// through it). One request at a time — the server is
/// single-threaded and sequential — so a plain Mutex<(bytes,
/// offset)> is enough. NOTE: this only takes effect once the
/// gen-shim abort stub `sapi_read_post_block` is replaced by the
/// faithful main/SAPI.c implementation (another file — see the
/// round-19 NOTES draft); until then php://input aborts the server
/// process, and a POST request aborts even earlier in
/// sapi_handle_post at request startup.
static SERVER_BODY: Mutex<(Vec<u8>, usize)> = Mutex::new((Vec::new(), 0));

fn server_read_post(buf: *mut c_char, count: usize) -> usize {
    unsafe {
    let mut g = SERVER_BODY.lock().unwrap();
    let avail = g.0.len().saturating_sub(g.1);
    let n = avail.min(count);
    if crate::zend_type_core::value_is_positive(n) {
        php_zend_helpers::c_copy_nonoverlapping(g.0.as_ptr().add(g.1), buf as *mut u8, n);
        g.1 += n;
    }
    n
    }
}

/// Round 19: describe one server request to the engine. Called by
/// the server BEFORE run_script_named, so the values are in place
/// when request_startup runs php_hash_environment (which parses
/// $_GET from query_string and imports the environment into
/// $_SERVER) and when the script runs. Every field is set on every
/// request — sapi_activate resets only a few of them, so a stale
/// value (e.g. a previous request's query string or Cookie) would
/// otherwise leak into the next request. The CStrings are leaked,
/// like the argv threading in run_script_inner (a few hundred bytes
/// per request in a test server).
///
/// - `request_uri` is the raw request target including the query
///   string ("/index.php?status=200&loc=1"), as C keeps it.
/// - `path_translated` is the filesystem path of the script to run.
/// - `query_string` / `content_type` / `cookie_data` are None when
///   the request has none (C stores NULL).
/// - `headers_only` is true for HEAD: C's sapi_activate sets it
///   from the method, and php_header() then suppresses script
///   output (the harness's hand-written sapi_activate does not do
///   this, so the server sets it here).
/// - Also resets SG(sapi_headers).http_response_code to 200: C's
///   cli server does this explicitly per request
///   (php_cli_server_request_startup), and the harness never
///   resets it — without this a 500 set by one request would leak
///   into the next request's response. And installs
///   (*sapi_module.as_ptr()).read_post for the body (see SERVER_BODY).
/// Round 53: SG(request_info) fields are C strings — a NUL byte in
/// one truncates it there (C stores pointers into length-tracked
/// buffers, and every downstream use is strlen-based).
/// CString::new panics on a NUL instead, which killed the whole -S
/// server (exit 101) on a raw NUL in the query, Content-Type or
/// Cookie (probed). Truncate at the first NUL, like C.
fn cstr_trunc(s: &str) -> std::ffi::CString {
    let truncated = match s.find('\0') {
        Some(i) => &s[..i],
        None => s,
    };
    std::ffi::CString::new(truncated).unwrap()
}

#[allow(clippy::too_many_arguments)]
pub fn set_server_request(
    method: &str,
    request_uri: &str,
    path_translated: &str,
    query_string: Option<&str>,
    content_type: Option<&str>,
    cookie_data: Option<&str>,
    content_length: i64,
    headers_only: bool,
    body: &[u8],
) {
    unsafe {
    // Round 625: free the previous request's CStrings.
    free_tracked_cstrings(&SERVER_CSTRINGS);
    let ri = &raw mut (*shim::sapi_globals.as_ptr()).request_info;
    (*ri).request_method =
        tracked_cstring(&SERVER_CSTRINGS, cstr_trunc(method));
    (*ri).request_uri =
        tracked_cstring(&SERVER_CSTRINGS, cstr_trunc(request_uri));
    (*ri).path_translated =
        tracked_cstring(&SERVER_CSTRINGS, cstr_trunc(path_translated));
    (*ri).query_string = match query_string {
        Some(q) => tracked_cstring(&SERVER_CSTRINGS, cstr_trunc(q)),
        None => std::ptr::null_mut(),
    };
    (*ri).content_type = match content_type {
        Some(t) => tracked_cstring(&SERVER_CSTRINGS, cstr_trunc(t)) as *const c_char,
        None => std::ptr::null(),
    };
    (*ri).cookie_data = match cookie_data {
        Some(c) => tracked_cstring(&SERVER_CSTRINGS, cstr_trunc(c)),
        None => std::ptr::null_mut(),
    };
    (*ri).content_length = content_length;
    (*ri).headers_only = headers_only;
    // C's cli server resets the response code per request (see
    // above); the harness's sapi_activate leaves it alone.
    (*shim::sapi_globals.as_ptr()).sapi_headers.http_response_code = 200;
    // The body for (*sapi_module.as_ptr()).read_post (see SERVER_BODY).
    {
        let mut g = SERVER_BODY.lock().unwrap();
        *g = (body.to_vec(), 0);
    }
    (*shim::sapi_module.as_ptr()).read_post = Some(server_read_post);
    // Round 19: mark this a server request (SG(server_context)
    // non-NULL) so sapi_activate runs its POST branch (C's cli
    // server sets the server context; the plain CLI leaves it NULL).
    // The value is never dereferenced by the harness (sapi_flush only
    // passes it on when a flush fn is set, and none is).
    static SERVER_CONTEXT_SENTINEL: php_zend_helpers::SyncCell<u8> = php_zend_helpers::SyncCell::new(0);
    (*shim::sapi_globals.as_ptr()).server_context =
        SERVER_CONTEXT_SENTINEL.as_ptr() as *mut ::core::ffi::c_void;
    }
}

/// Round 55: the custom status line a served script set with
/// `header("HTTP/1.1 404 Custom")` — SG(sapi_headers).
/// http_status_line, set by the translated sapi_header_op's
/// "HTTP/..." branch (zend_alloc_shim.rs) and read verbatim by
/// C's sapi_cli_server_send_headers (php_cli_server.c:556-562)
/// when it is set. The -S server reads it after run_script_file
/// returns, next to server_response_headers, and sends it as the
/// status line instead of the default `{version} {code} {reason}`
/// line (probed: "HTTP/1.1 404 Custom Reason" on an HTTP/1.0
/// request; "HTTP/1.0 418 I'm a teapot" instead of the harness's
/// "418 Unknown Status Code").
///
/// The line cannot be read live only: the harness's
/// sapi_send_headers frees it at the end of every call
/// (sapi_send_headers_free, main/SAPI.c:494), and it runs during
/// execution — the first echo/flush sends the headers, so a
/// script that sets the line and then echoes/flushes would find
/// it gone by dispatch end (probed: flush1/flush3). C sends the
/// line at that first flush and then frees it, so the snapshot
/// taken there is exactly the line C put on the wire:
/// snapshot_status_line() copies it the first time
/// sapi_send_headers runs with a live line, and server_status_line()
/// prefers the snapshot over the live value. A later header()
/// cannot replace it (headers_sent blocks header() after the
/// first send), and http_response_code() after header('HTTP/...')
/// only warns and changes the code — the line stays (probed:
/// hrc.php keeps "HTTP/1.1 404 Custom" on the wire while the
/// access log records 500). header_remove() never touches the
/// line (probed: hrm.php/hrm3.php keep it), so no snapshot
/// invalidation is needed there. Cleared per request in
/// sapi_activate, next to the live line's own reset.
static SENT_STATUS_LINE: std::sync::Mutex<Option<String>> =
    std::sync::Mutex::new(None);

/// Round 55: snapshot SG(sapi_headers).http_status_line into
/// SENT_STATUS_LINE, if a live line exists and no snapshot was
/// taken yet this request. Called from the shim's
/// sapi_send_headers just before it frees the line.
pub(crate) fn snapshot_status_line() {
    unsafe {
    let sg = shim::sapi_globals.as_ptr();
    if crate::zend_type_core::ptr_is_absent((*sg).sapi_headers.http_status_line.is_null()) {
        return;
    }
    let mut slot = SENT_STATUS_LINE.lock().unwrap();
    if slot.is_none() {
        let line = php_zend_helpers::c_cstr_from_ptr((*sg).sapi_headers.http_status_line)
            .to_string_lossy()
            .into_owned();
        *slot = Some(line);
    }
    }
}

/// Round 55: the custom status line in effect for this request
/// (see SENT_STATUS_LINE): the snapshot if sapi_send_headers
/// already ran, else the live line. None when the script never
/// set one.
pub fn server_status_line() -> Option<String> {
    unsafe {
    if let Some(s) = SENT_STATUS_LINE.lock().unwrap().clone() {
        return Some(s);
    }
    let sg = shim::sapi_globals.as_ptr();
    if crate::zend_type_core::ptr_is_absent((*sg).sapi_headers.http_status_line.is_null()) {
        return None;
    }
    Some(
        php_zend_helpers::c_cstr_from_ptr((*sg).sapi_headers.http_status_line)
            .to_string_lossy()
            .into_owned(),
    )
    }
}

/// Round 55: clear SENT_STATUS_LINE for the next request.
/// Called from the shim's sapi_activate, next to the live
/// line's own reset.
pub(crate) fn clear_sent_status_line() {
    *SENT_STATUS_LINE.lock().unwrap() = None;
}

/// Round 55: whether the SAPI headers contain a Date: header
/// that suppresses the auto Date line — C's
/// append_essential_headers (php_cli_server.c:360-375) skips its
/// own Date when a header longer than "Date:" starts with it
/// (case-insensitive). Checked on the raw llist lines, so the
/// bare "Date:" (len 5, probed: does NOT suppress) and a
/// "Date : x" (space before the colon, no suppress) are handled
/// exactly like C. Called by the -S server after run_script_file
/// returns, next to server_response_headers.
pub fn server_has_date_header() -> bool {
    server_response_header_lines().iter().any(|l| {
        l.len() > 5 && l.as_bytes()[..5].eq_ignore_ascii_case(b"Date:")
    })
    }

/// Round 19: read the response back after run_script_named
/// returns — the status code plus the SAPI headers in list order
/// (each split at the first ':' into name/value; the stored strings
/// are the full "Name: value" lines). The headers survive the
/// request tail: sapi_send_headers does not free the list (the
/// harness never runs sapi_deactivate), and the next request's
/// sapi_activate re-inits it — so this must be called before the
/// next request starts, which the server does.
pub fn server_response_headers() -> (i32, Vec<(String, String)>) {
    unsafe {
    let sg = shim::sapi_globals.as_ptr();
    let code = (*sg).sapi_headers.http_response_code;
    // Walk the llist with the zend_llist.rs type (same transmute as
    // zend_alloc_shim.rs's sg_headers_llist); the element data is a
    // sapi_header_struct stored inline.
    let list = std::mem::transmute::<
        *mut crate::ext_opcache_zend_accelerator::zend_llist,
        *mut crate::zend_llist::zend_llist,
    >(&raw mut (*sg).sapi_headers.headers);
    let mut out: Vec<(String, String)> = Vec::new();
    let mut el = (*list).head;
    while crate::zend_type_core::ptr_is_present(el.is_null()) {
        let h = (*el).data.as_ptr()
            as *const crate::ext_opcache_zend_accelerator::sapi_header_struct;
        if crate::zend_type_core::ptr_is_present((*h).header.is_null()) {
            let bytes =
                php_zend_helpers::c_slice((*h).header as *const u8, (*h).header_len);
            let line = String::from_utf8_lossy(bytes).into_owned();
            match line.split_once(':') {
                Some((name, value)) => {
                    out.push((name.trim().to_string(), value.trim().to_string()))
                }
                None => out.push((line, String::new())),
            }
        }
        el = (*el).next;
    }
    (code, out)
    }
}

/// Round 36: the same llist walk as `server_response_headers`, but
/// returning the RAW "Name: value" lines (no splitting/trimming) for
/// `apache_response_headers()`, whose C loop
/// (`add_response_header`, sapi/cli/php_cli_server.c:426-448) does its
/// own splitting: name to the first ':' with trailing spaces/tabs
/// trimmed, value with leading spaces/tabs skipped (trailing kept).
pub fn server_response_header_lines() -> Vec<String> {
    unsafe {
    let sg = shim::sapi_globals.as_ptr();
    let list = std::mem::transmute::<
        *mut crate::ext_opcache_zend_accelerator::zend_llist,
        *mut crate::zend_llist::zend_llist,
    >(&raw mut (*sg).sapi_headers.headers);
    let mut out: Vec<String> = Vec::new();
    let mut el = (*list).head;
    while crate::zend_type_core::ptr_is_present(el.is_null()) {
        let h = (*el).data.as_ptr()
            as *const crate::ext_opcache_zend_accelerator::sapi_header_struct;
        if crate::zend_type_core::ptr_is_present((*h).header.is_null()) {
            let bytes =
                php_zend_helpers::c_slice((*h).header as *const u8, (*h).header_len);
            out.push(String::from_utf8_lossy(bytes).into_owned());
        }
        el = (*el).next;
    }
    out
    }
}

/// Round 19: per-request cleanup the server runs after every
/// script request. The harness's request_tail never runs
/// zm_deactivate_syslog (the single-request CLI/e2e flow never
/// needed it), so a syslog() socket opened in one request stayed
/// open into the next — GH-24308's scandir(/proc/self/fd) still
/// listed it in the following request. Deactivate is a no-op when
/// openlog was never called, so this is safe for every request.
pub fn server_after_request() {
    php_c2rust_standard::ext_standard_syslog::zm_deactivate_syslog(0, 0);
    }
