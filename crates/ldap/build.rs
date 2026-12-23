//! Build script for php-c2rust-ldap: native link lines for
//! ext/ldap, moved here from crates/ext/build.rs on the
//! pure-Rust line (round 11) so each extension crate carries
//! its own native dependency, mainstream Rust workspace style.
//! The oracle links the same libraries; LIBRARY_PATH carries
//! the local symlink dir when dev symlinks are missing.

fn main() {
    println!("cargo:rustc-link-lib=ldap");
    println!("cargo:rustc-link-lib=lber");
    println!("cargo:rustc-link-lib=sasl2");
}
