//! Build script for php-c2rust.
//!
//! Links the system libpcre2-8 (round 14: ext/pcre links the system
//! PCRE2 instead of php-src's bundled pcre2lib — PHP's own configure
//! offers the same choice via --with-pcre-regex). The transpile
//! declares the bundled renames (php_pcre2_*), each mapped with
//! #[link_name] to pcre2_*_8 in fixup-ext_pcre.py; this directive
//! makes the linker resolve them from -lpcre2-8.
//! NOTE: libpcre2-dev is apt-installed and may vanish on a runtime
//! restart (the .so symlink lives in -dev); reinstall it if linking
//! fails after a restart.

fn main() {
    println!("cargo:rustc-link-lib=pcre2-8");
}
