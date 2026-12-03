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
//!
//! (Round 20: the zlib link for mysqlnd's compress/uncompress moved
//! to crates/ext/build.rs with the mysqlnd modules.)
//!
//! Assembles the two Boost.Context fcontext primitives (round 15:
//! Zend/asm/make_x86_64_sysv_elf_gas.S + jump_x86_64_sysv_elf_gas.S
//! from php-src) and links the objects. c2rust cannot translate asm,
//! and the C build compiles exactly these files; the fibers
//! translation (Zend/zend_fibers.c) calls make_fcontext/jump_fcontext
//! with the plain SysV ABI (16-byte boost_context_data returned in
//! RAX:RDX — verified against the C oracle's disassembly), so the
//! assembled objects link straight in. gen-shim.py excludes both
//! symbols from the abort-stub list (ASM set). x86_64 SysV ELF only.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rustc-link-lib=pcre2-8");

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let php_src = manifest_dir.join("..").join("php-src");
    let asm_dir = php_src.join("Zend").join("asm");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    for name in ["make_x86_64_sysv_elf_gas", "jump_x86_64_sysv_elf_gas"] {
        let src = asm_dir.join(format!("{name}.S"));
        assert!(
            src.exists(),
            "fcontext asm source missing: {} (php-src is the read-only reference; do not move it)",
            src.display()
        );
        println!("cargo:rerun-if-changed={}", src.display());
        let obj = out_dir.join(format!("{name}.o"));
        let status = Command::new("cc")
            .arg("-c")
            .arg(&src)
            .arg("-o")
            .arg(&obj)
            .status()
            .expect("failed to run cc (build-essential) to assemble the fcontext sources");
        assert!(
            status.success(),
            "assembling {} failed",
            src.display()
        );
        println!("cargo:rustc-link-arg={}", obj.display());
    }
}
