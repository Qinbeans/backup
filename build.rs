//! Puts backup.manifest into the program on Windows. It makes the engine read paths as UTF-8:
//! without it, nothing is found in a folder with an é in its name.
//!
//! And it gives the game as large a stack there as it has on Linux. Windows would give it 1 MB, and a raid
//! with others needs more: it closed at the start of one.

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=backup.manifest");
    let target = |part| env::var(format!("CARGO_CFG_TARGET_{part}")).unwrap_or_default();
    if target("OS") == "windows" && target("ENV") == "msvc" {
        let root = env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo::rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo::rustc-link-arg-bins=/MANIFESTINPUT:{root}/backup.manifest");
        println!("cargo::rustc-link-arg-bins=/STACK:8388608");
    }
}
