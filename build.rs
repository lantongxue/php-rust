//! Build script for php-c2rust.
//!
//! Links PCRE2 10.44 from ~/.local/pcre2 (round 22: built from the
//! official pcre2-10.44 tarball — the system libpcre2-8 is 10.42 and
//! Ubuntu noble has no newer apt version, but the oracle links the
//! bundled pcre2lib 10.44 and the caseless-restrict test needs the
//! PCRE2_EXTRA_CASELESS_RESTRICT option added in 10.43). The
//! transpile declares the bundled renames (php_pcre2_*), each mapped
//! with #[link_name] to pcre2_*_8 in fixup-ext_pcre.py; this
//! directive makes the linker resolve them from -lpcre2-8. The
//! link-search path puts ~/.local/pcre2/lib ahead of the system
//! library dirs, and the rpath bakes the same directory into every
//! final binary so it finds the 10.44 .so at runtime with no
//! LD_LIBRARY_PATH needed.
//! NOTE: ~/.local/pcre2 survives runtime restarts (home dir is
//! persistent); if the directory is ever deleted, rebuild PCRE2
//! 10.44 from ~/.local/src/pcre2-10.44 (see build-r22-pcre2*.log)
//! and re-run cargo build.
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
    // Round 22: PCRE2 10.44 from ~/.local/pcre2 (see header comment).
    // The .so symlink must exist or -lpcre2-8 fails to resolve.
    let home = std::env::var("HOME").expect("HOME must be set to find ~/.local/pcre2");
    let pcre2_lib = PathBuf::from(&home).join(".local").join("pcre2").join("lib");
    let pcre2_so = pcre2_lib.join("libpcre2-8.so");
    assert!(
        pcre2_so.exists(),
        "PCRE2 10.44 not found at {} — rebuild it from ~/.local/src/pcre2-10.44 (see build-r22-pcre2*.log)",
        pcre2_so.display()
    );
    println!("cargo:rustc-link-search=native={}", pcre2_lib.display());
    println!("cargo:rustc-link-lib=pcre2-8");
    // Round 514: system libargon2 for ext/standard/password.c
    // (libargon2-dev 20190702 installed via apt, .deb in
    // tmp/r514/debs; oracle rebuilt --with-password-argon2
    // links -largon2 the same way). HAVE_ARGON2LIB in the
    // re-transpiled password module needs argon2_hash/verify/
    // encodedlen/error_message.
    println!("cargo:rustc-link-lib=argon2");
    // Round 617: system libevent 2.1 for PECL event 4.0.2
    // (crates/event; core/extra/openssl per config.m4 defaults,
    // libevent-dev installed via apt on the VPS build machine,
    // the C oracle event.so links the same three libraries).
    println!("cargo:rustc-link-lib=event_core");
    println!("cargo:rustc-link-lib=event_extra");
    println!("cargo:rustc-link-lib=event_openssl");
    // Bake the library dir into the binary so it runs without
    // LD_LIBRARY_PATH (propagates to every final binary/test binary
    // that depends on this crate, like the fcontext objects below).
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", pcre2_lib.display());
    // Round 519 (H6): export the Zend/PHP internal symbol surface
    // in .dynsym like the C build (-rdynamic via libtool), so real
    // shared extensions (e.g. PHPStan turbo .so, which needs
    // mul_function) can load. Measured before: oracle 5,396 dynsym
    // symbols, php-rust 0.
    println!("cargo:rustc-link-arg=-Wl,--export-dynamic");
    println!("cargo:rerun-if-changed={}", pcre2_so.display());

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

    // Round 29: C's `php_build_date` is `__DATE__ " " __TIME__` — the
    // date/time main.c was compiled (main/main.c:105). The c2rust
    // transpile froze the transpile-time date ("Dec  1 2026 18:30:25"),
    // so phpinfo() and the PHP_BUILD_DATE constant reported a stale
    // date — the only output difference left in the 150 both-fail
    // .phpt tests (phpinfo2, phpinfo-header-anchors). Emit the
    // current build time in exactly the __DATE__/__TIME__ shape
    // ("Mmm dd yyyy HH:MM:SS", 20 chars, day space-padded) so
    // main_main.rs can use it. `LC_ALL=C` pins the English month
    // abbreviation. `rerun-if-changed=src` makes the date refresh
    // whenever the crate rebuilds (without it cargo would reuse the
    // cached env value from the first build after this change).
    let date_out = Command::new("date")
        .env("LC_ALL", "C")
        .arg("+%b %e %Y %H:%M:%S")
        .output()
        .expect("failed to run `date` for PHP_C2RUST_BUILD_DATE");
    assert!(
        date_out.status.success(),
        "`date` failed while computing PHP_C2RUST_BUILD_DATE"
    );
    let build_date = String::from_utf8(date_out.stdout)
        .expect("`date` output was not UTF-8")
        .trim_end_matches(['\n', '\r'])
        .to_string();
    assert_eq!(
        build_date.len(),
        20,
        "PHP_C2RUST_BUILD_DATE must be exactly 20 chars (\"Mmm dd yyyy HH:MM:SS\"), got {build_date:?}"
    );
    println!("cargo:rustc-env=PHP_C2RUST_BUILD_DATE={build_date}");
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("src").display()
    );
}
