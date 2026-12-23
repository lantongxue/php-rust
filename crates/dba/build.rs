//! Build script for php-c2rust-dba: native link lines for
//! ext/dba, moved here from crates/ext/build.rs on the
//! pure-Rust line (round 11) so each extension crate carries
//! its own native dependency, mainstream Rust workspace style.
//! The oracle links the same libraries; LIBRARY_PATH carries
//! the local symlink dir when dev symlinks are missing.

fn main() {
    println!("cargo:rustc-link-lib=gdbm");
    println!("cargo:rustc-link-lib=dbm");
    println!("cargo:rustc-link-lib=ndbm");
    println!("cargo:rustc-link-lib=db-5.3");
    println!("cargo:rustc-link-lib=tokyocabinet");
    println!("cargo:rustc-link-lib=lmdb");
}
