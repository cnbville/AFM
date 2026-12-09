//! The build's side (the `afm_patch` program, run by the Mac patches
//! workflow through `.github/scripts/mac-patches.sh`): the update archive for
//! one chip, and the patches that rebuild it from earlier builds. Behind the
//! crate's `make` feature.

use std::io::{Cursor, Read};
use std::path::{Component, Path};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::{Chip, apply, is_universal, program_of};

/// Whether a tar entry at `path` is the app's program: a file in
/// `<app>/Contents/MacOS/` that is a universal program file.
fn is_program(path: &Path, kind: tar::EntryType, data: &[u8]) -> bool {
    let parts: Vec<_> = path.components().filter(|c| !matches!(c, Component::CurDir)).collect();
    kind.is_file()
        && parts.len() == 4
        && parts[1].as_os_str() == "Contents"
        && parts[2].as_os_str() == "MacOS"
        && is_universal(data)
}

/// The update archive for `chip` from the whole app's update archive
/// (`AFM.app.tar.gz`, as the Tauri bundler makes it, both chips): the same
/// entries with the same names, kinds, modes, owners and times, the program
/// cut to `chip`'s part, and the tar packed in gzip's stored blocks, which the
/// updater unpacks like any gzip.
pub fn target(whole: &[u8], chip: Chip) -> Result<Vec<u8>, String> {
    let fail = |e: std::io::Error| format!("The whole app's archive can't be read: {e}");
    let mut archive = tar::Archive::new(GzDecoder::new(whole));
    let mut out = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::none()));
    let mut programs = 0;
    for entry in archive.entries().map_err(fail)? {
        let mut entry = entry.map_err(fail)?;
        let path = entry.path().map_err(fail)?.into_owned();
        let mut header = entry.header().clone();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).map_err(fail)?;
        if is_program(&path, header.entry_type(), &data) {
            data = program_of(&data, chip)?.to_vec();
            programs += 1;
        }
        header.set_size(data.len() as u64);
        out.append_data(&mut header, &path, data.as_slice())
            .map_err(|e| format!("The archive can't be written: {e}"))?;
    }
    if programs != 1 {
        return Err(format!("The whole app's archive has {programs} universal programs, not one."));
    }
    let gz = out.into_inner().map_err(|e| format!("The archive can't be written: {e}"))?;
    gz.finish().map_err(|e| format!("The archive can't be written: {e}"))
}

/// `chip`'s program in a whole app's update archive.
pub fn program_in(whole: &[u8], chip: Chip) -> Result<Vec<u8>, String> {
    let fail = |e: std::io::Error| format!("The earlier build's archive can't be read: {e}");
    let mut archive = tar::Archive::new(GzDecoder::new(whole));
    for entry in archive.entries().map_err(fail)? {
        let mut entry = entry.map_err(fail)?;
        let path = entry.path().map_err(fail)?.into_owned();
        let kind = entry.header().entry_type();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).map_err(fail)?;
        if is_program(&path, kind, &data) {
            return program_of(&data, chip).map(<[u8]>::to_vec);
        }
    }
    Err("The earlier build's archive has no universal program.".into())
}

/// A patch, and the size of the program it starts from.
pub struct Made {
    pub patch: Vec<u8>,
    pub source: u64,
}

/// The patch from `chip`'s program in an earlier build's whole archive to
/// `target` (that chip's update archive from `target`), checked by
/// rebuilding `target` with `apply`, the app's own code.
pub fn patch(earlier: &[u8], chip: Chip, target: &[u8]) -> Result<Made, String> {
    let program = program_in(earlier, chip)?;
    let mut patch = Vec::new();
    qbsdiff::Bsdiff::new(&program, target)
        .compression_level(9)
        .compare(Cursor::new(&mut patch))
        .map_err(|e| format!("The patch can't be made: {e}"))?;
    if apply(&program, &patch, target.len() as u64)? != target {
        return Err("The patch doesn't rebuild the update archive.".into());
    }
    Ok(Made { patch, source: program.len() as u64 })
}
