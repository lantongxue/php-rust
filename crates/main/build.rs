//! Emit PHP_C2RUST_BUILD_DATE for main_main.rs (phpinfo build
//! date), same logic as the root build.rs emit_build_date;
//! moved with main/ into this crate on the pure-Rust line
//! (round 12). build_date.rs is copied verbatim from
//! build_support/ at the workspace root.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "build_support/build_date.rs"]
mod build_date;

fn main() {
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    let seconds = match std::env::var("SOURCE_DATE_EPOCH") {
        Ok(value) => value.parse::<u64>().expect("SOURCE_DATE_EPOCH must be nonnegative Unix seconds"),
        Err(std::env::VarError::NotPresent) => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before the Unix epoch")
            .as_secs(),
        Err(error) => panic!("invalid SOURCE_DATE_EPOCH: {error}"),
    };
    let date = build_date::format_utc(seconds).expect("cannot format PHP_BUILD_DATE");
    println!("cargo:rustc-env=PHP_C2RUST_BUILD_DATE={date}");
    println!(
        "cargo:rerun-if-changed={}",
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src").display()
    );
}
