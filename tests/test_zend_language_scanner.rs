//! Tests for the translated `Zend/zend_language_scanner.c` (module
//! `zend_language_scanner`) — and the first real end-to-end run:
//! `compile_string("<?php echo 42;")` + `zend_execute` producing `42`.
//!
//! The scanner was the last missing piece: `zendlex`
//! (zend_compile.rs) calls `lex_scan` here, which was a gen-shim
//! abort stub until this module landed. The startup path pulled in
//! more TUs before anything could run end-to-end: `zend_ast.c` (the
//! parser calls `zend_ast_create_*` for every node), `zend_list.c` /
//! `zend_stream.c` (`init_compiler`), `zend_float.c`
//! (`init_executor` / `zend_init_fpu`), `zend_stack.c` /
//! `zend_ptr_stack.c` / `zend_llist.c` (compiler/scanner stacks and
//! the resource-destructor list), `zend_lazy_objects.c` /
//! `zend_fibers.c` / `zend_weakrefs.c` (`init_executor`),
//! `zend_constants.c` + `zend_attributes.c` (the global constants
//! table), `zend_opcode.c` (`init_op_array` / `pass_two`),
//! `zend_observer.c` (the VM's observer calls), `zend_inheritance.c`
//! (class/interface implementation checks — including the
//! hand-written `zend_is_class_subtype_of_type`, needed to register
//! Exception because of `getPrevious(): ?Throwable`),
//! `zend_extensions.c` (`zend_internal_run_time_cache_reserved_size`,
//! needed when an op_array takes a run-time cache slot) and
//! `zend_builtin_functions.c` (`zend_fetch_debug_backtrace`, called by
//! Exception::__construct to build the trace). Round 6 added
//! `zend_closures.c` (`zend_register_closure_ce`, so `Closure`,
//! `Closure::bind` / `bindTo` / `fromCallable` and arrow functions
//! run end-to-end; 7 functions in it are hand-written — the c2rust
//! importer drops every function referencing `zend_ce_closure`).
//!
//! Request startup here is the minimal faithful slice of C's
//! `zend_activate` (Zend/zend.c) plus the `zend_startup` /
//! `php_module_startup` pieces it needs: `gc_reset`, `init_compiler`,
//! the global function/class/auto-globals tables, `zend_observer_startup`,
//! `zend_startup_constants` + `zend_register_standard_constants`,
//! `zend_register_interfaces` + `zend_register_default_exception` +
//! `zend_register_iterator_wrapper` + `zend_register_closure_ce` +
//! `zend_register_generator_ce` + `zend_register_weakref_ce` +
//! `zend_register_attribute_ce` + `zend_register_enum_ce` +
//! `zend_register_fiber_ce` (the full `zend_register_default_classes`
//! sequence, in C order), `zend_init_rsrc_list_dtors` +
//! `php_init_stream_wrappers` (so `fopen` resources work — see the
//! comment at the call site), `init_executor`, `startup_scanner`,
//! `zend_vm_init`,
//! `zend_init_exception_op` (after `zend_vm_init`, mirroring
//! `zend_activate` — fills EG(exception_op) so `throw` can dispatch
//! to the CATCH op), plus the function-pointer wiring `zend_startup`
//! normally does (`zend_compile_string`, `zend_execute_ex`) and a
//! capturing `zend_write`. Skipped pieces and why:
//! - `zend_ini_startup` — Zend/zend_ini.c, not translated.

use php_c2rust::zend::zend_write;
use php_c2rust::zend as z;
use php_c2rust::main_spprintf as sp;
use php_c2rust::main_ticks as mt;
use php_c2rust::main_main as mm;
use php_c2rust::ext_standard_php_fopen_wrapper as fw;
use php_c2rust::ext_standard_http_fopen_wrapper as hfw;
use php_c2rust::ext_standard_ftp_fopen_wrapper as ffw;
use php_c2rust::ext_uri_php_uri as uri;
use php_c2rust::ext_ctype as ct;
use php_c2rust::ext_json as js;
use php_c2rust::ext_opcache_zend_accelerator_module as oc;
use php_c2rust::ext_date as dt;
use php_c2rust::main_php_ini as ini;
use php_c2rust::zend_ini as zi;
use php_c2rust::main_output as mo;
use php_c2rust::zend_alloc_shim_generated as shim;
use php_c2rust::ext_standard_basic_functions as bf;
use php_c2rust::ext_standard_exec as exc;
use php_c2rust::ext_standard_password as pw;
use php_c2rust::ext_standard_assert as ast;
use php_c2rust::ext_standard_filters as sf;
use php_c2rust::ext_standard_user_filters as uf;
use php_c2rust::ext_standard_incomplete_class as ic;
use php_c2rust::ext_standard_dl as dlm;
use php_c2rust::ext_standard_proc_open as po;
use php_c2rust::ext_standard_file as ef;
use php_c2rust::main_streams as ms;
use php_c2rust::zend_list as zl;
use php_c2rust::ext_standard_string as ss;
use php_c2rust::ext_hash_hash as hh;
use php_c2rust::ext_pcre as pc;
use php_c2rust::ext_random_random as rr;
use php_c2rust::ext_spl_php_spl as spl;
use php_c2rust::ext_spl_exceptions as se;
use php_c2rust::ext_spl_iterators as si;
use php_c2rust::ext_spl_array as sa;
use php_c2rust::ext_spl_directory as sd;
use php_c2rust::ext_spl_dllist as sdl;
use php_c2rust::ext_spl_heap as sh;
use php_c2rust::ext_spl_fixedarray as sfa;
use php_c2rust::ext_spl_observer as so;
use php_c2rust::ext_reflection as rf;
use php_c2rust::zend_builtin_functions as zbf;
use php_c2rust::zend_API as api;
use php_c2rust::zend_attributes as at;
use php_c2rust::zend_closures as cl;
use php_c2rust::zend_default_classes as dc;
use php_c2rust::zend_enum as en;
use php_c2rust::zend_fibers as fb;
use php_c2rust::zend_generators as gen;
use php_c2rust::zend_iterators as it;
use php_c2rust::zend_weakrefs as wr;
use php_c2rust::zend_compile as c;
use php_c2rust::zend_constants as zc;
use php_c2rust::zend_execute as e;
use php_c2rust::zend_exceptions as ex;
use php_c2rust::zend_hash as h;
use php_c2rust::zend_interfaces as iface;
use php_c2rust::zend_observer as ob;
use php_c2rust::zend_optimizer as opt;
use php_c2rust::zend_execute_API as ea;
use php_c2rust::zend_gc::gc_reset;
use php_c2rust::zend_language_scanner as s;
use php_c2rust::zend_string::{
    zend_interned_strings_activate, zend_string_init, zend_string_release,
};
use std::ffi::{c_char, CString};
use std::sync::{Mutex, Once};

static ACTIVATE_INTERNED: Once = Once::new();
static VM_INIT: Once = Once::new();
static OUTPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());

unsafe extern "C" fn capture_write(s: *const c_char, len: usize) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(s as *const u8, len) };
    OUTPUT.lock().unwrap().extend_from_slice(bytes);
    len
}

fn activate_interned_strings() {
    ACTIVATE_INTERNED.call_once(|| unsafe { zend_interned_strings_activate() });
}

/// Minimal request startup: the `zend_activate()` sequence minus the
/// parts that live in not-yet-translated TUs (see the module docs).
/// Each test is one "request": the compiler/executor state is reset
/// per test, the VM handler table is built once per process.
unsafe fn request_startup() {
    // Round 14 (rest): truncate CG(map_ptr_last) to the saved
    // post-startup value (see MAP_PTR_LAST_BASE below) — this is
    // C's zend_deactivate restoring the zend_activate-saved value,
    // and it is what invalidates previous requests' user-class
    // ce-cache entries (ZSTR_VALID_CE_CACHE checks the index
    // against map_ptr_last).
    c::compiler_globals.map_ptr_last = *MAP_PTR_LAST_BASE.lock().unwrap();
    gc_reset();
    c::init_compiler();
    // Mirror zend_startup (Zend/zend.c:1014-1021): malloc the global
    // function/class/auto-globals tables. Dtors are NULL here — the
    // real ZEND_FUNCTION_DTOR / ZEND_CLASS_DTOR now live in
    // zend_opcode.rs, but the tables are never destroyed in tests,
    // so NULL is fine. Without this, init_executor() segfaults on
    // EG(function_table)->nNumUsed.
    let ft = libc::malloc(std::mem::size_of::<h::HashTable>()) as *mut h::HashTable;
    h::_zend_hash_init(ft, 1024, None, true);
    let ct = libc::malloc(std::mem::size_of::<h::HashTable>()) as *mut h::HashTable;
    h::_zend_hash_init(ct, 64, None, true);
    let ag = libc::malloc(std::mem::size_of::<h::HashTable>()) as *mut h::HashTable;
    h::_zend_hash_init(ag, 8, None, true);
    c::compiler_globals.function_table = ft as *mut c::_zend_array;
    c::compiler_globals.class_table = ct as *mut c::_zend_array;
    c::compiler_globals.auto_globals = ag as *mut c::_zend_array;
    // Mirror php_module_startup (main/main.c:2268): init the observer
    // lists and set both observer extensions to -1. Without this the
    // extension stays 0 (its C zero-initial value) and zend_execute
    // takes the observer path with a garbage handler pointer.
    ob::zend_observer_startup();
    // Mirror zend_startup (Zend/zend.c:1017-1065): malloc + init the
    // global constants table, register TRUE/FALSE/NULL etc. Without
    // this, init_executor() segfaults on EG(zend_constants)->nNumUsed.
    zc::zend_startup_constants();
    zc::zend_register_standard_constants();
    // Round 12: mirror zend_startup (Zend/zend.c:3651):
    // `zend_version_info = strdup(ZEND_CORE_VERSION_INFO)`.
    // The harness never calls zend_startup, so get_zend_version()
    // returns NULL and phpinfo()'s Zend Engine section segfaults
    // on strlen(zend_version). Point at the const instead of
    // strdup'ing (nothing frees it in tests); length is 57.
    static ZEND_VERSION_INIT: std::sync::Once = std::sync::Once::new();
    ZEND_VERSION_INIT.call_once(|| unsafe {
        z::zend_version_info = z::ZEND_CORE_VERSION_INFO.as_ptr() as *mut c_char;
        z::zend_version_info_length = 57;
    });
    // Round 9: mirror `php_init_config`'s hash setup
    // (main/php_ini.c:418): `zend_hash_init(&configuration_hash, 8,
    // NULL, config_zval_dtor, true)`. The full `php_init_config` is
    // NOT called (it parses php.ini via zend_parse_ini_file, which
    // lives in untranslated Zend/zend_ini.c), but the hash itself
    // must be initialized: `cfg_get_entry("date.timezone")` — called
    // by `guess_timezone()` whenever the default timezone was never
    // set — does `zend_hash_str_find(&configuration_hash, ...)` on
    // the zero-initialized static (nTableMask 0, arData NULL), which
    // reads `((uint32_t*)NULL)[hash]` and segfaults at a fixed wild
    // address (0xd2974ff0 = hash("date.timezone") * 4). Diagnosed
    // with an LD_PRELOAD SIGSEGV handler + addr2line + objdump:
    // the faulting load is HT_HASH_EX in zend_hash_str_find, and
    // the address is constant across runs because the hash is.
    // An initialized-but-empty table returns NULL via the
    // `uninitialized_bucket` sentinel instead. Once-only: the hash
    // stays empty (no php.ini is ever parsed here), so re-init
    // would only leak the old bucket array.
    static CONFIG_HASH_INIT: std::sync::Once = std::sync::Once::new();
    CONFIG_HASH_INIT.call_once(|| unsafe {
        let dtor: h::dtor_func_t =
            std::mem::transmute(ini::config_zval_dtor as unsafe extern "C" fn(*mut ini::zval));
        h::_zend_hash_init(
            std::mem::transmute(&raw mut ini::configuration_hash),
            8,
            dtor,
            true,
        );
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
    // reads the (empty) configuration_hash, so no php.ini override
    // applies. Once-only: re-registering would fail —
    // zend_hash_add_ptr rejects the duplicate name and unregisters
    // the module's entries. The values persist across requests (NTS
    // globals). NOTE: the full php_module_startup is NOT called —
    // it runs php_init_config / zend_parse_ini_file, a gen-shim
    // abort stub (zend_ini_parser.c is not translated; there is no
    // php.ini here anyway). And allow_url_include's C default is
    // "0", not "1" — the round-11 note said "1" for both; the
    // harness had been hand-setting it to true.
    static INI_INIT: std::sync::Once = std::sync::Once::new();
    INI_INIT.call_once(|| unsafe {
        zi::zend_ini_startup();
        // Core table: main_main.rs's `ini_entries` (made pub by
        // fixup-main_main.py, round 12). The def struct is
        // layout-identical but distinct per module, so the pointer
        // is cast — same pattern as the ext_functions tables.
        let core = &raw const mm::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            core,
            0,
            php_c2rust::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Zend's own table (Zend/zend.c:1090).
        z::zend_register_standard_ini_entries();
        // File table: ext_standard_file.rs's `ini_entries` (made
        // pub by fixup-ext_standard_file.py, round 12).
        let file = &raw const ef::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            file,
            0,
            php_c2rust::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
        // Round 15: opcache table (ext/opcache/zend_accelerator_module.c)
        // — registers the 54 opcache.* directives into
        // ZCG(accel_directives) so opcache_get_configuration() reports
        // the C defaults. The extension itself is NOT started (no
        // zm_startup_opcache): accel_startup would call zend_jit_init
        // (an abort stub while the JIT TUs are untranslated) and hook
        // zend_compile_file, which would break run_script.
        // accel_startup_ok stays false, so the API functions return
        // false exactly like the C oracle with opcache.enable_cli=0.
        let oc_ini = &raw const oc::ini_entries as *const zi::zend_ini_entry_def;
        let result = zi::zend_register_ini_entries_ex(
            oc_ini,
            0,
            php_c2rust::zend::MODULE_PERSISTENT,
        );
        assert_eq!(result, zi::SUCCESS);
    });
    // Round 12: the 19 math constants (M_E/M_PI/.../INF/NAN) are
    // now registered by `bf::register_basic_functions_symbols(0)`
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
    zl::zend_init_rsrc_list_dtors();
    ms::php_init_stream_wrappers(0);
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
    PLIST_INIT.call_once(|| unsafe {
        zl::zend_init_rsrc_plist();
    });
    // Round 12: proc_open MINIT (ext/standard/proc_open.c) —
    // registers the "process" resource destructor. Per request,
    // not Once: the harness re-inits the destructors table above,
    // so the registration must be redone each request, same as
    // php_init_stream_wrappers re-registering the stream types
    // with stable ids (1/2/3 for streams, then "process").
    po::zm_startup_proc_open(0, 0);
    // Mirror `zm_startup_basic` (ext/standard/basic_functions.c:344):
    // register the "php" URL wrapper. The full MINIT is not called,
    // so the harness registers it directly — same pattern as the
    // `ext_functions` table below. Without this `fopen('php://memory')`
    // fails: `php_stream_locate_url_wrapper` finds no "php" scheme.
    // The wrapper struct type is layout-identical but distinct per
    // module, so the pointer is transmuted.
    let result = ms::php_register_url_stream_wrapper(
        b"php\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const fw::php_stream_php_wrapper),
    );
    assert_eq!(result, ms::SUCCESS);
    // Round 11: same for "http" and "ftp" (ext/standard/
    // http_fopen_wrapper.c + ftp_fopen_wrapper.c) — mirrors
    // `zm_startup_basic` (basic_functions.c:348-349). The wrapper
    // structs are layout-identical but distinct per module, so the
    // pointer is transmuted, same as "php" above.
    let result = ms::php_register_url_stream_wrapper(
        b"http\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const hfw::php_stream_http_wrapper),
    );
    assert_eq!(result, ms::SUCCESS);
    let result = ms::php_register_url_stream_wrapper(
        b"ftp\0".as_ptr() as *const c_char,
        std::mem::transmute(&raw const ffw::php_stream_ftp_wrapper),
    );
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
    ef::file_globals.def_chunk_size = 8192;
    // Mirror ZEND_MINIT_FUNCTION(core) (main/main.c:2402): class
    // registration runs with EG(current_module) = the core module
    // entry. do_register_internal_class derefs it (->type, to decide
    // whether the lowercase name is persistent); with it NULL the
    // registrars segfault on NULL+0x8c.
    let module = Box::leak(Box::new(std::mem::zeroed::<c::_zend_module_entry>()));
    module.type_0 = php_c2rust::zend::MODULE_PERSISTENT as std::ffi::c_uchar;
    ea::executor_globals.current_module = module as *mut _ as *mut ea::_zend_module_entry;
    // Round 13: standard-filters + user-filters MINITs
    // (ext/standard/filters.c, user_filters.c). They MUST run
    // AFTER the current_module assignment above, not up with
    // the stream-wrappers init: `zm_startup_user_filters`
    // registers the php_user_filter / StreamBucket classes, and
    // `do_register_internal_class` derefs
    // EG(current_module)->type (to decide whether the lowercase
    // name is persistent) — with it NULL the first request
    // segfaults on NULL+0x8c inside `zend_register_functions`
    // before any method is processed (bisected 2026-12-02:
    // the crash was in `register_class_php_user_filter`, not
    // in the property declarations or `zend_empty_string`).
    // PER REQUEST, not Once: php_init_stream_wrappers re-inits
    // the filters hash every request, so the standard-filter
    // factories must be re-registered each time; the dtors
    // table is likewise re-init'd per request, so the bucket /
    // brigade destructor ids must be re-registered too. The
    // class re-registration is tolerated like the date classes,
    // and the PSFS_* constants belong per request (the
    // constants table is rebuilt per request — the round-12
    // password lesson).
    let result = sf::zm_startup_standard_filters(0, 0);
    assert_eq!(result, sf::SUCCESS);
    let result = uf::zm_startup_user_filters(0, 0);
    assert_eq!(result, uf::SUCCESS);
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
    bf::basic_globals.page_uid = -1;
    bf::basic_globals.page_gid = -1;
    bf::basic_globals.page_inode = -1;
    bf::basic_globals.page_mtime = -1;
    // Round 14: the real `zend_register_default_classes`
    // (Zend/zend_default_classes.c) — in C order: interfaces,
    // exception, iterator wrapper, closure, generator, weakref,
    // attribute, enum, fiber. It replaces the nine individual
    // registrar calls the harness used to make here.
    dc::zend_register_default_classes();
    // Round 9: stdClass (`register_class_stdClass`, from
    // `zm_startup_core` in zend_builtin_functions.c) — sets
    // `zend_standard_class_def`, which `object_init`/`object_finit`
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
    z::zend_standard_class_def = std::mem::transmute(zbf::register_class_stdClass());
    // Round 13: AssertionError (`register_class_AssertionError`,
    // ext/standard/basic_functions.c `zm_startup_basic`) — the
    // harness cannot run the full basic MINIT (it also
    // re-registers the basic constants, which the harness
    // already registers per request below — a second call
    // would duplicate every constant), so the class is
    // registered directly here, right after the default-classes
    // sequence that provides its parent zend_ce_error. Without
    // it `catch (AssertionError $e)` never matches and
    // assert(false) is an uncaught fatal.
    // (register_class_AssertionError made pub in
    // fixup-ext_standard_basic_functions.py step 6.) The
    // `zend_class_entry` types are layout-identical but distinct
    // per TU, so the parent pointer is transmuted — the same
    // pattern as the `ext_functions` tables below. The return
    // value MUST be stored in `assertion_error_ce` — the
    // definition lives in the assert module itself (already
    // pub; the basic_functions.rs copy is only an extern decl)
    // — zif_assert throws with that static, and
    // zm_startup_basic is the C code that normally assigns it.
    // The harness never runs the full basic MINIT, so this
    // assignment is the harness's job. (First attempt without
    // the assignment still printed nothing after bool(true):
    // the throw used a NULL ce.)
    ast::assertion_error_ce = std::mem::transmute(bf::register_class_AssertionError(
        std::mem::transmute(ex::zend_ce_error),
    ));
    // Round 13: __PHP_Incomplete_Class
    // (`register_class___PHP_Incomplete_Class`,
    // ext/standard/basic_functions.c `zm_startup_basic`) + its
    // object handlers (`php_register_incomplete_class_handlers`,
    // ext/standard/incomplete_class.c). Same zm_startup_basic
    // reason as AssertionError above: the full basic MINIT
    // cannot run, so the class is registered directly here.
    // (register_class___PHP_Incomplete_Class made pub in
    // fixup-ext_standard_basic_functions.py step 7.) The result
    // is stored in the module's own `php_ce_incomplete_class`
    // static (incomplete_class.c defines it for real; var.c and
    // basic_functions.c only declare it extern) and the handlers
    // fill is idempotent, so it runs per request like the other
    // registrars here. Without the class, unserialize() of an
    // unknown class has nowhere to put the data; without the
    // handlers, reading its properties fails.
    ic::php_ce_incomplete_class = std::mem::transmute(bf::register_class___PHP_Incomplete_Class());
    ic::php_register_incomplete_class_handlers();
    // Round 9: ext/date (php_date.c) — `date_register_classes()`
    // (php_date_arginfo.h) registers DateTime/DateTimeImmutable/
    // DateTimeZone/DateInterval/DatePeriod and the Date* exception
    // classes. Same spot as the core registrars above: it needs
    // EG(current_module) (set above) and zend_ce_exception (registered
    // above) for the Date*Exception parents.
    dt::date_register_classes();
    // Round 14: HashContext (`hash_register_classes`, ext/hash/
    // hash.c) — same spot as the date classes above: it needs
    // EG(current_module) (set above). Per request like the date
    // classes (the class table is rebuilt per request); the
    // hashtable + algo registration lives in the Once-guarded
    // zm_startup_hash below.
    hh::hash_register_classes();
    ea::init_executor();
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
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    // Round 13: `dl()` is NOT in the standard `ext_functions`
    // table — it is registered by the CLI SAPI itself
    // (sapi/cli/php_cli.c `additional_functions[]`, alongside
    // cli_set_process_title/cli_get_process_title, which live in
    // the untranslated CLI SAPI TU and stay unregistered). The
    // C oracle's `dl()` works, so the harness registers it the
    // same way: a one-entry table built here. The arginfo is
    // hand-built because c2rust dropped `arginfo_dl` from the
    // dl.c transpile (nothing in that TU references it — the
    // ZEND_FE entry lives in the SAPI table): return bool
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
                unsafe extern "C" fn(*mut dlm::zend_execute_data, *mut dlm::zval),
                unsafe extern "C" fn(*mut bf::zend_execute_data, *mut bf::zval),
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
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    // Same for the Zend builtin functions (zend_builtin_functions.c,
    // round 5): `strlen`, `strcmp`, `func_get_args` and friends live
    // in this TU's own `ext_functions` table (63 entries), NOT in the
    // standard table above. Registering it mirrors
    // `zend_register_module_ex` for the Core module — but NOT
    // `zend_startup_builtin_functions()` itself, which would also
    // call `zm_startup_core` -> `zend_register_default_classes`,
    // still a gen-shim stub (the harness calls the 9 registrars
    // individually instead).
    let btable = &raw const zbf::ext_functions as *const zbf::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(btable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    // Same for the ctype (ext/ctype/ctype.c, round-8 stretch) and json
    // (ext/json/json.c, round-8 stretch) `ext_functions` tables.
    // ctype has no MINIT — the table IS the registration. The json
    // MINIT (`zm_startup_json`, round 9) also registers the
    // JsonSerializable/JsonException classes and the JSON_* constants
    // — called here directly after the function table, the same
    // pattern as round 9's date registrars above.
    let ctable = &raw const ct::ext_functions as *const ct::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ctable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    let jtable = &raw const js::ext_functions as *const js::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(jtable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    // Round 15: opcache function table (ext/opcache/zend_accelerator_module.c)
    // — opcache_get_status/reset/compile_file/is_script_cached/
    // get_configuration/invalidate/jit_blacklist. No MINIT: see INI_INIT above.
    let octable = &raw const oc::ext_functions as *const oc::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(octable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    // Round 9: json MINIT — JsonSerializable/JsonException classes
    // + JSON_* constants. Needs zend_ce_exception (registered above).
    js::zm_startup_json(0, 0);
    // Round 11: uri MINIT (ext/uri/php_uri.c) — registers the Uri
    // classes and the three URI parsers (rfc3986, whatwg,
    // php_parse_url) into the `uri_parsers` hash. The http/ftp
    // wrappers need it: `php_stream_get_uri_parser`
    // (main/streams.c) calls `php_uri_get_parser(NULL)` on every
    // URL open, and without the MINIT that is a gen-shim abort.
    // Needs zend_ce_exception / zend_ce_error (registered above)
    // and EG(current_module) (set above). The whatwg RINIT is not
    // called — it only initialises per-request whatwg state, and
    // the stream stack uses the php_parse_url parser.
    let result = uri::zm_startup_uri(0, 0);
    assert_eq!(result, uri::SUCCESS);
    // Round 12: exec MINIT (ext/standard/exec.c) — sets cmd_max_len
    // via sysconf(_SC_ARG_MAX). Once-only (it only writes a static).
    static EXEC_INIT: Once = Once::new();
    EXEC_INIT.call_once(|| unsafe {
        let result = exc::zm_startup_exec(0, 0);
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
    PASSWORD_INIT.call_once(|| unsafe {
        let result = pw::zm_startup_password(0, 0);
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
    ASSERT_INIT.call_once(|| unsafe {
        let result = ast::zm_startup_assert(0, 0);
        assert_eq!(result, ast::SUCCESS);
    });
    // Same for the date (ext/date/php_date.c, round 9) `ext_functions`
    // table (49 entries: date/time/strtotime/mktime/DateTime methods
    // are plain functions here; the class methods are registered via
    // date_register_classes above). Plus `register_php_date_symbols`
    // (php_date_arginfo.h) for the DATE_* constants — the constants
    // table is already up (zend_startup_constants ran above).
    let dtable = &raw const dt::ext_functions as *const dt::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(dtable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    dt::register_php_date_symbols(0);
    // Round 14: ext/hash (hash.c) `ext_functions` table (15
    // entries) + the hash MINIT + HASH_HMAC constant. The MINIT
    // (`zm_startup_hash`) inits the algo hashtable and registers
    // the algos — Once-only (re-adding would fail the duplicate
    // hash add). The HASH_HMAC constant is registered per request
    // below (same round-12 password lesson: the constants table
    // is rebuilt per request). `register_hash_symbols` also adds
    // SensitiveParameter attributes to hash_hmac/hash_hmac_file/
    // hash_init/hash_pbkdf2/hash_equals/hash_hkdf, so it must run
    // AFTER the table registration above (the lookups would find
    // NULL and the attribute call would segfault).
    let htable = &raw const hh::ext_functions as *const hh::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(htable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    static HASH_INIT: Once = Once::new();
    HASH_INIT.call_once(|| unsafe {
        let result = hh::zm_startup_hash(0, 0);
        assert_eq!(result, hh::SUCCESS);
    });
    hh::register_hash_symbols(0);
    // Round 14: ext/pcre (php_pcre.c) `ext_functions` table (11
    // entries: preg_match/preg_match_all/preg_replace/
    // preg_replace_callback/preg_replace_callback_array/preg_filter/
    // preg_split/preg_quote/preg_grep/preg_last_error/
    // preg_last_error_msg) + the pcre MINIT + PREG_* constants +
    // the per-request RINIT. The GINIT (`zm_globals_ctor_pcre`)
    // inits the persistent pattern cache + the pcre2 contexts
    // (gctx/cctx/mctx/jit_stack/mdata) — Once-only, and it must
    // run BEFORE the MINIT (the MINIT reads pcre_globals.jit).
    // The MINIT (`zm_startup_pcre`) registers the three pcre ini
    // entries (backtrack_limit/recursion_limit/jit — the ini
    // system is up since zend_ini_startup above) + sets
    // php_pcre_version — Once-only. The PREG_* constants are
    // registered per request below (same round-12 password
    // lesson). `zm_activate_pcre` (RINIT) creates the per-request
    // gctx_zmm with the Zend MM allocators — per request; the
    // matching `zm_deactivate_pcre` runs at the end of run_script
    // (it frees gctx_zmm + the cached subpats tables, which are
    // rebuilt lazily on next use).
    let ptable = &raw const pc::ext_functions as *const pc::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(ptable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    static PCRE_INIT: Once = Once::new();
    PCRE_INIT.call_once(|| unsafe {
        pc::zm_globals_ctor_pcre(&raw mut pc::pcre_globals);
        let result = pc::zm_startup_pcre(0, 0);
        assert_eq!(result, pc::SUCCESS);
    });
    pc::register_php_pcre_symbols(0);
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
    // zend_ce_exception/zend_ce_error (registered above). The
    // MT_RAND_MT19937/MT_RAND_PHP constants are registered per
    // request below (same round-12 password lesson).
    // `zm_activate_random` (RINIT) resets combined_lcg_seeded /
    // mt19937_seeded — per request. No GINIT call is needed: it
    // only clears fallback_seed_state.initialized, which the
    // zero-initialized Rust static already has. The full
    // zm_startup_random is NOT called (it would only re-run the
    // class registration above).
    let rtable = &raw const rr::ext_functions as *const rr::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(rtable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    rr::random_register_classes();
    rr::register_random_symbols(0);
    let result = rr::zm_activate_random(0, 0);
    assert_eq!(result, rr::SUCCESS);
    // Round 14: ext/spl (php_spl.c) `ext_functions` table (15
    // entries: spl_autoload_call/spl_autoload_extensions/
    // spl_autoload_functions/spl_autoload_register/
    // spl_autoload_unregister/spl_autoload/class_implements/
    // class_parents/class_uses/iterator_to_array/iterator_count/
    // iterator_apply/spl_object_hash/spl_object_id) + the 8
    // sub-MINITs, each registering its classes — per request like
    // the date/hash/random classes (the class table is rebuilt
    // per request; the handler-struct memcpy/offset/free_obj
    // setup inside each MINIT is idempotent). C order from
    // zm_startup_spl: exceptions, iterators, array, directory,
    // dllist, heap, fixedarray, observer. They need
    // EG(current_module) (set above), zend_ce_exception /
    // zend_ce_iterator / zend_ce_aggregate / zend_ce_arrayaccess /
    // zend_ce_serializable / zend_ce_countable / zend_ce_stringable
    // (all from the default-classes sequence above) and
    // php_json_serializable_ce (from the json MINIT above —
    // SplFixedArray's parent list needs it). The top-level
    // zm_startup_spl is NOT called (it would only re-run the
    // sub-MINITs above); its one other job, `zend_autoload =
    // spl_perform_autoload`, is done directly below so `new
    // UndefinedClass` dispatches to the SPL autoloader (the two
    // `zend_string`/`zend_class_entry` types are layout-identical
    // but distinct per TU, so the fn pointer is transmuted).
    let stable = &raw const spl::ext_functions as *const spl::zend_function_entry;
    let result = api::zend_register_functions(
        std::ptr::null_mut(),
        std::mem::transmute(stable),
        std::ptr::null_mut(),
        php_c2rust::zend::MODULE_PERSISTENT,
    );
    assert_eq!(result, api::SUCCESS);
    let result = se::zm_startup_spl_exceptions(0, 0);
    assert_eq!(result, se::SUCCESS);
    let result = si::zm_startup_spl_iterators(0, 0);
    assert_eq!(result, si::SUCCESS);
    let result = sa::zm_startup_spl_array(0, 0);
    assert_eq!(result, sa::SUCCESS);
    let result = sd::zm_startup_spl_directory(0, 0);
    assert_eq!(result, sd::SUCCESS);
    let result = sdl::zm_startup_spl_dllist(0, 0);
    assert_eq!(result, sdl::SUCCESS);
    let result = sh::zm_startup_spl_heap(0, 0);
    assert_eq!(result, sh::SUCCESS);
    let result = sfa::zm_startup_spl_fixedarray(0, 0);
    assert_eq!(result, sfa::SUCCESS);
    let result = so::zm_startup_spl_observer(0, 0);
    assert_eq!(result, so::SUCCESS);
    // (fn item is zero-sized — coerce to a fn pointer first.)
    let spl_autoload: unsafe extern "C" fn(
        *mut spl::_zend_string,
        *mut spl::_zend_string,
    ) -> *mut spl::_zend_class_entry = spl::spl_perform_autoload;
    ea::zend_autoload = std::mem::transmute(Some(spl_autoload));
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
    // It needs EG(current_module) (set above) and zend_ce_exception
    // (default-classes sequence above). The module has no
    // ext_functions table (NULL in the module entry) and no
    // constants, so there is nothing else to register.
    let result = rf::zm_startup_reflection(0, 0);
    assert_eq!(result, rf::SUCCESS);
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
    bf::register_basic_functions_symbols(0);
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
    ef::register_file_symbols(0);
    // Round 12 (fix): the PASSWORD_* constants
    // (PASSWORD_BCRYPT/PASSWORD_DEFAULT/...), per request like
    // the date/basic symbols above. They used to be registered
    // only by the Once-guarded zm_startup_password, so they
    // vanished after the first request (fresh constants table
    // per request) and the password e2e failed with empty output
    // in the full suite while passing alone.
    pw::register_password_symbols(0);
    // The string-intrin submodule MINIT (`zm_startup_string_intrin`,
    // ext/standard/string.c, round 7) picks the SSE4.2 vs default
    // `php_addslashes` implementation by CPUID. It has no
    // untranslated dependencies (only the hand-written
    // `zend_cpu_supports_sse42` in the same TU), so unlike the full
    // basic MINIT it can run here — mirroring what `zm_startup_basic`
    // does via BASIC_MINIT_SUBMODULE(string_intrin). Without it
    // `php_addslashes_ptr` stays None and addslashes() panics.
    let result = ss::zm_startup_string_intrin(0, 0);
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
    let result = php_c2rust::ext_standard_crc32_x86::zm_startup_crc32_x86_intrin(0, 0);
    assert_eq!(
        result,
        php_c2rust::ext_standard_crc32_x86::SUCCESS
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
    let result = php_c2rust::ext_standard_base64::zm_startup_base64_intrin(0, 0);
    assert_eq!(
        result,
        php_c2rust::ext_standard_base64::SUCCESS
    );
    s::startup_scanner();
    VM_INIT.call_once(|| e::zend_vm_init());
    // `zend_activate` (Zend/zend.c:1070) calls zend_init_exception_op()
    // after zend_vm_init (1008): it fills EG(exception_op)[0..2] with
    // ZEND_HANDLE_EXCEPTION ops. Without it the throw path sets
    // EX(opline) = EG(exception_op) = zeros and the VM panics
    // dispatching opcode 0 with a NULL handler.
    php_c2rust::zend::zend_init_exception_op();
    // `zend_startup`'s function-pointer wiring (Zend/zend.c:992-1002).
    // Cross-module fn pointers need a transmute: each module has its
    // own layout-identical `zend_string` / `zend_execute_data` types.
    let compile_string_fn: unsafe extern "C" fn(
        *mut s::zend_string,
        *const c_char,
        s::zend_compile_position,
    ) -> *mut s::zend_op_array = s::compile_string;
    c::zend_compile_string = Some(std::mem::transmute(compile_string_fn));
    let execute_ex_fn: unsafe extern "C" fn(*mut e::zend_execute_data) = e::execute_ex;
    ea::zend_execute_ex = Some(std::mem::transmute(execute_ex_fn));
    // Round 14 (rest): mirror main/main.c `php_module_startup` for
    // ticks — `php_startup_ticks` (llist_init of PG(tick_functions),
    // Once: re-init would leak) and wire the executor's
    // `zend_ticks_function` hook to the real `php_run_ticks` (the
    // ZEND_TICKS opcode handler in zend_execute.rs calls it when
    // set; without this `declare(ticks=1)` silently never fires).
    // `php_deactivate_ticks` (llist_clean) runs at the end of
    // run_script, mirroring RSHUTDOWN.
    static TICKS_INIT: Once = Once::new();
    TICKS_INIT.call_once(|| unsafe {
        mt::php_startup_ticks();
    });
    let run_ticks_fn: unsafe extern "C" fn(::core::ffi::c_int) = mt::php_run_ticks;
    z::zend_ticks_function = Some(std::mem::transmute(run_ticks_fn));
    // Mirror main/main.c:2282-2283 (`php_module_startup` fills the
    // `zend_utility_functions` table): wire `zend_printf_to_smart_str`
    // / `zend_printf_to_smart_string` to spprintf.c's implementations
    // (round 8). Without this `zend_vstrpprintf` / `zend_vspprintf`
    // panic on the None expect — which is what `zend_strpprintf`
    // (number_format's "%.*F") and the var_dump `%.*H` floats call.
    // Cross-module fn pointers need a transmute: each module has its
    // own layout-identical `smart_str` / `smart_string` types.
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
    // Round 11: mirror `zend_startup` (Zend/zend.c) calling
    // `zend_startup_system_id()` — it inits the MD5 context that
    // the real `zend_add_system_entropy` (zend_system_id.c, landed
    // this round; the round-10 hand-written no-op is deleted) feeds.
    // Must run BEFORE zend_optimizer_startup below:
    // `zend_func_info_startup` calls `zend_add_system_entropy`
    // via `zend_get_op_array_extension_handle`, and the context
    // must be initialized by then.
    static SYSTEM_ID_INIT: Once = Once::new();
    SYSTEM_ID_INIT.call_once(|| unsafe {
        php_c2rust::zend_system_id::zend_startup_system_id();
    });
    // Round 10: mirror `zend_startup` (Zend/zend.c:1081) calling
    // `zend_optimizer_startup()` — it runs `zend_func_info_startup()`
    // (Zend/Optimizer/zend_func_info.c, landed this round), which
    // builds the function-signature database the DFA/SCCP passes
    // read. Once-only: it no-ops on repeat calls (rid != -1).
    // `zend_get_resource_handle` (zend_extensions.rs) only bumps a
    // static counter, so no executor state is needed here.
    static OPTIMIZER_INIT: Once = Once::new();
    OPTIMIZER_INIT.call_once(|| unsafe {
        let result = opt::zend_optimizer_startup();
        assert_eq!(result, opt::SUCCESS);
    });
    // Round 9: output buffering (main/output.c). Mirror
    // php_module_startup (main/main.c:2255, 2275): php_output_startup()
    // once, then route echo through php_output_write. The SAPI write
    // (sapi_module.ub_write) is the harness capture, and headers_sent
    // is set: the CLI SAPI has no real headers, and php_header is
    // still a gen-shim abort stub — php_output_header() calls it
    // whenever headers have not been sent yet, so without this the
    // first echo would abort. php_output_direct is pointed at the
    // capture too (it is the fallback for unbuffered/disabled writes).
    static OUTPUT_INIT: Once = Once::new();
    OUTPUT_INIT.call_once(|| unsafe {
        mo::php_output_startup();
        shim::sapi_globals.headers_sent = 1;
        shim::sapi_module.ub_write = Some(capture_write);
        // Round 12: the harness is the CLI SAPI (the C oracle is
        // sapi/cli/php) — php_sapi_name() reads sapi_module.name
        // and returns null when it is unset (the zeroed static).
        shim::sapi_module.name = b"cli\0".as_ptr() as *mut c_char;
        mo::php_output_direct = Some(capture_write);
    });
    // Per request (mirrors php_request_startup, main/main.c:1922):
    // reset the output globals and the handler stack.
    mo::php_output_activate();
    zend_write = Some(mo::php_output_write);
    // Round 14 (rest): save CG(map_ptr_last) after all the MINITs
    // above (the zend_activate side of the save/restore pair — see
    // the restore at the top of this function). Everything allocated
    // after this point in the request (user classes/functions) gets
    // truncated away at the next request_startup, so their ce-cache
    // entries cannot leak into the next request.
    *MAP_PTR_LAST_BASE.lock().unwrap() = c::compiler_globals.map_ptr_last;
}

// Round 14 (rest): the ce-cache (ZSTR_VALID_CE_CACHE) lives in
// CG(map_ptr), and C truncates CG(map_ptr_last) at request end
// (zend_deactivate restores the value zend_activate saved), so a
// class name's cached entry dies with its request. The harness
// never calls zend_activate/zend_deactivate, so map_ptr_last grew
// forever and a class name declared in one request (e.g. `class C`
// in end_to_end_json_minit_classes_constants) kept its cached
// entry into the next request — `new C()` in a later test returned
// the stale class (no hooks, "Undefined property"). The save (end
// of request_startup) / restore (start of request_startup) pair
// above mirrors C. The value is only touched under the MM guard
// (request_startup runs inside run_script / the tests' _mm guard).
static MAP_PTR_LAST_BASE: std::sync::Mutex<usize> = std::sync::Mutex::new(0);


/// Compile `code` and run it, returning everything it `echo`ed.
unsafe fn run_script(code: &str) -> Vec<u8> {
    let _mm = php_c2rust::init_mm_for_tests();
    activate_interned_strings();
    request_startup();
    OUTPUT.lock().unwrap().clear();

    let cstr = CString::new(code).unwrap();
    let src = zend_string_init(cstr.as_ptr(), code.len(), false);
    // Call through the `zend_compile_string` pointer, the real engine
    // dispatch path (set by request_startup above).
    let compile = c::zend_compile_string.expect("zend_compile_string wired");
    let op_array = compile(
        src as *mut c::zend_string,
        b"test.php\0".as_ptr() as *const c_char,
        s::ZEND_COMPILE_POSITION_AT_OPEN_TAG as c::zend_compile_position,
    );
    assert!(!op_array.is_null(), "compile_string returned NULL for {code:?}");
    // Round 10: run the optimizer over the compiled op_array, the
    // way OPcache calls `zend_optimize_script()` on a compiled
    // script (PHP 8.5 has no compiler hook for it — the optimizer
    // only runs from ext/opcache). Build a `zend_script` around the
    // op_array: the optimizer works on `script.main_op_array` in
    // place and the passes may reallocate the opcode array, so copy
    // the struct in and back out. The function/class tables are
    // initialized empty — a zeroed table would segfault
    // `zend_hash_find_ptr` (round 9's configuration_hash lesson) —
    // and the foreach loops then just visit main_op_array.
    // `filename` stays NULL: no pass reads it at debug_level 0.
    // Level -1 is OPcache's default (all passes, including the
    // call-graph path for pass 6+7).
    let mut script: opt::zend_script = std::mem::zeroed();
    script.main_op_array = std::ptr::read(op_array as *mut opt::zend_op_array);
    h::_zend_hash_init(
        std::mem::transmute(&mut script.function_table),
        8,
        None,
        true,
    );
    h::_zend_hash_init(
        std::mem::transmute(&mut script.class_table),
        8,
        None,
        true,
    );
    opt::zend_optimize_script(&mut script, -1, 0);
    std::ptr::write(op_array as *mut opt::zend_op_array, script.main_op_array);
    let mut retval: e::zval = std::mem::zeroed();
    e::zend_execute(op_array as *mut e::zend_op_array, &mut retval);
    zend_string_release(src);
    // Round 9: end output buffering for this request (mirrors
    // RSHUTDOWN's php_output_end_all, main/main.c:2018): flush any
    // buffers the script left open, so the next test starts at ob
    // level 0. (Not php_output_deactivate: it calls
    // php_output_header(), and php_header is still a gen-shim abort
    // stub — headers_sent is 1 here, but deactivate also frees the
    // handler stack, which php_output_activate rebuilds per request
    // anyway.)
    mo::php_output_end_all();
    // Round 14: mirror PHP_RSHUTDOWN_FUNCTION(pcre) — frees the
    // per-request gctx_zmm + the cached subpats tables.
    pc::zm_deactivate_pcre(0, 0);
    // Round 14 (rest): mirror RSHUTDOWN's php_deactivate_ticks —
    // clears the tick-function list so one test's registered tick
    // functions don't leak into the next request.
    mt::php_deactivate_ticks();
    OUTPUT.lock().unwrap().clone()
}

#[test]
fn lex_scan_returns_open_tag_then_echo() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        request_startup();

        // Feed "<?php echo 42;" to the scanner directly.
        let code = b"<?php echo 42;";
        let src = zend_string_init(code.as_ptr() as *const c_char, code.len(), false);
        let fname = zend_string_init(b"test.php\0".as_ptr() as *const c_char, 8, false);
        let mut zv: s::zval = std::mem::zeroed();
        zv.value.str_0 = src as *mut s::zend_string;
        zv.u1.type_info = s::IS_STRING_EX as u32;
        s::zend_prepare_string_for_scanning(
            &mut zv,
            fname as *mut s::zend_string,
        );
        // Mirror compile_string (ZEND_COMPILE_POSITION_AT_OPEN_TAG):
        // BEGIN(INITIAL). Without it the scanner stays in whatever
        // state the previous script left (ST_IN_SCRIPTING) and '<'
        // lexes as a literal operator (60) instead of T_OPEN_TAG.
        s::language_scanner_globals.yy_state = s::yycINITIAL as std::ffi::c_int;
        // Pass NULL elem (non-parser mode): with a non-null elem the
        // scanner is in PARSER_MODE() and T_OPEN_TAG is *skipped*
        // (RETURN_OR_SKIP_TOKEN) — the bison parser never sees it.
        // First token: T_OPEN_TAG (394), then T_ECHO (291).
        assert_eq!(s::lex_scan(&mut zv, std::ptr::null_mut()), s::T_OPEN_TAG);
        assert_eq!(s::lex_scan(&mut zv, std::ptr::null_mut()), s::T_ECHO);
        // `zend_prepare_string_for_scanning` extends the string in
        // place (realloc): `src` is stale afterwards — release the
        // current pointer in `zv`, not `src` (releasing `src` is a
        // double-free and corrupts the MM heap — "zend_mm_heap
        // corrupted" under parallel test threads).
        zend_string_release(zv.value.str_0 as *mut _);
        zend_string_release(fname);
    }
}

#[test]
fn parse_to_ast_produces_stmt_list() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        request_startup();

        let code = b"<?php echo 42;";
        let src = zend_string_init(code.as_ptr() as *const c_char, code.len(), false);
        let fname = zend_string_init(b"test.php\0".as_ptr() as *const c_char, 8, false);
        let mut arena: *mut s::zend_arena = std::ptr::null_mut();
        let ast = s::zend_compile_string_to_ast(
            src as *mut s::zend_string,
            &mut arena,
            fname as *mut s::zend_string,
        );
        assert!(!ast.is_null(), "zend_compile_string_to_ast returned NULL");
        // Top-level node is a statement list (ZEND_AST_STMT_LIST = 132).
        assert_eq!((*ast).kind as u32, 132);
        zend_string_release(src);
        zend_string_release(fname);
    }
}

#[test]
fn end_to_end_echo_42() {
    unsafe {
        let out = run_script("<?php echo 42;");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_variable_and_arithmetic() {
    unsafe {
        let out = run_script("<?php $a = 6 * 7; echo $a;");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_string_concat() {
    unsafe {
        let out = run_script("<?php echo \"foo\" . \"bar\";");
        assert_eq!(out, b"foobar");
    }
}

#[test]
fn end_to_end_throw_and_catch() {
    unsafe {
        let out = run_script(
            "<?php try { throw new Exception('boom'); } catch (Exception $e) { echo $e->getMessage(); }",
        );
        assert_eq!(out, b"boom");
    }
}

#[test]
fn end_to_end_closure_call() {
    unsafe {
        let out = run_script("<?php $f = function($x) { return $x * 2; }; echo $f(21);");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_arrow_function() {
    unsafe {
        let out = run_script("<?php $f = fn($x) => $x + 1; echo $f(41);");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_closure_use_capture() {
    unsafe {
        let out = run_script(
            "<?php $a = 40; $f = function() use ($a) { return $a + 2; }; echo $f();",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_closure_from_callable() {
    unsafe {
        let out = run_script(
            "<?php function double($x) { return $x * 2; } $f = Closure::fromCallable('double'); echo $f(21);",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_closure_bind_this() {
    unsafe {
        let out = run_script(
            "<?php class A { public $v = 42; } $f = function() { return $this->v; }; $g = Closure::bind($f, new A); echo $g();",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_first_class_callable() {
    unsafe {
        let out = run_script(
            "<?php function double($x) { return $x * 2; } $f = double(...); echo $f(21);",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_generator_foreach() {
    unsafe {
        let out = run_script(
            "<?php function gen() { yield 1; yield 2; yield 3; } foreach (gen() as $v) { echo $v; }",
        );
        assert_eq!(out, b"123");
    }
}

#[test]
fn end_to_end_generator_send() {
    unsafe {
        let out = run_script(
            "<?php function gen() { $x = yield 10; echo $x; } $g = gen(); echo $g->current(); $g->send(42);",
        );
        assert_eq!(out, b"1042");
    }
}

#[test]
fn end_to_end_generator_get_return() {
    unsafe {
        let out = run_script(
            "<?php function gen() { yield 1; return 7; } $g = gen(); foreach ($g as $v) {} echo $g->getReturn();",
        );
        assert_eq!(out, b"7");
    }
}

#[test]
fn end_to_end_enum_pure() {
    unsafe {
        let out = run_script("<?php enum Suit { case Hearts; case Spades; } echo Suit::Hearts->name;");
        assert_eq!(out, b"Hearts");
    }
}

#[test]
fn end_to_end_enum_backed() {
    unsafe {
        let out = run_script(
            "<?php enum Suit: string { case Hearts = 'H'; case Spades = 'S'; } echo Suit::Hearts->value;",
        );
        assert_eq!(out, b"H");
    }
}

#[test]
fn end_to_end_enum_cases_from_try_from() {
    // Note (round 6): count() was not translated yet, so the cases
    // are enumerated with foreach instead. Round 7 registered
    // ext_functions, so count() works now (see
    // end_to_end_count_builtin) — this test keeps the foreach form.
    unsafe {
        let out = run_script(
            "<?php enum S: string { case A = 'a'; case B = 'b'; } foreach (S::cases() as $c) { echo $c->name; } echo S::from('b')->name; echo S::tryFrom('z') === null ? 'null' : 'x';",
        );
        assert_eq!(out, b"ABBnull");
    }
}

#[test]
fn end_to_end_enum_match() {
    unsafe {
        let out = run_script(
            "<?php enum S { case A; case B; } $s = S::A; echo match($s) { S::A => 'a', S::B => 'b' };",
        );
        assert_eq!(out, b"a");
    }
}

#[test]
fn end_to_end_count_builtin() {
    // Round 7 headline: count() is an ext/standard function, now
    // callable from PHP scripts via the registered ext_functions table.
    unsafe {
        let out = run_script("<?php echo count([1,2,3]);");
        assert_eq!(out, b"3");
        let out = run_script("<?php echo count([]);");
        assert_eq!(out, b"0");
    }
}

#[test]
fn end_to_end_array_merge_builtin() {
    // array_merge is also in ext/standard/array.c (round 6).
    unsafe {
        let out = run_script("<?php echo count(array_merge([1,2],[3]));");
        assert_eq!(out, b"3");
    }
}

#[test]
fn end_to_end_ip2long_long2ip_builtin() {
    // ip2long/long2ip live in basic_functions.c itself (round 7).
    unsafe {
        let out = run_script("<?php echo ip2long('127.0.0.1');");
        assert_eq!(out, b"2130706433");
        let out = run_script("<?php echo long2ip(2130706433);");
        assert_eq!(out, b"127.0.0.1");
    }
}

#[test]
fn end_to_end_string_builtins() {
    // Round 7: string.c builtins, now callable via ext_functions.
    unsafe {
        let out = run_script("<?php echo strlen('hello');");
        assert_eq!(out, b"5");
        let out = run_script("<?php echo strtoupper('hello');");
        assert_eq!(out, b"HELLO");
        let out = run_script("<?php echo strtolower('HeLLo');");
        assert_eq!(out, b"hello");
        let out = run_script("<?php echo substr('hello world', 6);");
        assert_eq!(out, b"world");
        let out = run_script("<?php echo strpos('hello', 'll');");
        assert_eq!(out, b"2");
        let out = run_script("<?php echo trim('  x  ');");
        assert_eq!(out, b"x");
        let out = run_script("<?php echo str_repeat('ab', 3);");
        assert_eq!(out, b"ababab");
        let out = run_script("<?php echo implode(',', ['a','b']);");
        assert_eq!(out, b"a,b");
        let out = run_script("<?php echo count(explode(',', 'a,b,c'));");
        assert_eq!(out, b"3");
        let out = run_script("<?php echo strrev('abc');");
        assert_eq!(out, b"cba");
    }
}

#[test]
fn end_to_end_addslashes_sse42_path() {
    // Exercises php_addslashes through php_addslashes_ptr, set by
    // zm_startup_string_intrin (CPUID SSE4.2 check in request_startup).
    unsafe {
        let out = run_script("<?php echo addslashes(\"a'b\\\"c\\\\d\");");
        assert_eq!(out, b"a\\'b\\\"c\\\\d");
    }
}

#[test]
fn end_to_end_file_put_get_contents() {
    // Round 7: file.c + streams.c + plain_wrapper.c. file_put_contents
    // writes through _php_stream_open_wrapper_ex -> the plain-file
    // wrapper; file_get_contents reads it back. Distinct fixed paths
    // per test so tests stay independent under parallel runs.
    unsafe {
        let out = run_script(
            "<?php $f = '/tmp/php-c2rust-e2e-put.txt'; \
             $n = file_put_contents($f, 'hello streams'); echo $n, \"\\n\"; \
             echo file_get_contents($f), \"\\n\"; unlink($f); echo \"done\\n\";",
        );
        assert_eq!(out, b"13\nhello streams\ndone\n");
    }
}

#[test]
fn end_to_end_fopen_fwrite_fgets() {
    // Round 7: fopen/fwrite/fgets/fclose through the plain-file
    // wrapper (php_stream_stdio_ops).
    unsafe {
        let out = run_script(
            "<?php $f = '/tmp/php-c2rust-e2e-fopen.txt'; \
             $h = fopen($f, 'w'); fwrite($h, \"line1\\nline2\\n\"); fclose($h); \
             $h = fopen($f, 'r'); echo fgets($h); echo fgets($h); fclose($h); \
             unlink($f);",
        );
        assert_eq!(out, b"line1\nline2\n");
    }
}

#[test]
fn end_to_end_php_memory_wrapper() {
    // Round 8: php://memory through _php_stream_memory_open
    // (main/streams/memory.c). Expected output verified against the
    // C oracle (~/workspace/php-src/sapi/cli/php).
    unsafe {
        let out = run_script(
            "<?php $h = fopen('php://memory', 'r+'); \
             fwrite($h, 'hello'); rewind($h); echo fread($h, 5), \"\\n\"; fclose($h);",
        );
        assert_eq!(out, b"hello\n");
    }
}

#[test]
fn end_to_end_php_temp_wrapper() {
    // Round 8: php://temp through _php_stream_temp_open
    // (main/streams/memory.c). Same oracle check as php://memory.
    unsafe {
        let out = run_script(
            "<?php $t = fopen('php://temp', 'r+'); \
             fwrite($t, 'world'); rewind($t); echo fgets($t), \"\\n\"; fclose($t);",
        );
        assert_eq!(out, b"world\n");
    }
}

#[test]
fn end_to_end_ctype_functions() {
    // Round-8 stretch: ctype_* through ext/ctype/ctype.c. Expected
    // output verified against the C oracle.
    unsafe {
        let out = run_script(
            "<?php var_dump(ctype_digit('123'), ctype_alpha('abc'), \
             ctype_upper('ABC'), ctype_digit('12a'));",
        );
        assert_eq!(
            out,
            b"bool(true)\nbool(true)\nbool(true)\nbool(false)\n"
        );
    }
}

#[test]
fn end_to_end_json_encode_decode() {
    // Round-8 stretch: json_encode through ext/json/json_encoder.c,
    // json_decode through ext/json/json_parser.tab.c +
    // json_scanner.c. Expected output verified against the C oracle.
    // (The JSON_* constants and the JsonSerializable / JsonException
    // classes landed in round 9 via zm_startup_json; see the test
    // below.)
    unsafe {
        let out = run_script(
            "<?php echo json_encode(['a' => 1]), \"\\n\"; \
             var_dump(json_decode('{\"a\":1}', true));",
        );
        assert_eq!(
            out,
            b"{\"a\":1}\narray(1) {\n  [\"a\"]=>\n  int(1)\n}\n"
        );
    }
}

#[test]
fn end_to_end_json_minit_classes_constants() {
    // Round 9: the json MINIT (zm_startup_json) — JsonSerializable /
    // JsonException classes and the JSON_* constants. Expected output
    // verified against the C oracle.
    unsafe {
        let out = run_script(
            "<?php echo json_encode(['a' => 1], JSON_PRETTY_PRINT), \"\\n\"; \
             echo JSON_PRETTY_PRINT, \"\\n\"; \
             class C implements JsonSerializable { public function jsonSerialize(): mixed { return ['x' => 1]; } } \
             echo json_encode(new C), \"\\n\"; \
             try { json_decode('{bad', false, 512, JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo get_class($e), ':', $e->getMessage(), \"\\n\"; }",
        );
        assert_eq!(
            out,
            b"{\n    \"a\": 1\n}\n128\n{\"x\":1}\nJsonException:Syntax error\n"
        );
    }
}

#[test]
fn end_to_end_output_buffering() {
    // Round 9: output buffering (main/output.c) — ob_start /
    // ob_get_contents / ob_end_clean / ob_get_level / ob_get_length /
    // ob_end_flush / ob_get_clean. The echo inside an active buffer
    // goes into the buffer (so `echo ob_get_length()` appends to it
    // before ob_end_flush). Expected output verified against the C
    // oracle. The harness routes zend_write through
    // php_output_write with sapi_module.ub_write as the capture.
    unsafe {
        let out = run_script(
            "<?php ob_start(); echo 'hello'; $c = ob_get_contents(); echo \"|$c|\"; ob_end_clean(); echo 'after', \"\\n\"; \
             echo ob_get_level(), \"\\n\"; \
             ob_start(); echo 'x'; echo ob_get_length(), \"\\n\"; ob_end_flush(); echo \"\\n\"; \
             ob_start(); echo 'a'; echo 'b'; $s = ob_get_clean(); echo \"got:$s\\n\"; echo ob_get_level(), \"\\n\";",
        );
        assert_eq!(out, b"after\n0\nx1\n\ngot:ab\n0\n");
    }
}

#[test]
fn end_to_end_tcp_loopback_socket() {
    // Round-8 stretch: loopback TCP through stream_socket_server /
    // stream_socket_client / stream_socket_accept
    // (ext/standard/streamsfuncs.c) over the generic socket factory
    // (main/streams/xp_socket.c) and the network layer
    // (main/network.c). The server binds port 0 (ephemeral) and the
    // client connects to the reported address. Expected output
    // verified against the C oracle. NOTE: the client must write a
    // trailing newline — fgets() on the accepted connection blocks
    // until one (or EOF).
    unsafe {
        let out = run_script(
            "<?php $server = stream_socket_server('tcp://127.0.0.1:0', $errno, $errstr); \
             $name = stream_socket_get_name($server, false); \
             $client = stream_socket_client($name); \
             $conn = stream_socket_accept($server, 5); \
             fwrite($client, \"ping\\n\"); echo fgets($conn); \
             fclose($client); fclose($conn); fclose($server);",
        );
        assert_eq!(out, b"ping\n");
    }
}

#[test]
fn end_to_end_mkdir_rename_unlink_rmdir() {
    // Round 7: mkdir/rename/unlink/rmdir go through
    // php_stream_locate_url_wrapper + the plain wrapper's ops
    // (_php_stream_mkdir/_rmdir in streams.c, wops->rename/unlink).
    unsafe {
        let out = run_script(
            "<?php $d = '/tmp/php-c2rust-e2e-dir'; $f = $d . '/a.txt'; \
             mkdir($d); file_put_contents($f, 'x'); \
             rename($f, $d . '/b.txt'); echo file_get_contents($d . '/b.txt'), \"\\n\"; \
             unlink($d . '/b.txt'); rmdir($d); echo \"done\\n\";",
        );
        assert_eq!(out, b"x\ndone\n");
    }
}

#[test]
fn end_to_end_var_dump_scalars() {
    // Round 8 headline: var_dump() is an ext/standard/var.c function,
    // now callable via the registered ext_functions table.
    unsafe {
        let out = run_script("<?php var_dump(42); var_dump(\"hi\"); var_dump(1.5); var_dump(true); var_dump(null);");
        assert_eq!(out, b"int(42)\nstring(2) \"hi\"\nfloat(1.5)\nbool(true)\nNULL\n");
    }
}

#[test]
fn end_to_end_var_dump_array() {
    unsafe {
        let out = run_script("<?php var_dump([1, \"two\"]);");
        assert_eq!(out, b"array(2) {\n  [0]=>\n  int(1)\n  [1]=>\n  string(3) \"two\"\n}\n");
    }
}

#[test]
fn end_to_end_var_export_serialize_unserialize() {
    // Round 8: var_export/serialize/unserialize/debug_zval_dump from
    // the same TU (var.c).
    unsafe {
        let out = run_script(
            "<?php var_export(42); echo \"\\n\"; var_export([1, \"two\"]); echo \"\\n\"; \
             echo serialize([1, \"two\"]), \"\\n\"; \
             var_dump(unserialize(\"a:2:{i:0;i:1;i:1;s:3:\\\"two\\\";}\")); \
             debug_zval_dump(42); echo memory_get_usage() > 0 ? \"usage-ok\\n\" : \"usage-bad\\n\";",
        );
        assert_eq!(
            out,
            b"42\narray (\n  0 => 1,\n  1 => 'two',\n)\na:2:{i:0;i:1;i:1;s:3:\"two\";}\narray(2) {\n  [0]=>\n  int(1)\n  [1]=>\n  string(3) \"two\"\n}\nint(42)\nusage-ok\n"
        );
    }
}

#[test]
fn end_to_end_scandir_glob() {
    // Round 8: scandir/glob from ext/standard/dir.c. @mkdir guards
    // against a stale directory from an earlier aborted run.
    unsafe {
        let out = run_script(
            "<?php $d = '/tmp/php-c2rust-e2e-scandir'; @mkdir($d); @mkdir($d . '/a'); @mkdir($d . '/b'); \
             var_dump(scandir($d)); var_dump(glob($d . '/*')); \
             rmdir($d . '/a'); rmdir($d . '/b'); rmdir($d);",
        );
        assert_eq!(
            out,
            b"array(4) {\n  [0]=>\n  string(1) \".\"\n  [1]=>\n  string(2) \"..\"\n  [2]=>\n  string(1) \"a\"\n  [3]=>\n  string(1) \"b\"\n}\narray(2) {\n  [0]=>\n  string(29) \"/tmp/php-c2rust-e2e-scandir/a\"\n  [1]=>\n  string(29) \"/tmp/php-c2rust-e2e-scandir/b\"\n}\n"
        );
    }
}

#[test]
fn end_to_end_opendir_readdir() {
    // Round 8: opendir/readdir/closedir from dir.c. readdir order is
    // filesystem order (not sorted), so the names are sorted in PHP.
    unsafe {
        let out = run_script(
            "<?php $d = '/tmp/php-c2rust-e2e-opendir'; @mkdir($d); @mkdir($d . '/a'); @mkdir($d . '/b'); \
             $h = opendir($d); $names = []; while (($e = readdir($h)) !== false) { $names[] = $e; } \
             closedir($h); sort($names); echo implode(',', $names), \"\\n\"; \
             rmdir($d . '/a'); rmdir($d . '/b'); rmdir($d); echo strlen(getcwd()) > 0 ? \"cwd-ok\\n\" : \"cwd-bad\\n\";",
        );
        assert_eq!(out, b".,..,a,b\ncwd-ok\n");
    }
}


#[test]
fn end_to_end_math_basic() {
    // Round 8: abs/ceil/floor/round from ext/standard/math.c.
    unsafe {
        let out = run_script("<?php echo abs(-5), \"\\n\"; echo ceil(1.2), \"\\n\"; echo floor(1.8), \"\\n\"; echo round(2.5), \"\\n\"; echo round(2.567, 2), \"\\n\";");
        assert_eq!(out, b"5\n2\n1\n3\n2.57\n");
    }
}

#[test]
fn end_to_end_math_trig_log() {
    // Round 8: trig/log/exp/pow/sqrt from math.c — these call the
    // real libm functions (gen-shim must NOT stub them; see the
    // round-8 LIBC audit in NOTES.md).
    unsafe {
        let out = run_script("<?php echo sin(0), \"\\n\"; echo cos(0), \"\\n\"; echo pow(2, 10), \"\\n\"; echo sqrt(16), \"\\n\"; echo log(100), \"\\n\"; echo log10(100), \"\\n\"; echo exp(0), \"\\n\";");
        assert_eq!(out, b"0\n1\n1024\n4\n4.6051701859881\n2\n1\n");
    }
}

#[test]
fn end_to_end_math_base_convert() {
    // Round 8: base conversion + number_format + intdiv + fmod.
    unsafe {
        let out = run_script("<?php echo bindec(\"101\"), \"\\n\"; echo hexdec(\"ff\"), \"\\n\"; echo dechex(255), \"\\n\"; echo base_convert(\"ff\", 16, 10), \"\\n\"; echo number_format(1234.567, 2), \"\\n\"; echo intdiv(7, 2), \"\\n\"; echo fmod(5.5, 2), \"\\n\";");
        assert_eq!(out, b"5\n255\nff\n255\n1,234.57\n3\n1.5\n");
    }
}

#[test]
fn end_to_end_math_is_finite_nan_inf() {
    // Round 8: is_finite/is_nan/is_infinite from math.c.
    unsafe {
        let out = run_script("<?php var_dump(is_finite(1.0), is_nan(NAN), is_infinite(INF));");
        assert_eq!(out, b"bool(true)\nbool(true)\nbool(true)\n");
    }
}

#[test]
fn end_to_end_sort_rsort() {
    // Round 8: sort()/rsort() via the translated Zend/zend_sort.c.
    // Until this module landed, sort() aborted on the gen-shim
    // `zend_sort` stub (found by end_to_end_opendir_readdir).
    unsafe {
        let out = run_script("<?php $a = [3, 1, 2]; sort($a); echo implode(\",\", $a), \"\\n\"; rsort($a); echo implode(\",\", $a), \"\\n\";");
        assert_eq!(out, b"1,2,3\n3,2,1\n");
    }
}

#[test]
fn end_to_end_date_gmdate() {
    // Round 9: date()/gmdate() via ext/date/php_date.c. Fixed
    // timestamps + UTC so the result is deterministic; verified
    // against the C oracle (sapi/cli/php) before asserting.
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); echo gmdate('Y-m-d H:i:s', 0), \"\\n\"; echo date('Y-m-d H:i:s', 1234567890), \"\\n\";");
        assert_eq!(out, b"1970-01-01 00:00:00\n2009-02-13 23:31:30\n");
    }
}

#[test]
fn end_to_end_date_strtotime_mktime() {
    // Round 9: strtotime()/mktime() — the re2c scanner in
    // ext/date/lib/parse_date.c, split into scan_a/scan_b + core
    // because the single 23,833-line scan() DFA OOMs c2rust.
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); echo strtotime('2020-01-02 03:04:05'), \"\\n\"; echo mktime(3, 4, 5, 1, 2, 2020), \"\\n\";");
        assert_eq!(out, b"1577934245\n1577934245\n");
    }
}

#[test]
fn end_to_end_date_strtotime_relative() {
    // Round 9: relative date parsing through the split DFA
    // ('next Thursday' from a fixed base timestamp).
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); echo date('Y-m-d', strtotime('next Thursday', 1234567890)), \"\\n\";");
        assert_eq!(out, b"2009-02-19\n");
    }
}

#[test]
fn end_to_end_date_datetime_classes() {
    // Round 9: DateTime/DateTimeZone via date_register_classes()
    // (php_date_arginfo.h) + date_create().
    unsafe {
        let out = run_script("<?php echo date_create('2020-01-02 03:04:05', new DateTimeZone('UTC'))->format('Y-m-d H:i:s'), \"\\n\"; echo (new DateTime('@1234567890'))->format('Y-m-d H:i:s'), \"\\n\";");
        assert_eq!(out, b"2020-01-02 03:04:05\n2009-02-13 23:31:30\n");
    }
}

#[test]
fn end_to_end_date_timezone_db() {
    // Round 9: the compiled-in tz database (parse_tz.c, 19.8 MB
    // static table) — New York offset in January is -05:00.
    unsafe {
        let out = run_script("<?php echo (new DateTime('2020-01-02', new DateTimeZone('America/New_York')))->format('P'), \"\\n\";");
        assert_eq!(out, b"-05:00\n");
    }
}

#[test]
fn end_to_end_date_idate_checkdate_constants() {
    // Round 9: idate()/checkdate() + the DATE_ATOM constant from
    // register_php_date_symbols().
    unsafe {
        let out = run_script("<?php echo idate('Y', 1234567890), \"\\n\"; echo checkdate(2, 29, 2020) ? '1' : '0', checkdate(2, 29, 2021) ? '1' : '0', \"\\n\"; echo DATE_ATOM, \"\\n\";");
        assert_eq!(out, b"2009\n10\nY-m-d\\TH:i:sP\n");
    }
}

#[test]
fn end_to_end_date_interval_time() {
    // Round 9: DateInterval + time() sanity (only the lower bound
    // is asserted — the exact second is not deterministic).
    unsafe {
        let out = run_script("<?php echo (new DateInterval('P1DT2H'))->format('%d days %h hours'), \"\\n\"; echo time() > 1700000000 ? 'ok' : 'bad', \"\\n\";");
        assert_eq!(out, b"1 days 2 hours\nok\n");
    }
}

// ---------------------------------------------------------------------------
// Round 10: optimizer e2e — every script above already runs through
// `zend_optimize_script` (level -1, OPcache default) via `run_script`,
// but these tests target specific optimizer passes. Expected outputs
// were verified against the C oracle with opcache on:
// `php -d opcache.enable_cli=1 -d opcache.optimization_level=-1`.
// ---------------------------------------------------------------------------

#[test]
fn optimizer_constant_folding() {
    // pass1 (`zend_optimizer_eval_const_expr`): ADD/MUL of two
    // constants folds to one literal before execution.
    unsafe {
        let out = run_script("<?php echo 1 + 2; echo 2 * 3 + 4;");
        assert_eq!(out, b"310");
    }
}

#[test]
fn optimizer_strlen_const() {
    // pass1 folds a known function on a constant argument
    // (func_info table from `zend_func_info_startup`).
    unsafe {
        let out = run_script("<?php echo strlen(\"abc\");");
        assert_eq!(out, b"3");
    }
}

#[test]
fn optimizer_dead_branch() {
    // pass1 removes the `if (false)` branch entirely.
    unsafe {
        let out = run_script("<?php if (false) { echo \"no\"; } echo \"yes\";");
        assert_eq!(out, b"yes");
    }
}

#[test]
fn optimizer_if_true_elimination() {
    // pass1 turns `if (true)` into a straight-line jump.
    unsafe {
        let out = run_script("<?php if (true) { echo \"a\"; } else { echo \"b\"; } echo \"c\";");
        assert_eq!(out, b"ac");
    }
}

#[test]
fn optimizer_while_false() {
    // pass1 removes a loop whose condition is constant false.
    unsafe {
        let out = run_script("<?php while (false) { echo \"x\"; } echo \"done\";");
        assert_eq!(out, b"done");
    }
}

#[test]
fn optimizer_ssa_variable_flow() {
    // DFA/SSA renaming + DCE must not break a plain variable flow.
    unsafe {
        let out = run_script("<?php $a = 5; $b = $a + 1; echo $b;");
        assert_eq!(out, b"6");
    }
}

#[test]
fn optimizer_loop_induction() {
    // DFA/SCCP over a loop with an induction variable.
    unsafe {
        let out = run_script("<?php $s = 0; for ($i = 0; $i < 3; $i++) { $s += $i; } echo $s;");
        assert_eq!(out, b"3");
    }
}

#[test]
fn optimizer_function_call_graph() {
    // At level -1 both PASS_6 and PASS_7 are set, so
    // `zend_optimize_script` takes the call-graph path
    // (`zend_build_call_graph` + `zend_analyze_call_graph`) over
    // the script's op_arrays before running the DFA/SCCP passes.
    unsafe {
        let out = run_script("<?php function f($x) { return $x * 2; } echo f(21);");
        assert_eq!(out, b"42");
    }
}

/// Minimal fake HTTP server for the http-wrapper e2e test: one
/// connection, reads the request headers, replies `hello-http\n`.
/// Returns the ephemeral port.
fn spawn_fake_http_server() -> u16 {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            let mut req = Vec::new();
            loop {
                match stream.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        req.extend_from_slice(&buf[..n]);
                        if req.windows(4).any(|w| w == b"\r\n\r\n") {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            let _ = stream.write_all(
                b"HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 11\r\nConnection: close\r\n\r\nhello-http\n",
            );
            let _ = stream.flush();
        }
    });
    port
}

/// Minimal fake FTP server for the ftp-wrapper e2e test: anonymous
/// login, EPSV (the C wrapper tries EPSV first, then PASV), RETR.
/// Returns the ephemeral control port.
fn spawn_fake_ftp_server() -> u16 {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let Ok((mut ctrl, _)) = listener.accept() else {
            return;
        };
        let mut reader = BufReader::new(ctrl.try_clone().unwrap());
        let mut line = String::new();
        let _ = ctrl.write_all(b"220 Fake FTP ready\r\n");
        let _ = ctrl.flush();
        // Data listener up front: the wrapper connects the data
        // channel right after EPSV/PASV, before RETR; the connection
        // just sits in the backlog until the RETR branch accepts it.
        let data_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let data_port = data_listener.local_addr().unwrap().port();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let cmd = line.trim_end();
            if cmd.starts_with("USER") {
                let _ = ctrl.write_all(b"331 Password required\r\n");
            } else if cmd.starts_with("PASS") {
                let _ = ctrl.write_all(b"230 Logged in\r\n");
            } else if cmd.starts_with("TYPE") {
                let _ = ctrl.write_all(b"200 Type set\r\n");
            } else if cmd == "EPSV" {
                let _ = ctrl.write_all(
                    format!("229 Entering Extended Passive Mode (|||{data_port}|)\r\n")
                        .as_bytes(),
                );
            } else if cmd == "PASV" {
                let _ = ctrl.write_all(
                    format!(
                        "227 Entering Passive Mode (127,0,0,1,{},{})\r\n",
                        data_port / 256,
                        data_port % 256
                    )
                    .as_bytes(),
                );
            } else if cmd.starts_with("RETR") {
                let _ = ctrl.write_all(b"150 Opening data connection\r\n");
                let _ = ctrl.flush();
                if let Ok((mut data, _)) = data_listener.accept() {
                    let _ = data.write_all(b"hello-ftp\n");
                    let _ = data.flush();
                }
                let _ = ctrl.write_all(b"226 Transfer complete\r\n");
            } else if cmd == "QUIT" {
                let _ = ctrl.write_all(b"221 Bye\r\n");
                break;
            } else {
                let _ = ctrl.write_all(b"200 OK\r\n");
            }
            let _ = ctrl.flush();
        }
    });
    port
}

#[test]
fn end_to_end_http_fopen_wrapper() {
    // Round 11: file_get_contents('http://...') through the
    // translated http wrapper (ext/standard/http_fopen_wrapper.c)
    // over the tcp transport (main/streams/transports.c +
    // xp_socket.c). The fake server replies a fixed 11-byte body;
    // the C oracle returns the same body (verified with the same
    // server shape against ~/workspace/php-src/sapi/cli/php).
    // The 5s context timeout bounds any failure: FG
    // (default_socket_timeout) is 0 in the harness, so without it
    // a broken connect could hang.
    unsafe {
        let port = spawn_fake_http_server();
        let code = format!(
            "<?php $ctx = stream_context_create(['http' => ['timeout' => 5]]); \
             echo file_get_contents('http://127.0.0.1:{port}/hello', false, $ctx);"
        );
        let out = run_script(&code);
        assert_eq!(out, b"hello-http\n");
    }
}

#[test]
fn end_to_end_ftp_fopen_wrapper() {
    // Round 11: file_get_contents('ftp://...') through the
    // translated ftp wrapper (ext/standard/ftp_fopen_wrapper.c):
    // anonymous login, EPSV data channel, RETR. Same oracle check
    // as the http test above.
    unsafe {
        let port = spawn_fake_ftp_server();
        let code = format!(
            "<?php $ctx = stream_context_create(['ftp' => ['timeout' => 5]]); \
             echo file_get_contents('ftp://127.0.0.1:{port}/hello.txt', false, $ctx);"
        );
        let out = run_script(&code);
        assert_eq!(out, b"hello-ftp\n");
    }
}

#[test]
fn end_to_end_md5_sha1_crc32() {
    // Round 11: md5/sha1/crc32 from ext/standard/md5.c, sha1.c,
    // crc32.c (+ crc32_x86.c SIMD dispatch, which is a scalar
    // fallback in the translation — identical results, no PCLMUL
    // acceleration). Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php).
    unsafe {
        let out = run_script("<?php echo md5(\"abc\"), \"\\n\"; echo sha1(\"abc\"), \"\\n\"; echo crc32(\"abc\"), \"\\n\"; echo md5(\"\"), \"\\n\"; echo sha1(\"\"), \"\\n\"; echo crc32(\"\"), \"\\n\"; echo strlen(md5(\"abc\", true)), \"\\n\"; echo bin2hex(md5(\"abc\", true)), \"\\n\"; echo crc32(\"The quick brown fox jumps over the lazy dog\"), \"\\n\";");
        assert_eq!(
            out,
            b"900150983cd24fb0d6963f7d28e17f72\na9993e364706816aba3e25717850c26c9cd0d89d\n891568578\nd41d8cd98f00b204e9800998ecf8427e\nda39a3ee5e6b4b0d3255bfef95601890afd80709\n0\n16\n900150983cd24fb0d6963f7d28e17f72\n1095738169\n"
        );
    }
}

#[test]
fn end_to_end_url_base64_pack_versioning() {
    // Round 11: url.c (urlencode/rawurlencode/parse_url),
    // base64.c, pack.c, versioning.c. Expected values from the C
    // oracle. parse_url returns an array; echo its components.
    unsafe {
        let out = run_script("<?php echo urlencode(\"a b&c\"), \"\\n\"; echo rawurlencode(\"a b&c\"), \"\\n\"; echo urldecode(\"a+b%26c\"), \"\\n\"; echo base64_encode(\"hello\"), \"\\n\"; echo base64_decode(\"aGVsbG8=\"), \"\\n\"; echo pack(\"H*\", \"616263\"), \"\\n\"; echo pack(\"N\", 305419896), \"\\n\"; echo version_compare(\"8.5.0\", \"8.4.0\"), \"\\n\"; $u = parse_url(\"http://user:pass@host.com:8080/p?q=1#f\"); echo $u[\"scheme\"], \"\\n\"; echo $u[\"host\"], \"\\n\"; echo $u[\"port\"], \"\\n\"; echo $u[\"path\"], \"\\n\"; echo $u[\"query\"], \"\\n\"; echo $u[\"fragment\"], \"\\n\";");
        assert_eq!(
            out,
            b"a+b%26c\na%20b%26c\na b&c\naGVsbG8=\nhello\nabc\n\x12\x34\x56\x78\n1\nhttp\nhost.com\n8080\n/p\nq=1\nf\n"
        );
    }
}

#[test]
fn end_to_end_uniqid_microtime_getrusage() {
    // Round 11: uniqid.c, microtime.c (microtime, getrusage,
    // gettimeofday via microtime.c). Expected shapes/values from
    // the C oracle; uniqid/microtime values are inherently
    // time-varying, so assert structure, not exact values.
    unsafe {
        let out = run_script("<?php $u = uniqid(); echo strlen($u), \"\\n\"; $u2 = uniqid(\"pre_\", true); echo substr($u2, 0, 4), \" \", strlen($u2), \"\\n\"; $t = microtime(true); echo is_float($t) && $t > 0 ? \"float-ok\\n\" : \"float-bad\\n\"; $m = microtime(); $p = explode(\" \", $m); $ok = count($p) === 2 && is_numeric($p[0]) && is_numeric($p[1]) && $p[0] >= 0 && $p[0] < 1; echo $ok ? \"str-ok\\n\" : \"str-bad\\n\"; $r = getrusage(); echo isset($r[\"ru_utime.tv_sec\"]) && isset($r[\"ru_maxrss\"]) ? \"rusage-ok\\n\" : \"rusage-bad\\n\"; echo version_compare(\"1.0\", \"1.0.0\"), version_compare(\"1.0-beta\", \"1.0\"), version_compare(\"8.5.14-dev\", \"8.5.13\"), \"\\n\";");
        assert_eq!(out, b"13\npre_ 27\nfloat-ok\nstr-ok\nrusage-ok\n-1-11\n");
    }
}

#[test]
fn end_to_end_crypt_all_salts() {
    // Round 11 (step 4): crypt() from ext/standard/crypt.c +
    // crypt_sha256.c / crypt_sha512.c / php_crypt_r.c /
    // crypt_blowfish.c / crypt_freesec.c. All five salt types,
    // expected values byte-for-byte from the C oracle
    // (/tmp/crypt_oracle.php). The Blowfish/SHA hashes are
    // deterministic for a fixed salt; DES too.
    // (The CRYPT_BLOWFISH / CRYPT_SHA256 / CRYPT_SHA512 /
    // CRYPT_EXT_DES constants are NOT asserted here: they are
    // registered by the standard extension's full MINIT, which
    // the harness does not run — the C oracle prints 1111 for
    // them, and the harness prints nothing for the undefined
    // constants. That is a harness MINIT gap, not a crypt gap.)
    unsafe {
        let out = run_script("<?php echo crypt(\"rasmuslerdorf\", '$2y$10$usesomesillystringforsalt$'), \"\\n\"; echo crypt(\"hello\", '$6$rounds=5000$saltstring$'), \"\\n\"; echo crypt(\"hello\", '$5$saltstring$'), \"\\n\"; echo crypt(\"hello\", \"ab\"), \"\\n\"; echo crypt(\"hello\", \"_J9..rasm\"), \"\\n\";");
        assert_eq!(
            out,
            b"$2y$10$usesomesillystringforeqLFqxxK4dcfWQAiMrJd.1JLzAd4yJVG\n$6$rounds=5000$saltstring$FAGYDyoYriJZZozrqxKlj3e8sB/i7oiBKr0IsSILeeFjOstTzTN7VBrJXtFNTHuRzUnhy.z43X6Jd3KbHZ.me/\n$5$saltstring$4mLzDd7PmpYGnmV6HHYAR6tJydOUyhkrRSQDy8q2eK8\nabl0JrMf6tlhw\n_J9..rasmG1gANnusqQA\n"
        );
    }
}

#[test]
fn end_to_end_ini_defaults() {
    // Round 12: the real ini system is wired in request_startup
    // (zend_ini_startup + core/Zend/file tables), so the five
    // values land on their C defaults with no hand-set mirrors.
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php -r 'echo ini_get(...)'):
    // 14|-1|1|0|60. NOTE: allow_url_include's C default is "0" —
    // the round-11 note said "1" for both, which was wrong; the
    // harness had been hand-setting it to true. The log(100) /
    // var_dump(1.5) lines prove precision / serialize_precision
    // behaviourally, not just via ini_get.
    unsafe {
        let out = run_script("<?php echo ini_get('precision'), '|', ini_get('serialize_precision'), '|', ini_get('allow_url_fopen'), '|', ini_get('allow_url_include'), '|', ini_get('default_socket_timeout'), \"\\n\"; echo log(100), \"\\n\"; var_dump(1.5);");
        assert_eq!(out, b"14|-1|1|0|60\n4.6051701859881\nfloat(1.5)\n");
    }
}

#[test]
fn end_to_end_password_hash_verify() {
    // Round 12: password.c (password_hash/verify/needs_rehash/
    // get_info/algos; crypt + random_bytes landed in round 11).
    // The bcrypt hash is salted randomly, so assert structure and
    // verify round-trips, not exact values — same approach as the
    // uniqid test. Expected shapes from the C oracle
    // (~/workspace/php-src/sapi/cli/php): default cost is 12 in
    // PHP 8.5 (not 10), hash is 60 chars starting "$2y$12$",
    // password_algos() is ["2y"] (argon2 is compiled out of this
    // build), PASSWORD_BCRYPT == PASSWORD_DEFAULT == "2y". The
    // "salt" option is ignored with a Warning since PHP 8.0, so
    // no fixed-salt determinism is possible.
    unsafe {
        let out = run_script("<?php $h = password_hash(\"hello\", PASSWORD_BCRYPT); echo substr($h, 0, 7), \"\\n\"; echo strlen($h), \"\\n\"; echo password_verify(\"hello\", $h) ? \"v-ok\\n\" : \"v-bad\\n\"; echo password_verify(\"wrong\", $h) ? \"v-bad\\n\" : \"v-ok\\n\"; $i = password_get_info($h); echo $i[\"algo\"], \" \", $i[\"algoName\"], \" \", $i[\"options\"][\"cost\"], \"\\n\"; echo password_needs_rehash($h, PASSWORD_BCRYPT) ? \"rehash\\n\" : \"no-rehash\\n\"; echo password_needs_rehash($h, PASSWORD_BCRYPT, [\"cost\" => 10]) ? \"rehash\\n\" : \"no-rehash\\n\"; echo implode(\",\", password_algos()), \"\\n\"; echo PASSWORD_BCRYPT, \" \", PASSWORD_DEFAULT, \"\\n\";");
        assert_eq!(
            out,
            b"$2y$12$\n60\nv-ok\nv-ok\n2y bcrypt 12\nno-rehash\nrehash\n2y\n2y 2y\n"
        );
    }
}

#[test]
fn end_to_end_exec_system_shell() {
    // Round 12: exec.c (exec/system/passthru/shell_exec/
    // escapeshellcmd/escapeshellarg). Expected values from the C
    // oracle (~/workspace/php-src/sapi/cli/php). system() and
    // passthru() write straight to the captured output; exec()
    // fills the $output array + $result code.
    unsafe {
        let out = run_script("<?php exec(\"echo hello\", $o, $r); echo implode(\",\", $o), \" \", $r, \"\\n\"; echo shell_exec(\"echo hi\"); system(\"echo sys\"); passthru(\"echo pt\"); echo escapeshellarg(\"a'b\"), \"\\n\"; echo escapeshellcmd(\"a;b|c\"), \"\\n\";");
        assert_eq!(
            out,
            b"hello 0\nhi\nsys\npt\n'a'\\''b'\na\\;b\\|c\n"
        );
    }
}

#[test]
fn end_to_end_proc_open_cat_terminate() {
    // Round 12: proc_open.c (proc_open/close/terminate/get_status).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php): `cat` echoes stdin to
    // stdout, exits on stdin EOF (running=false, close returns 0);
    // `sleep 30` is running with a live pid, SIGTERM via
    // proc_terminate stops it (signaled=1, termsig=15) and
    // proc_close then returns -1.
    // Round 13 fix: the first status check used to read
    // proc_get_status immediately after closing cat's stdin —
    // a race: under full-suite parallel load cat sometimes had
    // not exited yet and the test read "running" instead of
    // "stopped" (flaked once in the round-13 full run, 5/5
    // alone). Poll up to 200ms for the exit instead; the
    // intent (cat exits on stdin EOF) is unchanged.
    unsafe {
        let out = run_script("<?php $d = [[\"pipe\", \"r\"], [\"pipe\", \"w\"], [\"pipe\", \"w\"]]; $p = proc_open(\"cat\", $d, $pipes); fwrite($pipes[0], \"hello-proc\\n\"); fclose($pipes[0]); echo stream_get_contents($pipes[1]); fclose($pipes[1]); fclose($pipes[2]); $t = 0; while ($t < 20 && proc_get_status($p)[\"running\"]) { usleep(10000); $t++; } $s = proc_get_status($p); echo $s[\"running\"] ? \"running\\n\" : \"stopped\\n\"; echo proc_close($p), \"\\n\"; $p2 = proc_open(\"sleep 30\", $d, $pipes2); $s2 = proc_get_status($p2); echo $s2[\"running\"] ? \"running\\n\" : \"stopped\\n\"; echo $s2[\"pid\"] > 0 ? \"pid-ok\\n\" : \"pid-bad\\n\"; proc_terminate($p2); usleep(200000); $s2 = proc_get_status($p2); echo $s2[\"running\"] ? \"running\\n\" : \"stopped\\n\"; echo \"signaled: \", $s2[\"signaled\"] ? \"1\\n\" : \"0\\n\"; echo \"termsig: \", $s2[\"termsig\"], \"\\n\"; echo proc_close($p2), \"\\n\";");
        assert_eq!(
            out,
            b"hello-proc\nstopped\n0\nrunning\npid-ok\nstopped\nsignaled: 1\ntermsig: 15\n-1\n"
        );
    }
}

#[test]
fn end_to_end_dns_localhost() {
    // Round 12: dns.c (gethostname/gethostbyname/gethostbyaddr/
    // gethostbynamel/dns_check_record/dns_get_record/dns_get_mx).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php). The resolver in this
    // sandbox answers localhost A queries, but the ip/ttl it
    // returns are resolver-dependent, so the test asserts the
    // stable projections (count/host/type/class + ip validity)
    // rather than the literal ip/ttl.
    unsafe {
        let out = run_script("<?php echo strlen(gethostname()) > 0 ? \"host-ok\\n\" : \"host-bad\\n\"; echo gethostbyname(\"localhost\"), \"\\n\"; echo gethostbyaddr(\"127.0.0.1\"), \"\\n\"; $l = gethostbynamel(\"localhost\"); echo count($l), \" \", $l[0], \"\\n\"; echo dns_check_record(\"localhost\", \"A\") ? \"check-ok\\n\" : \"check-no\\n\"; $r = dns_get_record(\"localhost\", DNS_A); echo count($r), \" \", $r[0][\"host\"], \" \", $r[0][\"type\"], \" \", $r[0][\"class\"], \" \"; $ip = explode(\".\", $r[0][\"ip\"]); $ok = count($ip) === 4; foreach ($ip as $p) { if (!is_numeric($p) || $p < 0 || $p > 255) $ok = false; } echo $ok ? \"ip-ok\\n\" : \"ip-bad\\n\"; echo dns_get_mx(\"localhost\", $mx) ? \"mx-yes\\n\" : \"mx-no\\n\"; echo count($mx), \"\\n\";");
        assert_eq!(
            out,
            b"host-ok\n127.0.0.1\nlocalhost\n2 127.0.0.1\ncheck-ok\n1 localhost A IN ip-ok\nmx-no\n0\n"
        );
    }
}

#[test]
fn end_to_end_info_version_uname_sapi() {
    // Round 12: info.c (phpversion/php_uname/php_sapi_name).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php): phpversion() is
    // "8.5.14-dev", php_uname("s")/"m" are "Linux"/"x86_64"
    // (the "n" hostname form is not asserted — it is
    // machine-dependent), php_sapi_name() is "cli" (the
    // harness sets sapi_module.name, see OUTPUT_INIT).
    // phpinfo() is smoke-checked by content: it must contain
    // the "PHP Version" heading and the version string (the
    // full HTML is far too long to assert literally).
    unsafe {
        let out = run_script("<?php echo phpversion(), \"\\n\"; echo php_uname(\"s\"), \" \", php_uname(\"m\"), \"\\n\"; echo php_sapi_name(), \"\\n\"; ob_start(); phpinfo(); $i = ob_get_clean(); echo strpos($i, \"PHP Version\") !== false ? \"info-head-ok\\n\" : \"info-head-bad\\n\"; echo strpos($i, \"8.5.14-dev\") !== false ? \"info-ver-ok\\n\" : \"info-ver-bad\\n\";");
        assert_eq!(
            out,
            b"8.5.14-dev\nLinux x86_64\ncli\ninfo-head-ok\ninfo-ver-ok\n"
        );
    }
}

#[test]
fn end_to_end_html_entities() {
    // Round 12: html.c (htmlspecialchars/htmlentities/
    // htmlspecialchars_decode/html_entity_decode/
    // get_html_translation_table). Expected values from the C
    // oracle (~/workspace/php-src/sapi/cli/php). Note the
    // htmlspecialchars/htmlentities split: htmlspecialchars
    // leaves a valid UTF-8 é alone, htmlentities turns it
    // into &eacute;.
    unsafe {
        let out = run_script("<?php echo htmlspecialchars(\"<a href=\\\"x\\\">&\\\"y\\\"</a>\"), \"\\n\"; echo htmlentities(\"<p>café & \\\"quoted\\\"</p>\"), \"\\n\"; echo htmlspecialchars_decode(\"&lt;b&gt; &amp; &quot;q&quot;\"), \"\\n\"; echo html_entity_decode(\"&eacute;&copy;\"), \"\\n\"; $t = get_html_translation_table(HTML_ENTITIES, ENT_QUOTES, \"UTF-8\"); echo $t[\"<\"], \" \", $t[\">\"], \" \", $t[\"&\"], \" \", $t[\"\\\"\"], \"\\n\"; echo htmlspecialchars(\"café\", ENT_QUOTES, \"UTF-8\"), \"\\n\";");
        assert_eq!(
            out,
            "&lt;a href=&quot;x&quot;&gt;&amp;&quot;y&quot;&lt;/a&gt;\n&lt;p&gt;caf&eacute; &amp; &quot;quoted&quot;&lt;/p&gt;\n<b> & \"q\"\né©\n&lt; &gt; &amp; &quot;\ncafé\n".as_bytes()
        );
    }
}










#[test]
fn end_to_end_sscanf_fscanf() {
    // Round 12: scanf.c (php_sscanf_internal, shared by
    // sscanf() in string.c and fscanf() in file.c — both
    // translated round 7 but aborting on the stub until now).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php): sscanf returns the
    // matched values, NULL for an unmatched conversion, and
    // NULL itself for empty input.
    unsafe {
        let out = run_script("<?php $a = sscanf(\"42 hello 3.14\", \"%d %s %f\"); echo count($a), \" \", $a[0], \" \", $a[1], \" \", $a[2], \"\\n\"; $b = sscanf(\"2026-12-02\", \"%d-%d-%d\"); echo $b[0], \" \", $b[1], \" \", $b[2], \"\\n\"; $c = sscanf(\"hello\", \"%d\"); echo count($c), \" \", $c[0] === null ? \"null\" : \"notnull\", \"\\n\"; echo sscanf(\"\", \"%d\") === null ? \"empty-null\\n\" : \"empty-bad\\n\"; $f = fopen(\"php://memory\", \"r+\"); fwrite($f, \"10 twenty 2.5\\n\"); rewind($f); $d = fscanf($f, \"%d %s %f\"); echo $d[0], \" \", $d[1], \" \", $d[2], \"\\n\"; fclose($f);");
        assert_eq!(
            out,
            b"3 42 hello 3.14\n2026 12 2\n1 null\nempty-null\n10 twenty 2.5\n"
        );
    }
}

/// Minimal fake TCP server for the fsockopen e2e test: accepts one
/// connection, writes a greeting, closes. Returns the port.
fn spawn_fake_greeting_server() -> u16 {
    use std::io::Write;
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _ = stream.write_all(b"hello-fsock\n");
            let _ = stream.flush();
        }
    });
    port
}

#[test]
fn end_to_end_formatted_print() {
    // Round 13: formatted_print.c (printf/sprintf/vprintf/
    // vsprintf/fprintf/vfprintf; the engine is main/snprintf.c,
    // round 8). Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php). vprintf returns the
    // number of bytes printed (1 for "%d" of 3).
    unsafe {
        let out = run_script("<?php echo sprintf(\"%05d|%-8s|%08.2f|%x|%o|%c|%s|%%\\n\", 42, \"hi\", 3.14159, 255, 8, 65, \"str\"); printf(\"P%d\\n\", 7); var_dump(vsprintf(\"%d-%s\", [9, \"x\"])); var_dump(vprintf(\"%d\", [3])); $f = fopen(\"php://memory\", \"r+\"); fprintf($f, \"F%d\", 5); rewind($f); echo stream_get_contents($f), \"\\n\"; vfprintf($f, \"V%s\", [\"y\"]); rewind($f); echo stream_get_contents($f), \"\\n\";");
        assert_eq!(
            out,
            b"00042|hi      |00003.14|ff|10|A|str|%\nP7\nstring(3) \"9-x\"\n3int(1)\nF5\nF5Vy\n"
        );
    }
}

#[test]
fn end_to_end_fsockopen() {
    // Round 13: fsock.c (fsockopen/pfsockopen over the tcp
    // transport, main/streams/xp_socket.c round 8). The fake
    // server writes one greeting line then closes; the default
    // socket timeout is 60 now (round 12 ini wiring), and the
    // explicit 5s connect timeout bounds any failure.
    unsafe {
        let port1 = spawn_fake_greeting_server();
        let port2 = spawn_fake_greeting_server();
        let code = format!(
            "<?php $fp = fsockopen(\"127.0.0.1\", {port1}, $e, $s, 5); echo fgets($fp); fclose($fp); $fp2 = pfsockopen(\"127.0.0.1\", {port2}, $e2, $s2, 5); echo fgets($fp2); fclose($fp2);"
        );
        let out = run_script(&code);
        assert_eq!(out, b"hello-fsock\nhello-fsock\n");
    }
}

#[test]
fn end_to_end_net_get_interfaces() {
    // Round 13: net.c (net_get_interfaces over getifaddrs).
    // Expected shape from the C oracle: `lo` exists and is up;
    // one of its unicast entries is IPv4 127.0.0.1/255.0.0.0
    // (entry [0] is the AF_PACKET entry with no address — the
    // loop must skip entries without an address). Other
    // interfaces (host0) are environment-dependent and not
    // asserted on.
    unsafe {
        let out = run_script("<?php $ifs = net_get_interfaces(); echo isset($ifs[\"lo\"]) ? \"has-lo\\n\" : \"no-lo\\n\"; echo $ifs[\"lo\"][\"up\"] ? \"up\\n\" : \"down\\n\"; $found = false; foreach ($ifs[\"lo\"][\"unicast\"] as $u) { if (($u[\"address\"] ?? \"\") === \"127.0.0.1\") $found = true; } echo $found ? \"found-127\\n\" : \"no-127\\n\";");
        assert_eq!(out, b"has-lo\nup\nfound-127\n");
    }
}

#[test]
fn end_to_end_assert_options() {
    // Round 13: assert.c (assert/assert_options + the MINIT
    // that registers the 5 assert.* ini entries; ASSERT_*
    // constants come from register_basic_functions_symbols,
    // EG(assertions) from the Zend ini table — both wired in
    // earlier rounds). Expected values from the C oracle: the
    // ini defaults are 1|1|0|1; assert(false) throws
    // AssertionError with message "assert(false)" (caught);
    // assert_options returns the OLD value; with
    // ASSERT_ACTIVE off, assert(false) just returns true.
    // error_reporting drops E_DEPRECATED: assert_options()
    // and its constants are deprecated since 8.3, and the
    // deprecation text is engine-level, not the functions'
    // behaviour under test.
    unsafe {
        let out = run_script("<?php error_reporting(E_ALL & ~E_DEPRECATED); echo ini_get('assert.active'), '|', ini_get('assert.exception'), '|', ini_get('assert.bail'), '|', ini_get('assert.warning'), \"\\n\"; var_dump(assert(true)); try { assert(false); echo \"no-throw\\n\"; } catch (AssertionError $e) { echo \"caught:\", $e->getMessage(), \"\\n\"; } echo assert_options(ASSERT_ACTIVE, 0), \"\\n\"; var_dump(assert(false)); echo assert_options(ASSERT_ACTIVE, 1), \"\\n\"; try { assert(false); echo \"no-throw2\\n\"; } catch (AssertionError $e) { echo \"caught2\\n\"; }");
        assert_eq!(out, b"1|1|0|1\nbool(true)\ncaught:assert(false)\n1\nbool(true)\n0\ncaught2\n");
    }
}

#[test]
fn end_to_end_strptime() {
    // Round 13: datetime.c (strptime over libc strptime).
    // Expected values from the C oracle: tm_sec/min/hour/
    // mday/mon/year/wday/yday for 2026-12-02 15:30:45, empty
    // `unparsed` for a full match, " trailing" left over for
    // a partial one. error_reporting drops E_DEPRECATED:
    // strptime() is deprecated since 8.2.
    unsafe {
        let out = run_script("<?php error_reporting(E_ALL & ~E_DEPRECATED); $a = strptime(\"2026-12-02 15:30:45\", \"%Y-%m-%d %H:%M:%S\"); echo $a[\"tm_sec\"], \" \", $a[\"tm_min\"], \" \", $a[\"tm_hour\"], \" \", $a[\"tm_mday\"], \" \", $a[\"tm_mon\"], \" \", $a[\"tm_year\"], \" \", $a[\"tm_wday\"], \" \", $a[\"tm_yday\"], \" \", $a[\"unparsed\"] === \"\" ? \"empty\" : \"nonempty\", \"\\n\"; $b = strptime(\"2026-12-02 trailing\", \"%Y-%m-%d\"); echo $b[\"unparsed\"], \"\\n\";");
        assert_eq!(out, b"45 30 15 2 11 126 3 335 empty\n trailing\n");
    }
}

#[test]
fn end_to_end_ftok() {
    // Round 13: ftok.c (ftok over libc ftok). The value depends
    // on the file's inode, so only structure is asserted:
    // positive int, different project ids differ, missing file
    // is -1 (warning suppressed with @ — the -1 is the
    // behaviour under test).
    unsafe {
        let dir = std::env::temp_dir().join("php_c2rust_r13_ftok");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("target.txt");
        std::fs::write(&path, b"x").unwrap();
        let p = path.to_string_lossy();
        let code = format!(
            "<?php echo ftok(\"{p}\", \"a\") > 0 ? \"pos\\n\" : \"nonpos\\n\"; echo ftok(\"{p}\", \"a\") !== ftok(\"{p}\", \"b\") ? \"diff\\n\" : \"same\\n\"; echo @ftok(\"{p}/nope\", \"a\") === -1 ? \"neg1\\n\" : \"not-neg1\\n\";"
        );
        let out = run_script(&code);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out, b"pos\ndiff\nneg1\n");
    }
}

#[test]
fn end_to_end_link_functions() {
    // Round 13: link.c (symlink/readlink/linkinfo/link over
    // libc). Expected values from the C oracle: symlink
    // returns true, readlink returns the target path,
    // linkinfo is a positive int, link returns true,
    // readlink on a non-link / missing path is false
    // (warnings suppressed with @).
    unsafe {
        let dir = std::env::temp_dir().join("php_c2rust_r13_link");
        let _ = std::fs::create_dir_all(&dir);
        let d = dir.to_string_lossy();
        let code = format!(
            "<?php $t = \"{d}/target.txt\"; file_put_contents($t, \"x\"); $l = \"{d}/link.txt\"; echo symlink($t, $l) ? \"sym-ok\\n\" : \"sym-bad\\n\"; echo readlink($l), \"\\n\"; echo linkinfo($l) > 0 ? \"info-ok\\n\" : \"info-bad\\n\"; echo link($t, \"{d}/hard.txt\") ? \"hard-ok\\n\" : \"hard-bad\\n\"; echo @readlink($t) === false ? \"nonlink-false\\n\" : \"nonlink-bad\\n\"; echo @readlink(\"{d}/nope\") === false ? \"missing-false\\n\" : \"missing-bad\\n\";"
        );
        let out = run_script(&code);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            out,
            format!("sym-ok\n{d}/target.txt\ninfo-ok\nhard-ok\nnonlink-false\nmissing-false\n").as_bytes()
        );
    }
}

#[test]
fn end_to_end_quoted_printable_uuencode() {
    // Round 13: quot_print.c + uuencode.c. Expected values
    // from the C oracle: quoted_printable_encode turns the
    // UTF-8 bytes + newline into =C3=A9=0A, decode reverses
    // it; convert_uuencode("hello") is "%:&5L;&\`\n`\n" (the
    // `\` before the first backtick is a literal uuencode
    // output byte, not an escape — the oracle var_dump shows
    // string(12) for it) plus the echo's own "\n", and the
    // round-trip decodes back to "hello". The é is built
    // with chr() so the Rust string literal never has to
    // carry raw UTF-8 bytes.
    unsafe {
        let out = run_script("<?php echo quoted_printable_encode(\"Caf\" . chr(0xC3) . chr(0xA9) . \"\\nline2\"), \"\\n\"; echo quoted_printable_decode(\"Caf=C3=A9=0Aline2\"), \"\\n\"; echo convert_uuencode(\"hello\"), \"\\n\"; echo convert_uudecode(convert_uuencode(\"hello\")), \"\\n\";");
        assert_eq!(
            out,
            b"Caf=C3=A9=0Aline2\nCaf\xc3\xa9\nline2\n%:&5L;&\\`\n`\n\nhello\n"
        );
    }
}

#[test]
fn end_to_end_soundex_metaphone_levenshtein() {
    // Round 13: soundex.c, metaphone.c, levenshtein.c.
    // Expected values from the C oracle: Euler/ Ellery
    // collide at E460; metaphone("Gnu") is "N",
    // metaphone("programming") is "PRKRMNK"; levenshtein
    // kitten->sitting is 3 (5 with costs 1/2/3), identical
    // strings are 0.
    unsafe {
        let out = run_script("<?php echo soundex(\"Euler\"), \" \", soundex(\"Ellery\"), \" \", soundex(\"Euler\") === soundex(\"Ellery\") ? \"same\" : \"diff\", \"\\n\"; echo metaphone(\"Gnu\"), \" \", metaphone(\"programming\"), \"\\n\"; echo levenshtein(\"kitten\", \"sitting\"), \" \", levenshtein(\"kitten\", \"sitting\", 1, 2, 3), \" \", levenshtein(\"abc\", \"abc\"), \"\\n\";");
        assert_eq!(out, b"E460 E460 same\nN PRKRMNK\n3 5 0\n");
    }
}

#[test]
fn end_to_end_strnatcmp() {
    // Round 13: strnatcmp.c (strnatcmp_ex, shared by
    // zif_strnatcmp/zif_strnatcasecmp in string.c, round 7 —
    // both aborted on the stub until now). Expected values
    // from the C oracle: natural order puts img2 before
    // img12; the case-insensitive variant agrees.
    unsafe {
        let out = run_script("<?php echo strnatcmp(\"img12\", \"img2\"), \" \", strnatcmp(\"img2\", \"img12\"), \" \", strnatcasecmp(\"IMG12\", \"img2\"), \" \", strnatcmp(\"a\", \"a\"), \"\\n\";");
        assert_eq!(out, b"1 -1 1 0\n");
    }
}

#[test]
fn end_to_end_syslog_dl() {
    // Round 13: syslog.c (openlog/syslog/closelog over libc
    // syslog — the MINIT is a no-op) and dl.c (dl over dlopen).
    // Expected values from the C oracle: all three syslog
    // calls return true; dl() of a missing .so is false (the
    // warning is suppressed with @ — the false is the
    // behaviour under test).
    unsafe {
        let out = run_script("<?php var_dump(openlog(\"r13test\", LOG_PID, LOG_USER)); var_dump(syslog(LOG_INFO, \"hello-syslog\")); var_dump(closelog()); var_dump(@dl(\"nonexistent-xyz.so\"));");
        assert_eq!(out, b"bool(true)\nbool(true)\nbool(true)\nbool(false)\n");
    }
}

#[test]
fn end_to_end_headers_sent_harness() {
    // Round 13: head.c (header/header_remove/setcookie/
    // headers_sent/headers_list/http_response_code). HARNESS
    // DIVERGENCE, documented: the harness hardwires
    // sapi_globals.headers_sent = 1 (OUTPUT_INIT — the capture
    // is the output), so headers_sent() is true and every
    // header-setting call warns + fails, and headers_list()
    // stays empty. In real CLI with no prior output the oracle
    // says setcookie() is true, http_response_code(404) is true
    // and headers_sent() is false — that is the SAPI
    // difference, not a translation gap. The warnings are
    // suppressed with @ — the return values are under test.
    // http_response_code() with no code set is false in both.
    unsafe {
        let out = run_script("<?php echo headers_sent() ? \"sent\\n\" : \"not-sent\\n\"; echo @setcookie(\"c1\", \"v1\") ? \"cookie-ok\\n\" : \"cookie-no\\n\"; echo count(headers_list()), \"\\n\"; echo @http_response_code(404) ? \"code-ok\\n\" : \"code-no\\n\"; echo http_response_code() === false ? \"code-false\\n\" : \"code-set\\n\"; @header(\"X-Test: 1\"); echo count(headers_list()), \"\\n\";");
        assert_eq!(out, b"sent\ncookie-no\n0\ncode-no\ncode-false\n0\n");
    }
}

#[test]
fn end_to_end_pageinfo_flock_hrtime() {
    // Round 13: pageinfo.c (getmyuid/getmygid/getmypid/
    // getmyinode/getlastmod), flock_compat.c (php_flock, the
    // flock() helper file.c calls), hrtime.c (hrtime()).
    // Expected values from the C oracle: uid/gid are ints
    // >= 0 (0 as root here), pid > 0, flock LOCK_EX/LOCK_UN are
    // true, hrtime(true) is a positive int and hrtime()[1] < 1e9.
    // getmyinode()/getlastmod() take NO arguments — they return
    // the CURRENT script's inode/mtime (oracle with a real file:
    // getmyinode() === fileinode(__FILE__), getlastmod() ===
    // filemtime(__FILE__)). The harness has no script file
    // (scripts are compiled from a string), so both are false
    // here — same as the oracle run with `-r`.
    unsafe {
        let dir = std::env::temp_dir().join("php_c2rust_r13_pageinfo");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("target.txt");
        std::fs::write(&path, b"x").unwrap();
        let p = path.to_string_lossy();
        let code = format!(
            "<?php echo getmyuid() >= 0 ? \"uid-ok\\n\" : \"uid-bad\\n\"; echo getmygid() >= 0 ? \"gid-ok\\n\" : \"gid-bad\\n\"; echo getmypid() > 0 ? \"pid-ok\\n\" : \"pid-bad\\n\"; echo getmyinode() === false ? \"inode-false\\n\" : \"inode-bad\\n\"; echo getlastmod() === false ? \"lastmod-false\\n\" : \"lastmod-bad\\n\"; $f = fopen(\"{p}\", \"r\"); echo flock($f, LOCK_EX) ? \"lock-ok\\n\" : \"lock-bad\\n\"; echo flock($f, LOCK_UN) ? \"unlock-ok\\n\" : \"unlock-bad\\n\"; fclose($f); echo hrtime(true) > 0 ? \"hr-ok\\n\" : \"hr-bad\\n\"; $h = hrtime(); echo count($h) === 2 && $h[1] < 1000000000 ? \"hr2-ok\\n\" : \"hr2-bad\\n\";"
        );
        let out = run_script(&code);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            out,
            b"uid-ok\ngid-ok\npid-ok\ninode-false\nlastmod-false\nlock-ok\nunlock-ok\nhr-ok\nhr2-ok\n"
        );
    }
}

#[test]
fn end_to_end_incomplete_class() {
    // Round 13: incomplete_class.c (__PHP_Incomplete_Class).
    // Expected values from the C oracle: unserializing an
    // object of an unknown class yields a
    // __PHP_Incomplete_Class; get_object_vars() shows
    // __PHP_Incomplete_Class_Name "Foo" (direct property
    // access warns instead — the oracle shows the same
    // warning, so the test reads via get_object_vars).
    // The class + handlers are registered by the harness
    // (request_startup) because zm_startup_basic never runs.
    unsafe {
        let out = run_script("<?php $o = unserialize(\"O:3:\\\"Foo\\\":0:{}\"); echo get_class($o), \"\\n\"; $v = get_object_vars($o); echo $v[\"__PHP_Incomplete_Class_Name\"], \"\\n\";");
        assert_eq!(out, b"__PHP_Incomplete_Class\nFoo\n");
    }
}

#[test]
fn end_to_end_iptcparse() {
    // Round 13: iptc.c (iptcparse over a crafted IPTC block;
    // iptcembed is not covered — it needs a real JPEG file).
    // Expected values from the C oracle: the 2#005 record
    // decodes to "test". The block is built with chr() so the
    // Rust literal never carries raw control bytes.
    unsafe {
        let out = run_script("<?php $b = chr(0x1c) . chr(0x02) . chr(0x05) . chr(0) . chr(0x04) . \"test\"; $a = iptcparse($b); echo $a[\"2#005\"][0], \"\\n\"; echo iptcparse(\"garbage\") === false ? \"false\\n\" : \"bad\\n\";");
        assert_eq!(out, b"test\nfalse\n");
    }
}

#[test]
fn end_to_end_stream_filters() {
    // Round 13: filters.c (standard stream filters, MINIT
    // wired per request in request_startup). Expected values
    // from the C oracle: string.rot13 turns "hello" into
    // "uryyb", and stream_get_filters() lists string.rot13.
    unsafe {
        let out = run_script("<?php $f = fopen(\"php://memory\", \"r+\"); fwrite($f, \"hello\"); rewind($f); stream_filter_append($f, \"string.rot13\"); echo stream_get_contents($f), \"\\n\"; echo in_array(\"string.rot13\", stream_get_filters()) ? \"has-rot13\\n\" : \"no-rot13\\n\"; $f2 = fopen(\"php://memory\", \"r+\"); fwrite($f2, \"abc\"); rewind($f2); stream_filter_append($f2, \"string.toupper\"); echo stream_get_contents($f2), \"\\n\";");
        assert_eq!(out, b"uryyb\nhas-rot13\nABC\n");
    }
}

#[test]
fn end_to_end_user_filter() {
    // Round 13: user_filters.c (userland stream filters,
    // MINIT wired per request in request_startup). Expected
    // values from the C oracle: a php_user_filter subclass
    // that uppercases bucket data turns "hello" into "HELLO",
    // and the registered name shows up in stream_get_filters().
    unsafe {
        let out = run_script("<?php class UpperFilter extends php_user_filter { public function filter($in, $out, &$consumed, $closing): int { while ($bucket = stream_bucket_make_writeable($in)) { $bucket->data = strtoupper($bucket->data); $consumed += $bucket->datalen; stream_bucket_append($out, $bucket); } return PSFS_PASS_ON; } } stream_filter_register(\"test.upper\", \"UpperFilter\"); $f = fopen(\"php://memory\", \"r+\"); fwrite($f, \"hello\"); rewind($f); stream_filter_append($f, \"test.upper\"); echo stream_get_contents($f), \"\\n\"; echo in_array(\"test.upper\", stream_get_filters()) ? \"has-upper\\n\" : \"no-upper\\n\";");
        assert_eq!(out, b"HELLO\nhas-upper\n");
    }
}

#[test]
fn end_to_end_mail_no_sendmail() {
    // Round 13: mail.c (mail over popen(sendmail)). This VM
    // has no /usr/sbin/sendmail, so mail() fails — the C
    // oracle also returns false (with a shell "not found"
    // on stderr, which the harness does not capture). The
    // warning is suppressed with @ — the false is the
    // behaviour under test.
    unsafe {
        let out = run_script("<?php echo @mail(\"a@b.c\", \"s\", \"b\") ? \"sent\\n\" : \"not-sent\\n\";");
        assert_eq!(out, b"not-sent\n");
    }
}

#[test]
fn end_to_end_image_info() {
    // Round 13: image.c (getimagesize/getimagesizefromstring/
    // image_type_to_mime_type/image_type_to_extension).
    // Expected values from the C oracle: the 1x1 PNG (base64
    // below) is 1x1 type 3 with mime image/png; a non-image
    // is false; image_type_to_extension(IMAGETYPE_JPEG) is
    // ".jpeg" (not ".jpg"), "jpeg" without the dot.
    unsafe {
        let out = run_script("<?php $png = base64_decode(\"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==\"); $s = getimagesizefromstring($png); echo $s[0], \" \", $s[1], \" \", $s[2], \" \", $s[\"mime\"], \"\\n\"; echo getimagesizefromstring(\"not an image\") === false ? \"false\\n\" : \"bad\\n\"; echo image_type_to_mime_type(IMAGETYPE_PNG), \"\\n\"; echo image_type_to_extension(IMAGETYPE_JPEG), \" \", image_type_to_extension(IMAGETYPE_JPEG, false), \"\\n\";");
        assert_eq!(out, b"1 1 3 image/png\nfalse\nimage/png\n.jpeg jpeg\n");
    }
}

#[test]
fn end_to_end_hash() {
    // Round 14: ext/hash (hash/hash_file/hash_hmac/hash_init/
    // hash_update/hash_update_stream/hash_update_file/hash_final/
    // hash_copy/hash_algos/hash_hmac_algos/hash_hkdf/hash_pbkdf2/
    // hash_equals + the HashContext class). Every value below is
    // from the C oracle (hash of "hello" unless noted); the
    // incremental / copy / HMAC-context lines must match the
    // one-shot lines next to them.
    std::fs::write("/tmp/hash_e2e.txt", "hello").unwrap();
    unsafe {
        let out = run_script("<?php echo hash(\"md5\", \"hello\"), \"\\n\"; echo hash(\"sha1\", \"hello\"), \"\\n\"; echo hash(\"sha256\", \"hello\"), \"\\n\"; echo hash(\"sha512\", \"hello\"), \"\\n\"; echo hash(\"sha3-256\", \"hello\"), \"\\n\"; echo hash(\"ripemd160\", \"hello\"), \"\\n\"; echo hash(\"whirlpool\", \"hello\"), \"\\n\"; echo hash(\"crc32\", \"hello\"), \"\\n\"; echo hash(\"crc32b\", \"hello\"), \"\\n\"; echo hash(\"crc32c\", \"hello\"), \"\\n\"; echo hash(\"adler32\", \"hello\"), \"\\n\"; echo hash(\"fnv132\", \"hello\"), \"\\n\"; echo hash(\"fnv1a32\", \"hello\"), \"\\n\"; echo hash(\"fnv164\", \"hello\"), \"\\n\"; echo hash(\"joaat\", \"hello\"), \"\\n\"; echo hash(\"murmur3a\", \"hello\"), \"\\n\"; echo hash(\"murmur3c\", \"hello\"), \"\\n\"; echo hash(\"murmur3f\", \"hello\"), \"\\n\"; echo hash(\"xxh32\", \"hello\"), \"\\n\"; echo hash(\"xxh64\", \"hello\"), \"\\n\"; echo hash(\"xxh3\", \"hello\"), \"\\n\"; echo hash(\"xxh128\", \"hello\"), \"\\n\"; echo hash(\"gost\", \"hello\"), \"\\n\"; echo hash(\"gost-crypto\", \"hello\"), \"\\n\"; echo hash(\"snefru\", \"hello\"), \"\\n\"; echo hash(\"snefru256\", \"hello\"), \"\\n\"; echo hash(\"haval128,3\", \"hello\"), \"\\n\"; echo hash(\"haval256,5\", \"hello\"), \"\\n\"; echo hash(\"tiger128,3\", \"hello\"), \"\\n\"; echo hash(\"tiger192,4\", \"hello\"), \"\\n\"; echo hash(\"md2\", \"hello\"), \"\\n\"; echo hash(\"md4\", \"hello\"), \"\\n\"; echo hash(\"sha224\", \"hello\"), \"\\n\"; echo hash(\"sha384\", \"hello\"), \"\\n\"; echo hash(\"sha512/224\", \"hello\"), \"\\n\"; echo hash(\"sha512/256\", \"hello\"), \"\\n\"; echo hash(\"sha3-224\", \"hello\"), \"\\n\"; echo hash(\"sha3-384\", \"hello\"), \"\\n\"; echo hash(\"sha3-512\", \"hello\"), \"\\n\"; echo hash(\"ripemd128\", \"hello\"), \"\\n\"; echo hash(\"ripemd256\", \"hello\"), \"\\n\"; echo hash(\"ripemd320\", \"hello\"), \"\\n\"; echo hash_hmac(\"sha256\", \"hello\", \"key\"), \"\\n\"; echo hash_hmac(\"md5\", \"hello\", \"key\"), \"\\n\"; echo hash_pbkdf2(\"sha256\", \"password\", \"salt\", 1000, 32), \"\\n\"; echo bin2hex(hash_hkdf(\"sha256\", \"ikm\", 32, \"info\", \"salt\")), \"\\n\"; echo bin2hex(hash_hkdf(\"sha256\", \"ikm\", 32)), \"\\n\"; echo hash_equals(\"abc\", \"abc\") ? \"t\\n\" : \"f\\n\"; echo hash_equals(\"abc\", \"abd\") ? \"t\\n\" : \"f\\n\"; $a = hash_algos(); echo in_array(\"md5\", $a) && in_array(\"sha256\", $a) && in_array(\"crc32\", $a) && in_array(\"xxh3\", $a) && in_array(\"murmur3a\", $a) && in_array(\"haval128,3\", $a) && in_array(\"tiger192,4\", $a) ? \"algos-ok\\n\" : \"algos-bad\\n\"; echo count($a), \"\\n\"; $c = hash_init(\"sha256\"); echo $c instanceof HashContext ? \"ctx\\n\" : \"noctx\\n\"; hash_update($c, \"hello \"); hash_update($c, \"world\"); echo hash_final($c), \"\\n\"; echo hash(\"sha256\", \"hello world\"), \"\\n\"; $c2 = hash_init(\"md5\"); $c3 = hash_copy($c2); hash_update($c3, \"hello\"); echo hash_final($c3), \"\\n\"; $ch = hash_init(\"sha256\", HASH_HMAC, \"key\"); hash_update($ch, \"hello\"); echo hash_final($ch), \"\\n\"; echo HASH_HMAC, \"\\n\"; echo strlen(hash(\"md5\", \"hello\", true)), \"\\n\"; echo hash_file(\"sha256\", \"/tmp/hash_e2e.txt\"), \"\\n\"; echo hash_file(\"md5\", \"/tmp/hash_e2e.txt\"), \"\\n\"; $s = fopen(\"php://memory\", \"r+\"); fwrite($s, \"hello\"); rewind($s); $cs = hash_init(\"sha256\"); hash_update_stream($cs, $s); echo hash_final($cs), \"\\n\"; $cf = hash_init(\"sha256\"); hash_update_file($cf, \"/tmp/hash_e2e.txt\"); echo hash_final($cf), \"\\n\";");
        assert_eq!(out, b"5d41402abc4b2a76b9719d911017c592\naaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043\n3338be694f50c5f338814986cdf0686453a888b84f424d792af4b9202398f392\n108f07b8382412612c048d07d13f814118445acd\n0a25f55d7308eca6b9567a7ed3bd1b46327f0f1ffdc804dd8bb5af40e88d78b88df0d002a89e2fdbd5876c523f1b67bc44e9f87047598e7548298ea1c81cfd73\n3d653119\n3610a686\n9a71bb4c\n062c0215\nb6fa7167\n4f9f2cab\n7b495389bdbdd4c7\nc8fd181b\n248bfa47\n2b2444a0db91def79adb31b69adb31b6\ncbd8a7b341bd9b025b1e906a48ae1d19\nfb0077f9\n26c7827d889f6da3\n9555e8555c62dcfd\nb5e9c1ad071b3e7fc779cfaa5e523818\na7eb5d08ddf2363f1ea0317a803fcef81d33863c8b2f9f6d7d14951d229f4567\n92ea6ddbaf40020df3651f278fd7151217a24aa8d22ebd2519cfd4d89e6450ea\n7c5f22b1a92d9470efea37ec6ed00b2357a4ce3c41aa6e28e3b84057465dbb56\n7c5f22b1a92d9470efea37ec6ed00b2357a4ce3c41aa6e28e3b84057465dbb56\n85c3e4fac0ba4d85519978fdc3d1d9be\n348298791817d5088a6de6c1b6364756d404a50bd64e645035f8cd4291c482c7\n2cfd7f6f336288a7f2741b9bf874388a\ne8e50e239f932a1c357194e5ead0f528dc2aebfeaed01c74\na9046c73e00331af68917d3804f70655\n866437cb7a794bce2b727acc0362ee27\nea09ae9cc6768c50fcee903ed054556e5bfc8347907f12598aa24193\n59e1748777448c69de6b800d7a33bbfb9ff1b463e44354c3553bcdb9c666fa90125a3c79f90397bdf5f6a13de828684f\nfe8509ed1fb7dcefc27e6ac1a80eddbec4cb3d2c6fe565244374061c\ne30d87cfa2a75db545eac4d61baf970366a8357c7f72fa95b52d0accb698f13a\nb87f88c72702fff1748e58b87e9141a42c0dbedc29a78cb0d4a5cd81\n720aea11019ef06440fbf05d87aa24680a2153df3907b23631e7177ce620fa1330ff07c0fddee54699a4c3ee0ee9d887\n75d527c368f2efe848ecf6b073a36767800805e9eef2b1857d5f984f036eb6df891d75f72d9b154518c1cd58835286d1da9a38deba3de98b5a53e5ed78a84976\n789d569f08ed7055e94b4289a4195012\ncc1d2594aece0a064b7aed75a57283d9490fd5705ed3d66bf9adfe3a58b25de5\neb0cf45114c56a8421fbcb33430fa22e0cd607560a88bbe14ce70bdf59bf55b11a3906987c487992\n9307b3b915efb5171ff14d8cb55fbcc798c6c0ef1456d66ded1a6aa723a58b7b\n04130747afca4d79e32e87cf2104f087\n632c2812e46d4604102ba7618e9d6d7d\nfe8f9615d2374c0d17f77d1aeaf408c2e75fe0466073d0def23c733e2f862dfd\nd58e7c1c4394984eb3ca168ff7b709d44f8db0e9f6f00a0ac1c01a2e4d0ad350\nt\nf\nalgos-ok\n60\nctx\nb94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9\nb94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9\n5d41402abc4b2a76b9719d911017c592\n9307b3b915efb5171ff14d8cb55fbcc798c6c0ef1456d66ded1a6aa723a58b7b\n1\n16\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n5d41402abc4b2a76b9719d911017c592\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n");
    }
}

#[test]
fn end_to_end_preg() {
    // Round 14: ext/pcre (preg_match/preg_match_all/preg_replace/
    // preg_replace_callback(_array)/preg_filter/preg_split/
    // preg_quote/preg_grep/preg_last_error + PREG_* constants and
    // the pcre ini entries). Every value is from the C oracle.
    // The pcre2 calls go to the SYSTEM libpcre2-8 (10.42) via
    // #[link_name] (fixup-ext_pcre.py); JIT is on by default
    // (pcre.jit=1), so the jit_match path is exercised too.
    unsafe {
        let out = run_script("<?php preg_match(\"/foo(\\d+)/\", \"xx foo123 yy\", $m); echo \"1 \", $m[0], \" \", $m[1], \"\\n\"; preg_match(\"/(?P<word>\\w+)@(?P<domain>\\w+)/\", \"a@b\", $n); echo $n[\"word\"], \" \", $n[\"domain\"], \"\\n\"; preg_match(\"/a(b)?c/\", \"ac\", $u, PREG_UNMATCHED_AS_NULL); echo var_export($u[1], true), \"\\n\"; preg_match(\"/a(b)?c/\", \"ac\", $u2); echo count($u2), \"\\n\"; preg_match(\"/\\d+/\", \"abc123\", $o, PREG_OFFSET_CAPTURE); echo $o[0][0], \" \", $o[0][1], \"\\n\"; preg_match_all(\"/\\d+/\", \"a1 b22 c333\", $all, PREG_SET_ORDER); echo count($all), \" \", $all[2][0], \"\\n\"; preg_match_all(\"/\\d+/\", \"a1 b22 c333\", $all2); echo $all2[0][2], \"\\n\"; preg_match_all(\"/(\\w)(\\d)/\", \"a1 b2\", $s, PREG_SET_ORDER); echo $s[0][0], \" \", $s[0][1], \" \", $s[0][2], \" \", $s[1][0], \"\\n\"; echo preg_replace(\"/\\d+/\", \"#\", \"a1 b22\"), \"\\n\"; echo preg_replace(\"/(\\w+) (\\w+)/\", \"$2 $1\", \"hello world\"), \"\\n\"; echo preg_replace(\"/x/\", \"y\", \"xxx\", 2), \"\\n\"; echo preg_replace([\"/a/\", \"/b/\"], [\"A\", \"B\"], \"aabb\"), \"\\n\"; echo preg_replace_callback(\"/\\d+/\", function($m) { return $m[0] * 2; }, \"a1 b22\"), \"\\n\"; echo preg_replace_callback_array([\"/\\d+/\" => function($m) { return \"N\"; }, \"/[a-z]+/\" => function($m) { return strtoupper($m[0]); }], \"a1 b2\"), \"\\n\"; echo implode(\",\", preg_filter(\"/\\d+/\", \"X\", [\"a1\", \"b\", \"c3\"])), \"\\n\"; echo implode(\" \", preg_split(\"/\\s+/\", \"a  b\\tc\")), \"\\n\"; echo implode(\"|\", preg_split(\"/(\\d+)/\", \"a1b22c\", -1, PREG_SPLIT_DELIM_CAPTURE)), \"\\n\"; echo implode(\" \", preg_split(\"/,+/\", \"a,,b,\", -1, PREG_SPLIT_NO_EMPTY)), \"\\n\"; echo preg_quote(\"a.b*c+d?e(f)\"), \"\\n\"; echo preg_quote(\"/path/to/\", \"/\"), \"\\n\"; echo implode(\" \", preg_grep(\"/^\\d+$/\", [\"1\", \"a\", \"22\", \"b3\"])), \"\\n\"; echo implode(\" \", preg_grep(\"/^\\d+$/\", [\"1\", \"a\", \"22\"], PREG_GREP_INVERT)), \"\\n\"; preg_match(\"/(?<y>\\d{4})-(?<m>\\d{2})/\", \"2026-12\", $d); echo $d[\"y\"], \"-\", $d[\"m\"], \"\\n\"; echo preg_match(\"/^\\p{L}+$/u\", \"héllo\"), \"\\n\"; echo preg_match(\"/a|b/\", \"zzz\"), \"\\n\"; echo PREG_PATTERN_ORDER, \" \", PREG_SET_ORDER, \" \", PREG_OFFSET_CAPTURE, \" \", PREG_UNMATCHED_AS_NULL, \" \", PREG_SPLIT_NO_EMPTY, \" \", PREG_SPLIT_DELIM_CAPTURE, \" \", PREG_GREP_INVERT, \" \", PREG_NO_ERROR, \" \", PREG_INTERNAL_ERROR, \" \", PREG_BACKTRACK_LIMIT_ERROR, \" \", PREG_RECURSION_LIMIT_ERROR, \" \", PREG_BAD_UTF8_ERROR, \" \", PREG_BAD_UTF8_OFFSET_ERROR, \" \", PREG_JIT_STACKLIMIT_ERROR, \"\\n\"; echo ini_get(\"pcre.jit\"), \" \", ini_get(\"pcre.backtrack_limit\"), \" \", ini_get(\"pcre.recursion_limit\"), \"\\n\";");
        assert_eq!(out, b"1 foo123 123\na b\nNULL\n1\n123 3\n3 333\n333\na1 a 1 b2\na# b#\nworld hello\nyyx\nAABB\na2 b44\nAN BN\naX,cX\na b c\na|1|b|22|c\na b\na\\.b\\*c\\+d\\?e\\(f\\)\n\\/path\\/to\\/\n1 22\na\n2026-12\n1\n0\n1 2 256 512 1 2 1 0 1 2 3 4 5 6\n1 1000000 100000\n");
    }
}

#[test]
fn end_to_end_preg_errors() {
    // Round 14: preg error reporting — a compilation failure
    // (@ suppresses the warning so only the error code/message
    // are asserted) and the no-error state after a good match.
    unsafe {
        let out = run_script("<?php var_dump(@preg_match(\"/(/\", \"x\")); echo preg_last_error(), \" \", preg_last_error_msg(), \"\\n\"; preg_match(\"/\\d+/\", \"a1\", $m); echo preg_last_error(), \" \", preg_last_error_msg(), \"\\n\";");
        assert_eq!(out, b"bool(false)\n1 Internal error\n0 No error\n");
    }
}

#[test]
fn end_to_end_random() {
    // Round 14: ext/random (mt_rand/mt_srand/rand/srand/
    // mt_getrandmax/getrandmax/random_bytes/random_int +
    // Random\Randomizer and the Mt19937/PcgOneseq128XslRr64/
    // Xoshiro256StarStar/Secure engines). mt_rand is deterministic
    // after mt_srand, so the sequences below are exact oracle
    // values; random_bytes/random_int are asserted by length/range
    // only. (MT_RAND_PHP and lcg_value() are deprecated in 8.3/8.4
    // and deliberately not exercised.)
    unsafe {
        let out = run_script("<?php mt_srand(42); echo mt_rand(), \" \", mt_rand(), \" \", mt_rand(), \"\\n\"; mt_srand(42); echo mt_rand(1, 100), \" \", mt_rand(1, 100), \" \", mt_rand(1, 100), \"\\n\"; mt_srand(42, MT_RAND_MT19937); echo mt_rand(), \" \", mt_rand(), \"\\n\"; srand(7); echo rand(), \" \", rand(), \"\\n\"; echo mt_getrandmax(), \" \", getrandmax(), \" \", MT_RAND_MT19937, \"\\n\"; $r = new Random\\Randomizer(new Random\\Engine\\Mt19937(42)); echo $r->getInt(1, 100), \" \", $r->getInt(1, 100), \" \", $r->nextInt(), \" \", $r->nextInt(), \"\\n\"; echo $r->getFloat(0, 1), \" \", $r->getFloat(0, 1), \"\\n\"; echo bin2hex($r->getBytes(8)), \"\\n\"; echo bin2hex($r->getBytesFromString(\"abcdefghij\", 4)), \"\\n\"; echo implode(\",\", $r->shuffleArray([1, 2, 3, 4, 5])), \"\\n\"; echo $r->shuffleBytes(\"abcde\"), \"\\n\"; echo implode(\",\", $r->pickArrayKeys([\"a\" => 1, \"b\" => 2, \"c\" => 3, \"d\" => 4], 2)), \"\\n\"; $e = new Random\\Engine\\Mt19937(42); echo bin2hex($e->generate()), \" \", bin2hex($e->generate()), \"\\n\"; $e2 = new Random\\Engine\\Xoshiro256StarStar(42); echo bin2hex($e2->generate()), \" \", bin2hex($e2->generate()), \"\\n\"; $e3 = new Random\\Engine\\PcgOneseq128XslRr64(42); echo bin2hex($e3->generate()), \" \", bin2hex($e3->generate()), \"\\n\"; $s = new Random\\Engine\\Secure(); echo strlen($s->generate()), \" \", ($s->generate() !== \"\" ? \"nonempty\" : \"empty\"), \"\\n\"; echo strlen(random_bytes(16)), \" \", strlen(random_bytes(1)), \"\\n\"; echo (random_int(1, 10) >= 1 && random_int(1, 10) <= 10) ? \"range-ok\\n\" : \"range-bad\\n\"; $se = serialize(new Random\\Engine\\Mt19937(42)); $u = unserialize($se); echo bin2hex($u->generate()), \"\\n\"; echo (new Random\\Engine\\Mt19937(42)) instanceof Random\\Engine ? \"engine\\n\" : \"no\\n\"; echo (new Random\\Engine\\Secure()) instanceof Random\\CryptoSafeEngine ? \"crypto\\n\" : \"no\\n\"; try { (new Random\\Randomizer(new Random\\Engine\\Mt19937(1)))->getInt(10, 1); } catch (ValueError $ex) { echo \"ve:\", $ex->getMessage(), \"\\n\"; } $r2 = new Random\\Randomizer(new Random\\Engine\\Mt19937(42)); echo $r2->getInt(0, 0), \" \", $r2->getInt(-5, 5), \"\\n\";");
        assert_eq!(out, b"804318771 1710563033 2041643438\n43 68 77\n804318771 1710563033\n163870807 488206946\n2147483647 2147483647 0\n43 68 2041643438 393923207\n0.19283688926986 0.65086908404422\n66d6f02779182272\n63626867\n2,4,5,3,1\nbceda\na,b\n66dce15f b33deacb\n16c72e0c2e0b7815 7e3a116d86d90461\n5a70f57fe8727428 45b5d04eb090d1bb\n8 nonempty\n16 1\nrange-ok\n66dce15f\nengine\ncrypto\nve:Random\\Randomizer::getInt(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)\n0 2\n");
    }
}

#[test]
fn end_to_end_spl() {
    // Round 14: ext/spl (ArrayObject/ArrayIterator/SplFixedArray/
    // SplDoublyLinkedList/SplStack/SplQueue/SplMinHeap/SplMaxHeap/
    // SplHeap subclass/SplObjectStorage/SplFileInfo/SplFileObject/
    // DirectoryIterator/FilesystemIterator/FilterIterator/
    // RecursiveIteratorIterator/RegexIterator/SPL exceptions/
    // spl_object_id/spl_object_hash/iterator_to_array/
    // iterator_count/class_implements/class_parents/class_uses/
    // spl_autoload_register + real autoload dispatch). Every value
    // is from the C oracle. (SplObjectStorage::attach/contains/
    // detach are deprecated in 8.5 — the test uses the
    // offsetSet/offsetExists/offsetUnset API instead. The
    // SplFileObject foreach yields a trailing empty line at EOF.)
    std::fs::create_dir_all("/tmp/spl_e2e").unwrap();
    std::fs::write("/tmp/spl_e2e/test.txt", "line1\nline2\nline3\n").unwrap();
    std::fs::write("/tmp/spl_e2e/a.log", "x").unwrap();
    unsafe {
        let out = run_script("<?php $a = new ArrayObject([\"a\" => 1, \"b\" => 2]); echo count($a), \" \", $a[\"a\"], \" \"; $a[\"c\"] = 3; $a->append(4); echo count($a), \" \", implode(\",\", $a->getArrayCopy()), \"\\n\"; foreach ($a as $k => $v) { echo \"$k=$v;\"; } echo \"\\n\"; $it = new ArrayIterator([10, 20, 30]); echo $it->current(), \" \", $it->key(), \" \"; $it->next(); echo $it->current(), \" \"; $it->seek(2); echo $it->current(), \" \", count(iterator_to_array($it)), \"\\n\"; echo iterator_count(new ArrayIterator([1, 2, 3])), \" \", implode(\",\", iterator_to_array(new ArrayIterator([\"x\" => 1, \"y\" => 2]), true)), \"\\n\"; $f = new SplFixedArray(3); $f[0] = \"a\"; $f[1] = \"b\"; $f[2] = \"c\"; echo count($f), \" \", $f[1], \" \", implode(\",\", $f->toArray()), \" \"; $f->setSize(5); echo count($f), \" \", $f->getSize(), \"\\n\"; echo implode(\",\", SplFixedArray::fromArray([7, 8, 9])->toArray()), \"\\n\"; $l = new SplDoublyLinkedList(); $l->push(\"a\"); $l->push(\"b\"); $l->unshift(\"z\"); echo $l->top(), \" \", $l->bottom(), \" \", count($l), \" \", $l->pop(), \" \", $l->shift(), \" \", count($l), \"\\n\"; $s = new SplStack(); $s->push(1); $s->push(2); echo $s->pop(), \" \", $s->pop(), \"\\n\"; $q = new SplQueue(); $q->enqueue(1); $q->enqueue(2); echo $q->dequeue(), \" \", $q->dequeue(), \"\\n\"; $min = new SplMinHeap(); $min->insert(5); $min->insert(2); $min->insert(8); echo $min->top(), \" \", $min->extract(), \" \", $min->extract(), \" \", $min->count(), \"\\n\"; $max = new SplMaxHeap(); $max->insert(5); $max->insert(2); $max->insert(8); echo $max->top(), \" \", $max->extract(), \" \", $max->extract(), \"\\n\"; class MyHeap extends SplHeap { protected function compare($a, $b): int { return $b <=> $a; } } $h = new MyHeap(); $h->insert(3); $h->insert(1); $h->insert(2); echo $h->extract(), \" \", $h->extract(), \" \", $h->extract(), \"\\n\"; $o = new SplObjectStorage(); $x = new stdClass(); $y = new stdClass(); $o[$x] = \"data-x\"; $o[$y] = null; echo count($o), \" \", $o->offsetExists($x) ? \"y\" : \"n\", \" \", $o[$x], \" \"; $o->offsetUnset($x); echo count($o), \" \", $o->offsetExists($x) ? \"y\" : \"n\", \"\\n\"; $fi = new SplFileInfo(\"/tmp/spl_e2e/test.txt\"); echo $fi->getFilename(), \" \", $fi->getExtension(), \" \", $fi->getSize(), \" \", $fi->isFile() ? \"file\" : \"nofile\", \" \", $fi->getPath(), \"\\n\"; $fo = new SplFileObject(\"/tmp/spl_e2e/test.txt\"); echo $fo->fgets(), $fo->fgets(), $fo->eof() ? \"eof\" : \"noeof\", \"\\n\"; $fo2 = new SplFileObject(\"/tmp/spl_e2e/test.txt\"); foreach ($fo2 as $line) { echo trim($line), \"|\"; } echo \"\\n\"; $d = new DirectoryIterator(\"/tmp/spl_e2e\"); $names = []; foreach ($d as $ff) { if (!$ff->isDot()) $names[] = $ff->getFilename(); } sort($names); echo implode(\",\", $names), \"\\n\"; $f2 = new FilesystemIterator(\"/tmp/spl_e2e\", FilesystemIterator::SKIP_DOTS); $n2 = []; foreach ($f2 as $ff) { $n2[] = $ff->getFilename(); } sort($n2); echo implode(\",\", $n2), \"\\n\"; class EvenFilter extends FilterIterator { public function accept(): bool { return $this->current() % 2 === 0; } } echo implode(\",\", iterator_to_array(new EvenFilter(new ArrayIterator([1, 2, 3, 4])), false)), \"\\n\"; $ri = new RecursiveIteratorIterator(new RecursiveArrayIterator([\"a\" => [1, 2], \"b\" => 3]), RecursiveIteratorIterator::LEAVES_ONLY); $vals = []; foreach ($ri as $v) { $vals[] = $v; } echo implode(\",\", $vals), \"\\n\"; $rxi = new RegexIterator(new ArrayIterator([\"foo1\", \"bar\", \"foo2\"]), \"/^foo/\"); echo implode(\",\", iterator_to_array($rxi, false)), \"\\n\"; echo (new LogicException(\"x\")) instanceof Exception ? \"logic\\n\" : \"no\\n\"; try { throw new InvalidArgumentException(\"bad arg\"); } catch (InvalidArgumentException $e) { echo \"caught:\", $e->getMessage(), \"\\n\"; } $o2 = new stdClass(); echo is_int(spl_object_id($o2)) && spl_object_id($o2) > 0 ? \"id-ok \" : \"id-bad\"; echo strlen(spl_object_hash($o2)) === 32 ? \"hash-ok\\n\" : \"hash-bad\\n\"; echo implode(\",\", class_implements(new ArrayObject())), \"\\n\"; echo implode(\",\", class_parents(new SplStack())), \"\\n\"; echo count(class_uses(new ArrayObject())), \"\\n\"; spl_autoload_register(function($c) { if ($c === \"LazyClass\") { eval(\"class LazyClass { public function hi() { return 42; } }\"); } }); echo class_exists(\"LazyClass\") ? \"exists \" : \"missing \"; $lc = new LazyClass(); echo $lc->hi(), \"\\n\"; echo count(spl_autoload_functions()), \"\\n\";");
        assert_eq!(out, b"2 1 4 1,2,3,4\na=1;b=2;c=3;0=4;\n10 0 20 30 3\n3 1,2\n3 b a,b,c 5 5\n7,8,9\nb z 3 b z 1\n2 1\n1 2\n2 2 5 1\n8 8 5\n1 2 3\n2 y data-x 1 n\ntest.txt txt 18 file /tmp/spl_e2e\nline1\nline2\nnoeof\nline1|line2|line3||\na.log,test.txt\na.log,test.txt\n2,4\n1,2,3\nfoo1,foo2\nlogic\ncaught:bad arg\nid-ok hash-ok\nIteratorAggregate,Traversable,ArrayAccess,Serializable,Countable\nSplDoublyLinkedList\n0\nexists 42\n1\n");
    }
}

#[test]
fn end_to_end_reflection() {
    // Round 14: ext/reflection (ReflectionClass/ReflectionFunction/
    // ReflectionMethod/ReflectionParameter/ReflectionProperty/
    // ReflectionClassConstant/ReflectionEnum/ReflectionAttribute/
    // closures, union/nullable types, createFromMethodName,
    // getClosure/invoke, and the ReflectionException error paths).
    // Every value is from the C oracle (tmp/reflection_e2e.php).
    // Not exercised: getFileName/getStartLine/getEndLine (the
    // harness compiles as test.php, the oracle ran a real file),
    // ReflectionProperty::setAccessible (deprecated in 8.5),
    // ReflectionExtension (the harness does not register extension
    // modules).
    unsafe {
        let out = run_script("<?php\n// --- user class ---\nclass Animal {\n    public const KINGDOM = 'Animalia';\n    public string $name = 'generic';\n    protected int $legs = 4;\n    private static int $count = 0;\n    public function __construct(string $name = 'x', int $legs = 4) { $this->name = $name; $this->legs = $legs; }\n    public function speak(): string { return '...'; }\n    protected function walk(): void {}\n    public static function make(string $n): static { return new static($n); }\n    final public function id(): int { return 42; }\n}\nclass Dog extends Animal implements JsonSerializable {\n    public function speak(): string { return 'woof'; }\n    public function jsonSerialize(): mixed { return ['name' => $this->name]; }\n    public function fetch(int $a, string $b = 'd', ...$rest): int { return $a; }\n}\n#[MyAttr('hello')]\nclass WithAttr {\n    #[MyAttr(7)]\n    public function m(#[MyAttr] int $x = 3): void {}\n}\n#[Attribute]\nclass MyAttr {\n    public function __construct(public mixed $v = null) {}\n}\nenum Suit: string {\n    case Hearts = 'H';\n    case Spades = 'S';\n}\nfunction add(int $a, int|float $b, string $c = 'z'): int { return $a + (int)$b; }\nfunction greet(?string $name = null): ?string { return $name; }\n\n$rc = new ReflectionClass('Dog');\necho $rc->getName(), ' ', $rc->getShortName(), ' ', ($rc->isSubclassOf('Animal') ? 1 : 0), ' ', ($rc->isAbstract() ? 1 : 0), ' ', ($rc->isFinal() ? 1 : 0), \"\\n\";\necho $rc->getParentClass()->getName(), ' ', implode(',', array_map(fn($i) => $i->getName(), $rc->getInterfaces())), \"\\n\";\n$methods = array_map(fn($m) => $m->getName(), $rc->getMethods());\nsort($methods);\necho implode(',', $methods), \"\\n\";\n$pub = array_map(fn($m) => $m->getName(), $rc->getMethods(ReflectionMethod::IS_PUBLIC));\nsort($pub);\necho implode(',', $pub), \"\\n\";\n$props = array_map(fn($p) => $p->getName(), $rc->getProperties());\nsort($props);\necho implode(',', $props), \"\\n\";\necho $rc->getConstant('KINGDOM'), ' ', json_encode($rc->getConstants()), \"\\n\";\necho $rc->hasMethod('speak') ? 1 : 0, ' ', $rc->hasProperty('legs') ? 1 : 0, ' ', $rc->hasConstant('KINGDOM') ? 1 : 0, \"\\n\";\necho $rc->getConstructor()->getName(), ' ', $rc->getConstructor()->getNumberOfParameters(), ' ', $rc->getConstructor()->getNumberOfRequiredParameters(), \"\\n\";\n$dog = $rc->newInstance('Rex', 4);\necho $dog->speak(), ' ', $rc->getProperty('name')->getValue($dog), \"\\n\";\n$rp = $rc->getProperty('legs');\necho $rp->isProtected() ? 1 : 0, ' ', $rp->getType(), ' ', $rp->isStatic() ? 1 : 0, \"\\n\";\n$rp->setValue($dog, 3);\necho $rp->getValue($dog), \"\\n\";\n$rm = $rc->getMethod('speak');\necho $rm->getDeclaringClass()->getName(), ' ', $rm->isPublic() ? 1 : 0, ' ', $rm->isStatic() ? 1 : 0, ' ', $rm->getReturnType(), ' ', $rm->getModifiers(), \"\\n\";\necho $rm->invoke($dog), ' ', $rm->invokeArgs($dog, []), \"\\n\";\n$rm2 = ReflectionMethod::createFromMethodName('Dog::fetch');\necho $rm2->getName(), ' ', $rm2->getNumberOfParameters(), ' ', $rm2->isVariadic() ? 1 : 0, \"\\n\";\n$cl = $rm2->getClosure($dog);\necho $cl(5), \"\\n\";\n$rf = new ReflectionFunction('add');\necho $rf->getName(), ' ', $rf->isUserDefined() ? 1 : 0, ' ', $rf->isInternal() ? 1 : 0, ' ', $rf->getReturnType(), ' ', $rf->getNumberOfParameters(), ' ', $rf->getNumberOfRequiredParameters(), \"\\n\";\necho $rf->invoke(1, 2), ' ', $rf->invoke(1, 2.5, 'q'), \"\\n\";\nforeach ($rf->getParameters() as $p) {\n    echo $p->getName(), ':', $p->getType(), ':', ($p->isOptional() ? 1 : 0), ':', ($p->isDefaultValueAvailable() ? var_export($p->getDefaultValue(), true) : 'nodefault'), ':', ($p->isPassedByReference() ? 1 : 0), \"\\n\";\n}\n$rp2 = new ReflectionParameter('add', 'b');\necho $rp2->getName(), ' ', $rp2->getType(), ' ', $rp2->getPosition(), \"\\n\";\n$rp3 = new ReflectionParameter(['Dog', 'fetch'], 2);\necho $rp3->getName(), ' ', ($rp3->isVariadic() ? 1 : 0), ' ', $rp3->getType(), \"\\n\";\n$rp4 = new ReflectionParameter('greet', 0);\necho $rp4->getName(), ' ', $rp4->getType(), ' ', ($rp4->allowsNull() ? 1 : 0), \"\\n\";\n$rfi = new ReflectionFunction('strlen');\necho $rfi->isInternal() ? 1 : 0, ' ', $rfi->getName(), ' ', $rfi->getParameters()[0]->getName(), ' ', $rfi->getParameters()[0]->getType(), \"\\n\";\n$rc2 = new ReflectionClass('WithAttr');\necho count($rc2->getAttributes()), ' ', $rc2->getAttributes()[0]->getName(), ' ', $rc2->getAttributes()[0]->getArguments()[0], \"\\n\";\necho $rc2->getMethod('m')->getAttributes()[0]->getArguments()[0], \"\\n\";\n$re = new ReflectionEnum('Suit');\necho $re->isBacked() ? 1 : 0, ' ', $re->getBackingType(), ' ', implode(',', array_map(fn($c) => $c->getName() . '=' . $c->getBackingValue(), $re->getCases())), \"\\n\";\n$rcc = new ReflectionClassConstant('Dog', 'KINGDOM');\necho $rcc->getName(), ' ', $rcc->getValue(), ' ', $rcc->isPublic() ? 1 : 0, \"\\n\";\n$rfc = new ReflectionFunction(fn($x) => $x * 2);\necho $rfc->isClosure() ? 1 : 0, ' ', $rfc->invoke(21), ' ', $rfc->getClosure()(3), \"\\n\";\n$rp5 = new ReflectionParameter($rfc->getClosure(), 0);\necho $rp5->getName(), ' ', ($rp5->isOptional() ? 1 : 0), \"\\n\";\ntry { new ReflectionClass('NoSuchClass'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionFunction('no_such_fn'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionMethod('Dog', 'nope'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionParameter('add', 'zzz'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionParameter('add', 9); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\necho (new ReflectionClass('Dog'))->getMethod('make')->isStatic() ? 1 : 0, \"\\n\";\necho (new ReflectionClass('Animal'))->getMethod('id')->isFinal() ? 1 : 0, \"\\n\";\necho (new ReflectionClass('Animal'))->getMethod('walk')->isProtected() ? 1 : 0, \"\\n\";\n");
        assert_eq!(out, b"Dog Dog 1 0 0\nAnimal JsonSerializable\n__construct,fetch,id,jsonSerialize,make,speak,walk\n__construct,fetch,id,jsonSerialize,make,speak\nlegs,name\nAnimalia {\"KINGDOM\":\"Animalia\"}\n1 1 1\n__construct 2 0\nwoof Rex\n1 int 0\n3\nDog 1 0 string 1\nwoof woof\nfetch 3 1\n5\nadd 1 0 int 3 2\n3 3\na:int:0:nodefault:0\nb:int|float:0:nodefault:0\nc:string:1:'z':0\nb int|float 1\nrest 1 \nname ?string 1\n1 strlen string string\n1 MyAttr hello\n7\n1 string Hearts=H,Spades=S\nKINGDOM Animalia 1\n1 42 6\nx 0\nRE:Class \"NoSuchClass\" does not exist\nRE:Function no_such_fn() does not exist\nRE:Method Dog::nope() does not exist\nRE:The parameter specified by its name could not be found\nRE:The parameter specified by its offset could not be found\n1\n1\n1\n");
    }
}

#[test]
fn end_to_end_ticks_tmpfile() {
    // Round 14 (rest): main/php_ticks.c (declare(ticks=1) +
    // register_tick_function/unregister_tick_function — the
    // executor calls php_run_ticks via the ticks_function hook)
    // and main/php_open_temporary_file.c (tmpfile()/tempnam() —
    // the real php_open_temporary_fd_ex replaces the shim stub).
    // Every value is from the C oracle (tmp/ticks_tmpfile_e2e.php).
    // The tempnam name itself is random, so only its prefix and
    // length are asserted.
    unsafe {
        let out = run_script("<?php\ndeclare(ticks=1);\n$count = 0;\nregister_tick_function(function() use (&$count) { $count++; });\n$a = 1;\n$b = 2;\nfor ($i = 0; $i < 3; $i++) { $a += $i; }\necho \"ticks:$count\\n\";\nunregister_tick_function(function() {});\nregister_tick_function('tick_fn');\nfunction tick_fn() { global $tc2; $tc2++; }\n$tc2 = 0;\n$x = 1; $x = 2; $x = 3;\necho \"ticks2:$tc2\\n\";\n$c = tmpfile();\nfwrite($c, \"hello-tmp\");\nrewind($c);\necho fgets($c), \"\\n\";\necho ftell($c), \"\\n\";\nfclose($c);\n$p = tempnam(sys_get_temp_dir(), 'rt14');\necho (substr(basename($p), 0, 4) === 'rt14' ? 'prefix-ok' : 'prefix-bad'), ' ', (strlen(basename($p)) > 4 ? 'len-ok' : 'len-bad'), \"\\n\";\nfile_put_contents($p, \"data123\");\necho file_get_contents($p), \" \", filesize($p), \"\\n\";\nunlink($p);\necho file_exists($p) ? \"still\\n\" : \"gone\\n\";\n");
        assert_eq!(out, b"ticks:7\nticks2:8\nhello-tmp\n9\nprefix-ok len-ok\ndata123 7\ngone\n");
    }
}

#[test]
fn end_to_end_property_hooks() {
    // Round 14 (rest): Zend/zend_property_hooks.c — property hooks
    // (PHP 8.4 get/set hooks on a virtual property, plus
    // ReflectionProperty::hasHooks/getHooks/isVirtual). Every value
    // is from the C oracle (tmp/hooks_probe.php). The class is
    // deliberately named C — the same name as the class in
    // end_to_end_json_minit_classes_constants — so this test also
    // covers the MAP_PTR_LAST_BASE ce-cache fix: without the
    // per-request map_ptr_last truncation, `new C()` here returned
    // the json test's stale class (no hooks).
    unsafe {
        let out = run_script("<?php\nclass C {\n    public string $name = 'a';\n    public string $upper {\n        get { return strtoupper($this->name); }\n        set (string $v) { $this->name = strtolower($v); }\n    }\n}\n$c = new C();\necho $c->upper, \"\\n\";\n$c->upper = 'HELLO';\necho $c->name, \"\\n\";\necho $c->upper, \"\\n\";\n$rp = new ReflectionProperty('C', 'upper');\necho $rp->hasHooks() ? 1 : 0, ' ', $rp->getHooks()['get'] ? 'get' : 'noget', ' ', $rp->getHooks()['set'] ? 'set' : 'noset', \"\\n\";\necho $rp->isVirtual() ? 1 : 0, \"\\n\";\n");
        assert_eq!(out, b"A\nhello\nHELLO\n1 get set\n1\n");
    }
}

// ---------------------------------------------------------------------------
// Round 15: opcache e2e — the 14 non-JIT opcache TUs landed this round;
// the harness registers the extension's function table + ini table
// but does NOT start the accelerator (no zm_startup_opcache: it would
// call zend_jit_init, an abort stub while the JIT TUs are untranslated,
// and hook zend_compile_file). Expected outputs are from the C oracle
// with default settings (opcache.enable_cli=0): the API functions all
// report the dormant accelerator.
// ---------------------------------------------------------------------------

#[test]
fn end_to_end_opcache_dormant_api() {
    unsafe {
        let out = run_script("<?php var_dump(opcache_get_status()); var_dump(opcache_reset()); var_dump(opcache_is_script_cached(\"/tmp/nonexistent.php\")); var_dump(opcache_invalidate(\"/tmp/nonexistent.php\")); var_dump(opcache_jit_blacklist(function() {}));");
        assert_eq!(out, b"bool(false)\nbool(false)\nbool(false)\nbool(false)\nNULL\n");
    }
}

#[test]
fn end_to_end_opcache_get_configuration() {
    unsafe {
        let out = run_script("<?php $c = opcache_get_configuration(); echo $c[\"directives\"][\"opcache.enable\"] ? \"enable-1\" : \"enable-0\", \"\\n\"; echo $c[\"directives\"][\"opcache.enable_cli\"] ? \"cli-1\" : \"cli-0\", \"\\n\"; echo $c[\"directives\"][\"opcache.memory_consumption\"], \"\\n\"; echo $c[\"directives\"][\"opcache.jit\"], \"\\n\"; echo $c[\"version\"][\"version\"], \" \", $c[\"version\"][\"opcache_product_name\"], \"\\n\"; echo count($c[\"blacklist\"]), \"\\n\"; echo count($c[\"directives\"]), \"\\n\";");
        assert_eq!(out, b"enable-1\ncli-0\n134217728\ndisable\n8.5.14-dev Zend OPcache\n0\n54\n");
    }
}

#[test]
fn end_to_end_opcache_compile_file_not_started() {
    unsafe {
        let out = run_script("<?php $msgs = []; set_error_handler(function($no, $str) use (&$msgs) { $msgs[] = $str; return true; }); var_dump(opcache_compile_file(\"/tmp/nonexistent.php\")); echo $msgs[0], \"\\n\";");
        assert_eq!(out, b"bool(false)\nZend OPcache has not been properly started, can't compile file\n");
    }
}

// ---------------------------------------------------------------------------
// Round 15: fiber e2e — make_fcontext/jump_fcontext are no longer abort
// stubs: build.rs assembles php-src's own Zend/asm/*.S files and links
// them (the C build compiles exactly these files), and gen-shim.py
// excludes both symbols (ASM set). Expected outputs are from the C
// oracle (tmp/fiber_probe.php).
// ---------------------------------------------------------------------------

#[test]
fn end_to_end_fiber_suspend_resume() {
    unsafe {
        let out = run_script("<?php $f = new Fiber(function(): void { echo \"in fiber\\n\"; $v = Fiber::suspend(\"susp\"); echo \"resumed:$v\\n\"; }); echo \"start:\", $f->start(), \"\\n\"; echo \"resume:\", $f->resume(\"back\"), \"\\n\"; echo \"done:\", $f->isTerminated() ? \"yes\" : \"no\", \"\\n\";");
        assert_eq!(out, b"start:in fiber\nsusp\nresume:resumed:back\n\ndone:yes\n");
    }
}

#[test]
fn end_to_end_fiber_values_and_return() {
    unsafe {
        let out = run_script("<?php $f = new Fiber(function(): int { $v = Fiber::suspend(1); $w = Fiber::suspend($v + 1); return $w + 1; }); echo \"s1:\", $f->start(), \"\\n\"; echo \"s2:\", $f->resume(10), \"\\n\"; echo \"s3:\", $f->resume(20), \"\\n\"; echo \"ret:\", $f->getReturn(), \" term:\", $f->isTerminated() ? 1 : 0, \"\\n\";");
        assert_eq!(out, b"s1:1\ns2:11\ns3:\nret:21 term:1\n");
    }
}

#[test]
fn end_to_end_fiber_exception() {
    unsafe {
        let out = run_script("<?php $g = new Fiber(function(): void { throw new Exception(\"boom-fiber\"); }); try { $g->start(); echo \"no-throw\\n\"; } catch (Exception $e) { echo \"caught:\", $e->getMessage(), \"\\n\"; } echo \"g-term:\", $g->isTerminated() ? 1 : 0, \"\\n\"; $h = new Fiber(function(): string { return \"hi\"; }); echo \"h-start:\", $h->start(), \" ret:\", $h->getReturn(), \"\\n\";");
        assert_eq!(out, b"caught:boom-fiber\ng-term:1\nh-start: ret:hi\n");
    }
}

#[test]
fn end_to_end_lazy_objects_ghost() {
    // Round 15: Zend/zend_lazy_objects.c (860 lines) landed in an
    // earlier round and ReflectionClass::newLazyGhost/newLazyProxy
    // came with ext/reflection (round 14); this is the first e2e
    // proof they work. Expected output from the C oracle.
    unsafe {
        let out = run_script("<?php class Foo { public $x = 1; public function getX() { return $this->x; } } $ref = new ReflectionClass(Foo::class); $obj = $ref->newLazyGhost(function($o) { $o->x = 42; }); echo \"uninit-before:\", $ref->isUninitializedLazyObject($obj) ? 1 : 0, \"\\n\"; echo \"lazy:\", $obj->x, \"\\n\"; echo \"getX:\", $obj->getX(), \"\\n\"; echo \"uninit-after:\", $ref->isUninitializedLazyObject($obj) ? 1 : 0, \"\\n\";");
        assert_eq!(out, b"uninit-before:1\nlazy:42\ngetX:42\nuninit-after:0\n");
    }
}
