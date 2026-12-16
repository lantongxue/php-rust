//! Build script for php-c2rust-intl.
//!
//! Round 518: system ICU 74 for ext/intl stage 1 (libicu-dev
//! installed; oracle --enable-intl links -licui18n -licuuc the
//! same way). ext/intl's own C++ is translated to Rust, never
//! compiled/linked as-is; only the ICU system library's C API
//! is bound, like other system libraries.

fn main() {
    println!("cargo:rustc-link-lib=icuuc");
    println!("cargo:rustc-link-lib=icui18n");
}
