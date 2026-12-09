//! The Mac patches workflow's patch maker (`.github/scripts/mac-patches.sh`),
//! built with the crate's `make` feature:
//! `cargo build --release -p afm-patch --features make --bin afm_patch`.
//!
//! afm_patch target <whole AFM.app.tar.gz> <platform> <out archive>
//!     The update archive for one chip (`darwin-aarch64` or `darwin-x86_64`):
//!     the whole app's archive with its program cut to that chip's part,
//!     packed without compression. The workflow signs it; it is never
//!     uploaded, since every copy rebuilds it from its patch.
//! afm_patch make <earlier AFM.app.tar.gz> <platform> <archive from target> <out patch>
//!     The patch from that chip's program in an earlier build to the archive,
//!     checked by rebuilding the archive with the app's own code.
//!
//! Each prints one line of JSON on success: the sizes the manifest needs.

use std::time::Instant;

use afm_patch::{Chip, make};

fn read(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| fail(&format!("{path} can't be read: {e}")))
}

fn write(path: &str, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap_or_else(|e| fail(&format!("{path} can't be written: {e}")));
}

fn chip(platform: &str) -> Chip {
    Chip::of(platform).unwrap_or_else(|| fail(&format!("{platform} isn't darwin-aarch64 or darwin-x86_64")))
}

fn fail(why: &str) -> ! {
    eprintln!("afm_patch: {why}");
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let t = Instant::now();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["target", whole, platform, out] => {
            let archive = make::target(&read(whole), chip(platform)).unwrap_or_else(|e| fail(&e));
            write(out, &archive);
            eprintln!("afm_patch: {platform} update archive, {} bytes, in {:.1?}", archive.len(), t.elapsed());
            println!("{{\"size\":{}}}", archive.len());
        }
        ["make", earlier, platform, target, out] => {
            let made = make::patch(&read(earlier), chip(platform), &read(target)).unwrap_or_else(|e| fail(&e));
            write(out, &made.patch);
            eprintln!(
                "afm_patch: {platform} patch, {} bytes, made and checked in {:.1?}",
                made.patch.len(),
                t.elapsed()
            );
            println!("{{\"size\":{},\"source\":{}}}", made.patch.len(), made.source);
        }
        _ => fail(
            "use: afm_patch target <whole AFM.app.tar.gz> <platform> <out>\n     afm_patch make <earlier AFM.app.tar.gz> <platform> <archive from target> <out patch>",
        ),
    }
}
