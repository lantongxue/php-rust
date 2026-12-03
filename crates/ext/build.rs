//! Build script for php-c2rust-ext.
//!
//! Links the system zlib (round 20: ext/mysqlnd's protocol frame
//! codec uses compress/uncompress for the compressed protocol;
//! the oracle links -lz the same way). The directive propagates to
//! every final binary that depends on this crate. zlib1g-dev is
//! installed; if linking fails after a restart, reinstall it.

fn main() {
    println!("cargo:rustc-link-lib=z");
}
