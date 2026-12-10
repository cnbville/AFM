use std::io::{Cursor, Read, Write};

use serde_json::json;

use super::*;

/// A small, fixed random stream, so every run sees the same bytes.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

/// One chip's program: a 64-bit Mach-O head for `chip`, then `body`.
fn single(chip: Chip, body: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&SINGLE.to_le_bytes());
    v.extend_from_slice(&chip.cpu().to_le_bytes());
    v.extend_from_slice(body);
    v
}

/// A universal program file holding `parts`, each at a 16 KB step as lipo puts them.
fn universal(parts: &[(Chip, Vec<u8>)]) -> Vec<u8> {
    let mut head = Vec::new();
    head.extend_from_slice(&UNIVERSAL.to_be_bytes());
    head.extend_from_slice(&(parts.len() as u32).to_be_bytes());
    let mut at = 1u32 << 14;
    let mut places = Vec::new();
    for (chip, part) in parts {
        head.extend_from_slice(&chip.cpu().to_be_bytes());
        head.extend_from_slice(&0u32.to_be_bytes());
        head.extend_from_slice(&at.to_be_bytes());
        head.extend_from_slice(&(part.len() as u32).to_be_bytes());
        head.extend_from_slice(&14u32.to_be_bytes());
        places.push(at);
        at = (at + part.len() as u32).div_ceil(1 << 14) << 14;
    }
    let mut file = head;
    for ((_, part), place) in parts.iter().zip(places) {
        file.resize(place as usize, 0);
        file.extend_from_slice(part);
    }
    file
}

/// A program body the next build changes the way a compiler does: most of it
/// the same, a stretch moved along, some bytes changed, some new.
fn next_build(dice: &mut Dice, old: &[u8]) -> Vec<u8> {
    let mut new = old[..old.len() / 3].to_vec();
    new.extend_from_slice(&dice.bytes(777));
    new.extend_from_slice(&old[old.len() / 3..]);
    for _ in 0..200 {
        let i = dice.next() as usize % new.len();
        new[i] = new[i].wrapping_add(3);
    }
    new
}

fn bsdiff(source: &[u8], target: &[u8]) -> Vec<u8> {
    let mut patch = Vec::new();
    qbsdiff::Bsdiff::new(source, target).compare(Cursor::new(&mut patch)).unwrap();
    patch
}

fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("afm-patch-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn a_universal_file_gives_each_chip_its_own_part() {
    let mut dice = Dice(7);
    let (arm, intel) = (single(Chip::AppleSilicon, &dice.bytes(50_000)), single(Chip::Intel, &dice.bytes(61_000)));
    let file = universal(&[(Chip::Intel, intel.clone()), (Chip::AppleSilicon, arm.clone())]);
    assert_eq!(program_of(&file, Chip::AppleSilicon).unwrap(), &arm[..]);
    assert_eq!(program_of(&file, Chip::Intel).unwrap(), &intel[..]);
    // On disk, only the part is read.
    let path = temp_file("universal", &file);
    let mut on_disk = Program::open(&path, Chip::AppleSilicon).unwrap();
    assert_eq!((on_disk.size(), on_disk.read().unwrap()), (arm.len() as u64, arm));
    assert_eq!(Program::open(&path, Chip::Intel).unwrap().read().unwrap(), intel);
}

#[test]
fn a_single_chip_file_is_its_own_program_and_no_other_chips() {
    let arm = single(Chip::AppleSilicon, b"the rest of the program");
    assert_eq!(program_of(&arm, Chip::AppleSilicon).unwrap(), &arm[..]);
    assert!(program_of(&arm, Chip::Intel).unwrap_err().contains("another chip"));
    let only_intel = universal(&[(Chip::Intel, single(Chip::Intel, b"x"))]);
    assert!(program_of(&only_intel, Chip::AppleSilicon).unwrap_err().contains("no Apple silicon part"));
}

#[test]
fn a_broken_program_file_is_an_error() {
    assert!(program_of(b"#!/bin/sh\necho hi\n", Chip::AppleSilicon).is_err());
    assert!(program_of(&[0xCA, 0xFE], Chip::AppleSilicon).is_err());
    // The list says more parts than the file holds.
    let mut file = universal(&[(Chip::AppleSilicon, single(Chip::AppleSilicon, b"x"))]);
    file[4..8].copy_from_slice(&3u32.to_be_bytes());
    file.truncate(40);
    assert!(program_of(&file, Chip::Intel).is_err());
    // A part that runs past the end.
    let mut file = universal(&[(Chip::AppleSilicon, single(Chip::AppleSilicon, &[1; 100]))]);
    file.truncate(file.len() - 10);
    assert!(program_of(&file, Chip::AppleSilicon).unwrap_err().contains("past its end"));
}

#[test]
fn a_patch_rebuilds_the_next_build_exactly() {
    let mut dice = Dice(11);
    let old = dice.bytes(300_000);
    let new = next_build(&mut dice, &old);
    let patch = bsdiff(&old, &new);
    assert!(patch.len() < new.len() / 10, "a patch of {} bytes for {} changed bytes", patch.len(), 977);
    assert_eq!(apply(&old, &patch, new.len() as u64).unwrap(), new);
}

#[test]
fn a_patch_for_another_size_or_a_broken_one_is_an_error() {
    let mut dice = Dice(13);
    let old = dice.bytes(20_000);
    let new = next_build(&mut dice, &old);
    let patch = bsdiff(&old, &new);
    assert!(apply(&old, &patch, new.len() as u64 + 1).unwrap_err().contains("another size"));
    assert!(apply(&old, b"BSDIFF41 and the rest of it, longer than 32", new.len() as u64).is_err());
    assert!(apply(&old, &patch[..patch.len() / 2], new.len() as u64).is_err());
    assert!(apply(&old, &patch, MOST + 1).unwrap_err().contains("too big"));
}

/// Every byte of a patch changed in turn: the patcher answers or refuses, and
/// never crashes or makes more than it was asked for.
#[test]
fn a_damaged_patch_never_crashes_the_patcher() {
    let mut dice = Dice(17);
    let old = dice.bytes(4_000);
    let new = next_build(&mut dice, &old);
    let patch = bsdiff(&old, &new);
    for i in 0..patch.len() {
        for change in [1u8, 0x80, 0xFF] {
            let mut bad = patch.clone();
            bad[i] = bad[i].wrapping_add(change);
            if let Ok(out) = apply(&old, &bad, new.len() as u64) {
                assert_eq!(out.len(), new.len());
            }
        }
    }
}

/// bsdiff's own patcher reads zeros for a step outside the source; so does this one.
#[test]
fn a_step_outside_the_source_reads_zeros() {
    let bz = |bytes: &[u8]| {
        let mut e = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::best());
        e.write_all(bytes).unwrap();
        e.finish().unwrap()
    };
    let num = |x: i64| {
        let mut v = x.unsigned_abs();
        if x < 0 {
            v |= 1 << 63;
        }
        v.to_le_bytes()
    };
    // Seek back past the start, then take 6 bytes: 2 before the source, 4 of it.
    let mut steps = Vec::new();
    for (same, new, seek) in [(0i64, 0i64, -2i64), (6, 0, 0)] {
        steps.extend_from_slice(&num(same));
        steps.extend_from_slice(&num(new));
        steps.extend_from_slice(&num(seek));
    }
    let (steps, changes, added) = (bz(&steps), bz(&[1, 1, 1, 1, 1, 1]), bz(&[]));
    let mut patch = b"BSDIFF40".to_vec();
    patch.extend_from_slice(&num(steps.len() as i64));
    patch.extend_from_slice(&num(changes.len() as i64));
    patch.extend_from_slice(&num(6));
    for part in [&steps, &changes, &added] {
        patch.extend_from_slice(part);
    }
    assert_eq!(apply(&[10, 20, 30, 40, 50], &patch, 6).unwrap(), vec![1, 1, 11, 21, 31, 41]);
}

fn manifest() -> Value {
    json!({
        "version": "0.2.852",
        "platforms": {"darwin-aarch64": {"signature": "whole", "url": "https://example.com/AFM.app.tar.gz"}},
        "afm_patches": {
            "format": 1,
            "darwin-aarch64": {
                "size": 175_901_184u64,
                "signature": "patched",
                "from": {
                    "0.2.849": {"url": "https://example.com/AFM-0.2.849-darwin-aarch64.patch", "size": 3_243_230u64, "source": 175_758_272u64}
                }
            }
        }
    })
}

#[test]
fn the_manifest_offers_this_copy_its_own_patch() {
    let o = offer(&manifest(), Chip::AppleSilicon, "0.2.849").unwrap();
    assert_eq!(
        o,
        Offer {
            url: "https://example.com/AFM-0.2.849-darwin-aarch64.patch".into(),
            size: 3_243_230,
            source: 175_758_272,
            target: 175_901_184,
            signature: "patched".into(),
        }
    );
    // Another build, another chip, or no list: the whole download.
    assert_eq!(offer(&manifest(), Chip::AppleSilicon, "0.2.848"), None);
    assert_eq!(offer(&manifest(), Chip::Intel, "0.2.849"), None);
    assert_eq!(offer(&json!({"version": "0.2.852"}), Chip::AppleSilicon, "0.2.849"), None);
    // The manifest's names are the updater's.
    assert_eq!(Chip::ALL.map(|c| Chip::of(c.platform())), [Some(Chip::AppleSilicon), Some(Chip::Intel)]);
    assert_eq!(Chip::of("linux-x86_64"), None);
}

#[test]
fn a_list_this_copy_cant_trust_offers_nothing() {
    let changed = |f: &dyn Fn(&mut Value)| {
        let mut m = manifest();
        f(&mut m);
        offer(&m, Chip::AppleSilicon, "0.2.849")
    };
    assert_eq!(changed(&|m| m["afm_patches"]["format"] = json!(2)), None);
    assert_eq!(changed(&|m| m["afm_patches"]["darwin-aarch64"]["from"]["0.2.849"]["url"] = json!("http://x/p")), None);
    assert_eq!(changed(&|m| m["afm_patches"]["darwin-aarch64"]["size"] = json!(MOST + 1)), None);
    assert_eq!(changed(&|m| m["afm_patches"]["darwin-aarch64"]["from"]["0.2.849"]["size"] = json!(0)), None);
    assert_eq!(changed(&|m| m["afm_patches"]["darwin-aarch64"]["signature"] = json!("")), None);
}

/// A tar.gz the way the Tauri bundler makes the whole app's update.
fn whole_app(program: &[u8]) -> Vec<u8> {
    let mut b = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default()));
    let mut put = |path: &str, kind: tar::EntryType, mode: u32, data: &[u8]| {
        let mut h = tar::Header::new_gnu();
        h.set_entry_type(kind);
        h.set_mode(mode);
        h.set_uid(501);
        h.set_gid(20);
        h.set_mtime(1_796_836_481);
        h.set_size(data.len() as u64);
        b.append_data(&mut h, path, data).unwrap();
    };
    put("AFM.app/", tar::EntryType::Directory, 0o755, b"");
    put("AFM.app/Contents", tar::EntryType::Directory, 0o755, b"");
    put("AFM.app/Contents/Info.plist", tar::EntryType::Regular, 0o644, b"<plist>AFM</plist>");
    put("AFM.app/Contents/MacOS", tar::EntryType::Directory, 0o755, b"");
    put("AFM.app/Contents/MacOS/afm-app", tar::EntryType::Regular, 0o755, program);
    put("AFM.app/Contents/_CodeSignature/CodeResources", tar::EntryType::Regular, 0o644, b"<seal/>");
    b.into_inner().unwrap().finish().unwrap()
}

/// What the updater does with an archive on a Mac (`install_inner`): gunzip,
/// untar, each entry without its first part (the app's own folder).
fn unpack(archive: &[u8]) -> Vec<(String, u32, Vec<u8>)> {
    let mut entries = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    let mut out = Vec::new();
    for e in entries.entries().unwrap() {
        let mut e = e.unwrap();
        let path: std::path::PathBuf = e.path().unwrap().iter().skip(1).collect();
        let mode = e.header().mode().unwrap();
        let mut data = Vec::new();
        e.read_to_end(&mut data).unwrap();
        out.push((path.to_string_lossy().into_owned(), mode, data));
    }
    out
}

#[test]
fn a_chips_update_archive_is_the_whole_one_with_that_chips_program() {
    let mut dice = Dice(19);
    let (arm, intel) = (single(Chip::AppleSilicon, &dice.bytes(40_000)), single(Chip::Intel, &dice.bytes(45_000)));
    let whole = whole_app(&universal(&[(Chip::Intel, intel.clone()), (Chip::AppleSilicon, arm.clone())]));
    for (chip, program) in [(Chip::AppleSilicon, &arm), (Chip::Intel, &intel)] {
        let target = make::target(&whole, chip).unwrap();
        let (was, now) = (unpack(&whole), unpack(&target));
        assert_eq!(was.len(), now.len());
        for ((path, mode, data), (path2, mode2, data2)) in was.iter().zip(&now) {
            assert_eq!((path, mode), (path2, mode2));
            if path == "Contents/MacOS/afm-app" {
                assert_eq!(data2, program);
            } else {
                assert_eq!(data, data2, "{path}");
            }
        }
        // Stored, not packed: the program's bytes are there as they are.
        assert!(target.windows(64).any(|w| w == &program[1000..1064]));
    }
}

#[test]
fn an_earlier_copy_rebuilds_the_new_update_from_its_own_program() {
    let mut dice = Dice(23);
    let (arm, intel) = (dice.bytes(200_000), dice.bytes(210_000));
    let earlier_file = universal(&[
        (Chip::Intel, single(Chip::Intel, &intel)),
        (Chip::AppleSilicon, single(Chip::AppleSilicon, &arm)),
    ]);
    let earlier = whole_app(&earlier_file);
    let (arm2, intel2) = (next_build(&mut dice, &arm), next_build(&mut dice, &intel));
    let whole = whole_app(&universal(&[
        (Chip::Intel, single(Chip::Intel, &intel2)),
        (Chip::AppleSilicon, single(Chip::AppleSilicon, &arm2)),
    ]));
    for chip in Chip::ALL {
        let target = make::target(&whole, chip).unwrap();
        let made = make::patch(&earlier, chip, &target).unwrap();
        assert!(made.patch.len() < target.len() / 10);
        let list = json!({"afm_patches": {"format": 1, chip.platform(): {
            "size": target.len(), "signature": "s",
            "from": {"0.2.1": {"url": "https://example.com/p", "size": made.patch.len(), "source": made.source}}
        }}});
        let o = offer(&list, chip, "0.2.1").unwrap();
        // A copy installed from the dmg: the universal program file.
        let path = temp_file(&format!("universal-{}", chip.platform()), &earlier_file);
        assert_eq!(rebuild(&path, chip, &o, &made.patch).unwrap(), target);
        // A copy an earlier patch updated: that chip's program alone.
        let path = temp_file(&format!("single-{}", chip.platform()), program_of(&earlier_file, chip).unwrap());
        assert_eq!(rebuild(&path, chip, &o, &made.patch).unwrap(), target);
        // Another build's program, or a patch cut short: an error, so the whole download.
        let other = temp_file("other", &universal(&[(chip, single(chip, &dice.bytes(1000)))]));
        assert!(rebuild(&other, chip, &o, &made.patch).unwrap_err().contains("isn't the one"));
        assert!(rebuild(&path, chip, &o, &made.patch[1..]).unwrap_err().contains("came down"));
    }
}
