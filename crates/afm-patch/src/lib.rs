//! Updates that bring only what changed (2026-12-09).
//!
//! The Mac app's update was always the whole app: one archive with the program
//! for both chips (Apple silicon and Intel; 365 MB, 122 MB packed), though one
//! build changes a few MB of it and a Mac runs only its own chip's half. Now
//! each build also publishes, for each chip, a patch from each of the last
//! builds (`.github/scripts/mac-patches.sh`): about 4 MB from one build to the
//! next, 6 to 7 MB across a day and a half of builds (builds 849 and 832 to
//! 852).
//!
//! - The app's side (app/src-tauri, `fetch_install`): `offer` finds this
//!   copy's patch in the update's manifest, and `rebuild` rebuilds the update
//!   archive from the patch and this copy's own program for its chip, read in
//!   place. The updater then checks that archive's signature against the key
//!   built into the app, as it checks any update, before it installs anything,
//!   so a wrong or broken patch can never install. Anything that fails falls
//!   back to the whole download.
//! - The build's side (`make`, and the `afm_patch` program the Mac patches
//!   workflow runs), behind the `make` feature: the update archive for one
//!   chip, and the patches to it, each checked by rebuilding the archive with
//!   the app's own code (`apply`). Its tests need it too:
//!   `cargo test -p afm-patch --features make`.
//!
//! A patch is a bsdiff 4 file ("BSDIFF40", its three parts in bzip2). It turns
//! the earlier build's program for one chip into the new build's update
//! archive for that chip: the app's tar packed without compression (gzip's
//! stored blocks), so every byte of the new program stays in reach of the old
//! one. That archive is about the size of the program (176 MB for Apple
//! silicon); it never goes over the network.
//!
//! The manifest (the update's `latest.json`) carries the patches beside the
//! whole update, under `afm_patches`; the updater reads only its own fields:
//!
//! ```json
//! "afm_patches": {
//!   "format": 1,
//!   "darwin-aarch64": {
//!     "size": 175873606,
//!     "signature": "<the chip's update archive's signature>",
//!     "from": {
//!       "0.2.849": { "url": "https://…/AFM-0.2.849-darwin-aarch64.patch", "size": 3712083, "source": 175758272 }
//!     }
//!   },
//!   "darwin-x86_64": { … }
//! }
//! ```
//!
//! `size` is the update archive's, `source` the size of the program the patch
//! starts from (the earlier build's, for that chip).

#[cfg(feature = "make")]
pub mod make;

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use bzip2::read::BzDecoder;
use serde_json::Value;

/// The manifest's key for the patches.
pub const KEY: &str = "afm_patches";
/// The one form of the list this code reads; any other means the whole download.
pub const FORMAT: u64 = 1;
/// No update archive is bigger than this: a guard against a broken list or
/// patch asking for any amount of memory.
pub const MOST: u64 = 1 << 30;

/// The two chips AFM's Mac app is built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chip {
    AppleSilicon,
    Intel,
}

impl Chip {
    pub const ALL: [Chip; 2] = [Chip::AppleSilicon, Chip::Intel];

    /// The chip of an updater platform: the updater's own names, which the
    /// manifest's `platforms` and `afm_patches` use.
    pub fn of(platform: &str) -> Option<Chip> {
        match platform {
            "darwin-aarch64" => Some(Chip::AppleSilicon),
            "darwin-x86_64" => Some(Chip::Intel),
            _ => None,
        }
    }

    /// The chip this program is running as: on an Apple silicon Mac the
    /// universal app runs its Apple silicon part, unless the person chose to
    /// open it under Rosetta. None off the Mac.
    pub fn running() -> Option<Chip> {
        if !cfg!(target_os = "macos") {
            None
        } else if cfg!(target_arch = "aarch64") {
            Some(Chip::AppleSilicon)
        } else if cfg!(target_arch = "x86_64") {
            Some(Chip::Intel)
        } else {
            None
        }
    }

    pub fn platform(self) -> &'static str {
        match self {
            Chip::AppleSilicon => "darwin-aarch64",
            Chip::Intel => "darwin-x86_64",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Chip::AppleSilicon => "Apple silicon",
            Chip::Intel => "Intel",
        }
    }

    /// Mach-O's number for the chip (`CPU_TYPE_ARM64`, `CPU_TYPE_X86_64`).
    fn cpu(self) -> u32 {
        match self {
            Chip::AppleSilicon => 0x0100_000C,
            Chip::Intel => 0x0100_0007,
        }
    }
}

/// A universal program file (both chips), with 32-bit and 64-bit places.
const UNIVERSAL: u32 = 0xCAFE_BABE;
const UNIVERSAL_64: u32 = 0xCAFE_BABF;
/// One chip's program (a 64-bit Mach-O file), read little-endian.
const SINGLE: u32 = 0xFEED_FACF;
/// The first bytes of a program file always hold the universal file's list.
const HEAD: usize = 4096;

/// Whether `bytes` start a universal program file.
pub fn is_universal(bytes: &[u8]) -> bool {
    bytes
        .get(..4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
        .is_some_and(|m| m == UNIVERSAL || m == UNIVERSAL_64)
}

/// Where `chip`'s program sits in a program file of `len` bytes whose first
/// bytes are `head`: its own part of a universal file, or the whole file when
/// it holds only that chip's program (as a copy updated by a patch does).
/// Answers the place and the size.
pub fn place(head: &[u8], len: u64, chip: Chip) -> Result<(u64, u64), String> {
    let be32 = |at: usize| head.get(at..at + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let be64 = |at: usize| head.get(at..at + 8).map(|b| u64::from_be_bytes(b.try_into().expect("eight bytes")));
    let short = || "The program file ends too soon.".to_string();
    let magic = be32(0).ok_or_else(short)?;
    if magic == UNIVERSAL || magic == UNIVERSAL_64 {
        let wide = magic == UNIVERSAL_64;
        let (step, count) = (if wide { 32 } else { 20 }, be32(4).ok_or_else(short)? as usize);
        for i in 0..count.min(64) {
            let at = 8 + i * step;
            let cpu = be32(at).ok_or_else(short)?;
            let (from, size) = if wide {
                (be64(at + 8).ok_or_else(short)?, be64(at + 16).ok_or_else(short)?)
            } else {
                (u64::from(be32(at + 8).ok_or_else(short)?), u64::from(be32(at + 12).ok_or_else(short)?))
            };
            if cpu == chip.cpu() {
                return match from.checked_add(size) {
                    Some(end) if size > 0 && end <= len => Ok((from, size)),
                    _ => Err(format!("The program file's {} part runs past its end.", chip.name())),
                };
            }
        }
        return Err(format!("The program file has no {} part.", chip.name()));
    }
    let le32 = |at: usize| head.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    match (le32(0), le32(4)) {
        (Some(SINGLE), Some(cpu)) if cpu == chip.cpu() => Ok((0, len)),
        (Some(SINGLE), Some(_)) => Err(format!("The program file is for another chip than {}.", chip.name())),
        _ => Err("The file isn't a Mac program.".into()),
    }
}

/// `chip`'s program in a program file held in memory.
pub fn program_of(file: &[u8], chip: Chip) -> Result<&[u8], String> {
    let (from, size) = place(&file[..file.len().min(HEAD)], file.len() as u64, chip)?;
    Ok(&file[from as usize..(from + size) as usize])
}

/// `chip`'s program in a program file on disk, read in place: a patch reads
/// only the stretches it copies, so the program is never held in memory
/// beside the update it rebuilds.
pub struct Program {
    file: File,
    from: u64,
    size: u64,
}

impl Program {
    pub fn open(path: &Path, chip: Chip) -> io::Result<Program> {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        let mut head = vec![0; (HEAD as u64).min(len) as usize];
        file.read_exact(&mut head)?;
        let (from, size) = place(&head, len, chip).map_err(io::Error::other)?;
        Ok(Program { file, from, size })
    }

    /// The program's size.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The whole program.
    pub fn read(&mut self) -> io::Result<Vec<u8>> {
        let mut all = vec![0; usize::try_from(self.size).map_err(io::Error::other)?];
        self.read_at(0, &mut all)?;
        Ok(all)
    }

    fn read_at(&mut self, at: u64, into: &mut [u8]) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(self.from + at))?;
        self.file.read_exact(into)
    }
}

/// What a patch starts from: a program in memory or on disk.
trait Source {
    fn size(&self) -> u64;
    /// The bytes from `at`, which lie inside the program.
    fn read_at(&mut self, at: u64, into: &mut [u8]) -> Result<(), String>;
}

impl Source for &[u8] {
    fn size(&self) -> u64 {
        self.len() as u64
    }
    fn read_at(&mut self, at: u64, into: &mut [u8]) -> Result<(), String> {
        into.copy_from_slice(&self[at as usize..at as usize + into.len()]);
        Ok(())
    }
}

impl Source for Program {
    fn size(&self) -> u64 {
        self.size
    }
    fn read_at(&mut self, at: u64, into: &mut [u8]) -> Result<(), String> {
        Program::read_at(self, at, into).map_err(|e| format!("This copy's program can't be read: {e}"))
    }
}

/// A patch the manifest offers this copy of AFM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// Where the patch is.
    pub url: String,
    /// The patch's size.
    pub size: u64,
    /// The size of the program it starts from: this copy's own, for its chip.
    pub source: u64,
    /// The size of the update archive it rebuilds.
    pub target: u64,
    /// That archive's signature, which the updater checks.
    pub signature: String,
}

/// The patch the update's manifest (`raw_json` of the updater's `Update`)
/// offers a copy of AFM at version `current` running as `chip`, if it offers
/// one.
pub fn offer(manifest: &Value, chip: Chip, current: &str) -> Option<Offer> {
    let list = manifest.get(KEY)?;
    if list.get("format")?.as_u64()? != FORMAT {
        return None;
    }
    let chip = list.get(chip.platform())?;
    let from = chip.get("from")?.get(current)?;
    let o = Offer {
        url: from.get("url")?.as_str()?.to_string(),
        size: from.get("size")?.as_u64()?,
        source: from.get("source")?.as_u64()?,
        target: chip.get("size")?.as_u64()?,
        signature: chip.get("signature")?.as_str()?.to_string(),
    };
    let sane = o.url.starts_with("https://")
        && o.size > 0
        && o.size < o.target
        && o.target <= MOST
        && (1..=MOST).contains(&o.source)
        && !o.signature.is_empty();
    sane.then_some(o)
}

/// The update archive `offer` rebuilds: from `chip`'s program in the program
/// file at `program_file` (this copy's own) and `patch`, the patch downloaded.
/// The archive isn't checked here: the updater checks its signature before it
/// installs it.
pub fn rebuild(program_file: &Path, chip: Chip, offer: &Offer, patch: &[u8]) -> Result<Vec<u8>, String> {
    if patch.len() as u64 != offer.size {
        return Err(format!("The patch came down at {} bytes, not {}.", patch.len(), offer.size));
    }
    let mut program =
        Program::open(program_file, chip).map_err(|e| format!("This copy's program can't be read: {e}"))?;
    if program.size() != offer.source {
        return Err("This copy's program isn't the one the patch starts from.".into());
    }
    patch_from(&mut program, patch, offer.target)
}

/// One of the patch's numbers: eight bytes, little-endian, the top bit the sign.
fn number(b: &[u8]) -> i64 {
    let x = u64::from_le_bytes(b[..8].try_into().expect("eight bytes"));
    let size = (x & (u64::MAX >> 1)) as i64;
    if x >> 63 == 1 { -size } else { size }
}

/// What `patch` makes from `source`: a bsdiff 4 file read step by step, so a
/// broken patch is an error, never a crash or a runaway. `size` is the size it
/// must make (the list's), which the patch must say too. As bsdiff's own
/// patcher does, a step that reaches outside the source reads zeros there.
pub fn apply(mut source: &[u8], patch: &[u8], size: u64) -> Result<Vec<u8>, String> {
    patch_from(&mut source, patch, size)
}

fn patch_from(source: &mut dyn Source, patch: &[u8], size: u64) -> Result<Vec<u8>, String> {
    let broken = |why: &str| format!("The patch is broken: {why}.");
    if size > MOST {
        return Err(broken("what it makes is too big"));
    }
    if patch.len() < 32 || &patch[..8] != b"BSDIFF40" {
        return Err(broken("it isn't a patch"));
    }
    if number(&patch[24..32]) != size as i64 {
        return Err(broken("it makes another size"));
    }
    let parts = &patch[32..];
    let (Ok(steps_len), Ok(changes_len)) =
        (u64::try_from(number(&patch[8..16])), u64::try_from(number(&patch[16..24])))
    else {
        return Err(broken("a part has a negative length"));
    };
    if steps_len.checked_add(changes_len).is_none_or(|n| n > parts.len() as u64) {
        return Err(broken("it is cut short"));
    }
    let (steps, rest) = parts.split_at(steps_len as usize);
    let (changes, added) = rest.split_at(changes_len as usize);
    let (mut steps, mut changes, mut added) = (BzDecoder::new(steps), BzDecoder::new(changes), BzDecoder::new(added));
    let (size, reach) = (size as usize, source.size() as i64);
    let mut out: Vec<u8> = Vec::with_capacity(size);
    let mut buf = vec![0u8; 1 << 16];
    let mut step = [0u8; 24];
    // Where the next step reads the source.
    let mut at: i64 = 0;
    while out.len() < size {
        steps.read_exact(&mut step).map_err(|_| broken("its steps end early"))?;
        let (Ok(same), Ok(new)) = (usize::try_from(number(&step[..8])), usize::try_from(number(&step[8..16]))) else {
            return Err(broken("a step has a negative length"));
        };
        if same.checked_add(new).and_then(|n| n.checked_add(out.len())).is_none_or(|n| n > size) {
            return Err(broken("a step runs past the end"));
        }
        // `same` bytes of the source from `at`, each changed by the patch's
        // difference for it (most are zero).
        let start = out.len();
        out.resize(start + same, 0);
        let (lo, hi) = (at.clamp(0, reach), at.saturating_add(same as i64).clamp(0, reach));
        if hi > lo {
            let into = start + (lo - at) as usize;
            source.read_at(lo as u64, &mut out[into..into + (hi - lo) as usize])?;
        }
        let mut done = 0;
        while done < same {
            let k = (same - done).min(buf.len());
            changes.read_exact(&mut buf[..k]).map_err(|_| broken("its differences end early"))?;
            for (o, d) in out[start + done..start + done + k].iter_mut().zip(&buf[..k]) {
                *o = o.wrapping_add(*d);
            }
            done += k;
        }
        // `new` bytes as the patch has them.
        let start = out.len();
        out.resize(start + new, 0);
        added.read_exact(&mut out[start..]).map_err(|_| broken("its new bytes end early"))?;
        at = at
            .checked_add(same as i64)
            .and_then(|a| a.checked_add(number(&step[16..])))
            .ok_or_else(|| broken("a step jumps out of reach"))?;
    }
    Ok(out)
}

#[cfg(all(test, feature = "make"))]
mod tests;
