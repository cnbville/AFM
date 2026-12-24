//! The portraits on disk: one folder in the game folder, outside the saves.
//!
//! ```text
//! portraits/
//!   settings.json              on or off, the monthly limit, the teams you said yes for
//!   book.jsonl                 the spend book (`book`)
//!   state.json                 what the worker is doing (`worker`)
//!   worker.lock                held by the one worker
//!   queue/<when>-<who>/        a picture waiting to be made: job.json and head
//!   pictures/<world>/<man>/    <headshot>.jpg, <headshot>-small.jpg
//! ```
//!
//! No save, autosave or world file names a picture or holds one, so nothing
//! done to a save can lose one or make a second one. Every file is written
//! beside its place and renamed, so a stop in the middle leaves the old one.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{LIMIT, SIZE};

/// The list picture's size, a quarter of the portrait's: about 12 KB.
const SMALL: u32 = 4;
/// The list picture's JPEG quality.
const SMALL_QUALITY: u8 = 82;

/// Whether this run uses the pretend service (`FakePainter::from_env`).
pub(crate) fn faking() -> bool {
    std::env::var("AFM_PORTRAITS_FAKE").is_ok_and(|v| v == "1")
}

/// The portraits folder.
#[derive(Clone, Debug)]
pub struct Folder(PathBuf);

/// One picture: which man in which world, and which team headshot of his.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PicId {
    pub world: String,
    pub man: String,
    pub shot: String,
}

impl PicId {
    /// "world/man/shot": its name in the spend book.
    pub fn path(&self) -> String {
        format!("{}/{}/{}", self.world, self.man, self.shot)
    }

    /// Only names that stay inside the library.
    fn safe(&self) -> bool {
        [&self.world, &self.man, &self.shot]
            .iter()
            .all(|s| !s.is_empty() && s.len() < 80 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    }
}

/// A picture waiting to be made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub pic: PicId,
    /// His name, for the screen. Never sent.
    pub name: String,
    /// What the service is told.
    pub words: String,
    /// The earlier request, maybe paid, that you said to repeat.
    #[serde(default)]
    pub after: Option<String>,
}

/// Your settings. They are the player's, not a career's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    /// Nano a month.
    pub limit: u64,
    /// The teams you saw the price for and said yes to ("world/team").
    pub agreed: Vec<String>,
    /// When you last said to go on after a stop.
    pub go_on: u64,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { on: false, limit: LIMIT, agreed: Vec::new(), go_on: 0 }
    }
}

impl Folder {
    /// The one in the game folder `home`. The pretend service has its own,
    /// so its pictures and its money never mix with real ones.
    pub fn of(home: &Path) -> Folder {
        Folder(home.join(if faking() { "portraits-fake" } else { "portraits" }))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn book(&self) -> PathBuf {
        self.0.join("book.jsonl")
    }

    pub fn state(&self) -> PathBuf {
        self.0.join("state.json")
    }

    pub fn lock(&self) -> PathBuf {
        self.0.join("worker.lock")
    }

    /// Your settings. A file that can't be read is off, so a damaged one
    /// never spends.
    pub fn settings(&self) -> Settings {
        read_json(&self.0.join("settings.json")).unwrap_or_default()
    }

    pub fn set(&self, s: &Settings) -> Result<(), String> {
        write_json(&self.0.join("settings.json"), s)
    }

    // --- The pictures ---

    fn file(&self, pic: &PicId, end: &str) -> PathBuf {
        self.0.join("pictures").join(&pic.world).join(&pic.man).join(format!("{}{end}", pic.shot))
    }

    /// The portrait's file.
    pub fn picture(&self, pic: &PicId) -> PathBuf {
        self.file(pic, ".jpg")
    }

    /// The list picture's file.
    pub fn small(&self, pic: &PicId) -> PathBuf {
        self.file(pic, "-small.jpg")
    }

    pub fn has(&self, pic: &PicId) -> bool {
        pic.safe() && self.picture(pic).exists()
    }

    /// Whether a picture could be kept, tried before paying for one: the
    /// folder can be written and the disk has room for two.
    pub fn room(&self) -> Result<(), String> {
        let p = self.0.join("room.tmp");
        let tried = write(&p, &vec![0x5A; 1 << 20]);
        let _ = std::fs::remove_file(&p);
        tried.map_err(|e| format!("There is no room on the disk for a portrait, or its folder can't be written: {e}"))
    }

    /// Keeps a portrait and its list picture. The list picture is made
    /// first: a picture that can't be read is an error and nothing is kept.
    pub fn keep(&self, pic: &PicId, bytes: &[u8]) -> Result<(), String> {
        if !pic.safe() {
            return Err("That picture's name can't be kept.".into());
        }
        let small = shrink(bytes)?;
        write(&self.small(pic), &small)
            .and_then(|_| write(&self.picture(pic), bytes))
            .map_err(|e| format!("A portrait could not be kept: {e}"))
    }

    // --- The waiting list ---

    /// Puts a picture on the waiting list, once.
    pub fn wait_for(&self, job: &Job, head: &[u8]) -> Result<(), String> {
        if !job.pic.safe() {
            return Err("That picture's name can't be kept.".into());
        }
        check_head(head)?;
        if self.waiting().iter().any(|(_, j)| j.pic == job.pic) {
            return Ok(());
        }
        // Named by the time, so the list is in the order you asked, and
        // written whole beside its place before it joins.
        let queue = self.0.join("queue");
        let n = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_micros());
        let name = format!("{n:018}-{}", job.pic.man);
        let tmp = self.0.join(format!("coming-{name}"));
        let done = (|| -> Result<(), String> {
            write(&tmp.join("head"), head).map_err(|e| e.to_string())?;
            write_json(&tmp.join("job.json"), job)?;
            std::fs::create_dir_all(&queue).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, queue.join(&name)).map_err(|e| e.to_string())
        })();
        if done.is_err() {
            let _ = std::fs::remove_dir_all(&tmp);
        }
        done.map_err(|e| format!("The portrait could not be put on the waiting list: {e}"))
    }

    /// The waiting pictures, first come first. One whose files can't be read
    /// is thrown out.
    pub fn waiting(&self) -> Vec<(PathBuf, Job)> {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(self.0.join("queue"))
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect())
            .unwrap_or_default();
        dirs.sort();
        dirs.into_iter()
            .filter_map(|d| match read_json::<Job>(&d.join("job.json")) {
                Some(j) if j.pic.safe() => Some((d, j)),
                _ => {
                    let _ = std::fs::remove_dir_all(&d);
                    None
                }
            })
            .collect()
    }

    /// Takes the pictures nobody wants any more off the waiting list, so a
    /// man who left before his turn is never paid for.
    pub fn keep_waiting(&self, wanted: impl Fn(&PicId) -> bool) {
        for (dir, job) in self.waiting() {
            if !wanted(&job.pic) {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }

    /// Empties the waiting list. The picture being made is still finished.
    pub fn clear_waiting(&self) {
        let _ = std::fs::remove_dir_all(self.0.join("queue"));
    }
}

pub(crate) fn read_json<T: DeserializeOwned>(p: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

pub(crate) fn write_json<T: Serialize>(p: &Path, v: &T) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?;
    write(p, &text).map_err(|e| format!("Could not write {}: {e}", p.display()))
}

/// Written beside its place, on the disk for certain, then renamed.
pub(crate) fn write(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("partial");
    let mut f = std::fs::File::create(&tmp)?;
    let done = f.write_all(bytes).and_then(|_| f.sync_all()).and_then(|_| std::fs::rename(&tmp, p));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

// --- Pictures ---------------------------------------------------------------------------------

/// His drawn head as it is sent: a PNG or JPEG of exactly `SIZE`, so a
/// request costs what the trial's did.
pub fn check_head(bytes: &[u8]) -> Result<(), String> {
    let size = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() > 24 {
        let n = |i: usize| u32::from_be_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        (n(16), n(20))
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut d = zune_jpeg::JpegDecoder::new(zune_jpeg::zune_core::bytestream::ZCursor::new(bytes));
        d.decode_headers().map_err(|e| format!("His drawn head can't be read: {e}"))?;
        d.dimensions().map(|(w, h)| (w as u32, h as u32)).unwrap_or_default()
    } else {
        return Err("His drawn head must be a PNG or a JPEG.".into());
    };
    if size == SIZE {
        Ok(())
    } else {
        Err(format!("His drawn head must be {} x {} pixels, not {} x {}.", SIZE.0, SIZE.1, size.0, size.1))
    }
}

pub(crate) fn jpeg(rgb: &[u8], w: u32, h: u32, quality: u8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, quality)
        .encode(rgb, w as u16, h as u16, jpeg_encoder::ColorType::Rgb)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// The list picture: each of its pixels the average of a square of the
/// portrait's.
fn shrink(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
    let want = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), want);
    let rgb = d.decode().map_err(|e| format!("The portrait that came can't be read: {e}"))?;
    let (w, h) = d.dimensions().unwrap_or_default();
    let k = SMALL as usize;
    let (sw, sh) = (w / k, h / k);
    if sw == 0 || sh == 0 || rgb.len() < w * h * 3 {
        return Err("The portrait that came is empty.".into());
    }
    let mut small = Vec::with_capacity(sw * sh * 3);
    for y in 0..sh {
        for x in 0..sw {
            for c in 0..3 {
                let sum: u32 = (0..k * k).map(|i| rgb[((y * k + i / k) * w + x * k + i % k) * 3 + c] as u32).sum();
                small.push((sum / SMALL.pow(2)) as u8);
            }
        }
    }
    jpeg(&small, sw as u32, sh as u32, SMALL_QUALITY)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An empty game folder of the test's own.
    pub(crate) fn home(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("afm-portraits-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    pub(crate) fn head() -> Vec<u8> {
        jpeg(&vec![90; (SIZE.0 * SIZE.1 * 3) as usize], SIZE.0, SIZE.1, 60).unwrap()
    }

    pub(crate) fn job(man: &str) -> Job {
        Job {
            pic: PicId { world: "7".into(), man: man.into(), shot: "c1-2026".into() },
            name: format!("Man {man}"),
            words: format!("Turn this drawn head into {man}."),
            after: None,
        }
    }

    #[test]
    fn the_waiting_list_keeps_the_order_and_no_man_twice() {
        let f = Folder::of(&home("queue"));
        for m in ["b", "a", "b", "c"] {
            f.wait_for(&job(m), &head()).unwrap();
        }
        let men: Vec<String> = f.waiting().into_iter().map(|(_, j)| j.pic.man).collect();
        assert_eq!(men, ["b", "a", "c"]);
        // A half-written place is thrown out, not made.
        std::fs::create_dir_all(f.path().join("queue/0-x")).unwrap();
        assert_eq!(f.waiting().len(), 3);
        f.clear_waiting();
        assert!(f.waiting().is_empty());
    }

    #[test]
    fn only_the_right_head_and_a_safe_name_are_taken() {
        let f = Folder::of(&home("checks"));
        assert!(f.wait_for(&job("a"), b"GIF89a").is_err());
        let little = jpeg(&vec![1; 40 * 50 * 3], 40, 50, 60).unwrap();
        assert!(f.wait_for(&job("a"), &little).unwrap_err().contains("40 x 50"));
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend([SIZE.0.to_be_bytes(), SIZE.1.to_be_bytes()].concat());
        png.push(8);
        assert_eq!(check_head(&png), Ok(()));
        assert!(f.wait_for(&job("../../saves"), &head()).is_err());
        assert!(f.waiting().is_empty());
    }

    #[test]
    fn a_portrait_is_kept_with_its_small_one() {
        let f = Folder::of(&home("keep"));
        let pic = job("a").pic;
        assert!(f.keep(&pic, &[0xFF, 0xD8, 1, 2]).is_err() && !f.has(&pic));
        f.keep(&pic, &head()).unwrap();
        assert!(f.has(&pic));
        let small = std::fs::read(f.small(&pic)).unwrap();
        let mut d = zune_jpeg::JpegDecoder::new(zune_jpeg::zune_core::bytestream::ZCursor::new(&small[..]));
        let px = d.decode().unwrap();
        assert_eq!(d.dimensions(), Some((224, 280)));
        assert!(px.iter().all(|&p| p.abs_diff(90) < 4), "the same grey");
        // Nothing half-written is left behind.
        let left = std::fs::read_dir(f.picture(&pic).parent().unwrap()).unwrap().count();
        assert_eq!(left, 2);
        assert!(f.room().is_ok());
    }

    #[test]
    fn settings_start_off_at_ten_dollars_and_a_damaged_file_never_spends() {
        let f = Folder::of(&home("settings"));
        assert_eq!(f.settings(), Settings { on: false, limit: 10_000_000_000, agreed: vec![], go_on: 0 });
        f.set(&Settings { on: true, ..Settings::default() }).unwrap();
        assert!(f.settings().on);
        std::fs::write(f.path().join("settings.json"), "{ not json").unwrap();
        assert!(!f.settings().on);
    }
}
