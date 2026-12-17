//! Build script for php-c2rust-redis.
//!
//! Round 525: system libzstd + liblz4 for phpredis compression
//! (oracle built --enable-redis-zstd --with-libzstd=... and
//! --enable-redis-lz4 --with-liblz4=... links -lzstd -llz4 the
//! same way; libzstd-dev/liblz4-dev headers from apt debs).
//! LZF needs no system library: phpredis's bundled liblzf
//! submodule (lzf_c.c/lzf_d.c) is translated in this crate,
//! exactly as the oracle build compiles it in.

fn main() {
    println!("cargo:rustc-link-lib=zstd");
    println!("cargo:rustc-link-lib=lz4");
}
