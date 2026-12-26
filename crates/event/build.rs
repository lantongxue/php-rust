//! Build script for php-c2rust-event.
//!
//! Round 617: system libevent 2.1 for PECL event 4.0.2
//! (core/extra/openssl per config.m4 defaults; the C oracle
//! event.so links the same three libraries). Pure line keeps
//! native link lines in the extension crate, not root build.rs.

fn main() {
    println!("cargo:rustc-link-lib=event_core");
    println!("cargo:rustc-link-lib=event_extra");
    println!("cargo:rustc-link-lib=event_openssl");
}
