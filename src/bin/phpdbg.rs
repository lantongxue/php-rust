//! Round 550: the phpdbg SAPI binary (sapi/phpdbg/phpdbg.c
//! main()), translated mechanically with c2rust into
//! crates/phpdbg like the extension crates; this bin target is
//! the thin entry point mirroring sapi/phpdbg/phpdbg next to
//! sapi/cli/php. The translated main() is
//! `php_c2rust_phpdbg::phpdbg::phpdbg_main_entry` (c2rust's
//! `pub fn main()` wrapper renamed in the round-550 fixup so
//! it does not collide with this bin's own main); it drives
//! the real php_module_startup / php_request_startup path in
//! main_main.rs with the phpdbg SAPI module struct and module
//! entry from the translated phpdbg.c, exactly as upstream.

// Keep the main crate's rlib on the link line: the translated
// phpdbg TUs call engine/PHP symbols (php_module_startup,
// zend_execute_ex.get(), ...) that live there, resolved by the
// linker exactly like the C SAPI links against libphp.
use php_c2rust as _;

fn main() {
    php_c2rust::register_zend_test_provider();
    // Real php_module_startup path (see main_sapi.rs): MINIT
    // Once guards that exist for the harness's per-request
    // re-MINIT must not skip re-initialisation across phpdbg's
    // cleaning-restart MSHUTDOWN+MINIT cycles.
    {
        php_c2rust::main_sapi::PHP_C2RUST_REAL_STARTUP.set(true);
    }
    php_c2rust_phpdbg::phpdbg::phpdbg_main_entry();
}
