//! Round 551: the php-fpm SAPI binary (sapi/fpm/fpm/fpm_main.c
//! main()), translated mechanically with c2rust into
//! crates/fpm like the extension crates; this bin target is
//! the thin entry point mirroring sapi/fpm/php-fpm next to
//! sapi/cli/php. The translated main() is
//! `php_c2rust_fpm::fpm_main::fpm_main_entry` (c2rust's
//! `pub fn main()` wrapper renamed in the round-551 fixup so
//! it does not collide with this bin's own main); it drives
//! the real php_module_startup / php_request_startup path in
//! main_main.rs with the FPM SAPI module struct and the
//! cgi-fcgi module entry from the translated fpm_main.c,
//! exactly as upstream.

// Keep the main crate's rlib on the link line: the translated
// FPM TUs call engine/PHP symbols (php_module_startup,
// fcgi_accept_request, ...) that live there, resolved by the
// linker exactly like the C SAPI links against libphp.
use php_c2rust as _;

fn main() {
    php_c2rust::register_zend_test_provider();
    // Real php_module_startup path (see main_sapi.rs): MINIT
    // Once guards that exist for the harness's per-request
    // re-MINIT must not skip re-initialisation, and the ext
    // MINITs restore their REGISTER_INI_ENTRIES/GINIT under
    // this flag (round 551 ini-surface restoration).
    {
        php_c2rust::main_sapi::PHP_C2RUST_REAL_STARTUP.set(true);
    }
    php_c2rust_fpm::fpm_main::fpm_main_entry();
}
