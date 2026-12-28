//! Stamps the tools with a hash of the engine code that grows men
//! (`AFM_GROWTH_HASH`): the test league keeps the classes its men come from on
//! disk (`league_men.rs`), and only an engine that grows the same men may read
//! them back. The games, the world, the calendar and the tests are left out,
//! so an engine lane reads its men again after each build; what growth takes
//! from there, and from the data files, shows in the small class
//! `league_men.rs` grows to check.

use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| !["game", "world", "calendar", "tests"].iter().any(|x| n == *x)) {
                files(&p, out);
            }
        } else {
            out.push(p);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let engine = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../afm-engine");
    let mut all = Vec::new();
    files(&engine.join("src"), &mut all);
    println!("cargo:rerun-if-changed={}", engine.join("src").display());
    all.sort();
    // What is kept of a class, and how, is part of it.
    all.push(PathBuf::from("src/league_men.rs"));
    println!("cargo:rerun-if-changed=src/league_men.rs");
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for p in all {
        let name = p.strip_prefix(&engine).unwrap_or(&p).to_string_lossy().into_owned();
        for b in name.into_bytes().into_iter().chain(std::fs::read(&p).unwrap_or_default()) {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!("cargo:rustc-env=AFM_GROWTH_HASH={h:016x}");
}
