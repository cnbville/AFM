//! AFM on the desktop (section 8, topic 9): one window with the screens in
//! `app/ui`, and one command, `call`, that hands a screen's request to the
//! game. The game runs in a process of its own, this program started again
//! with `--game` (fresh load, speed lane SP8, `docs/design/fresh-load.md`),
//! so a long Continue never freezes the window and a load throws the old
//! world away by ending its process instead of freeing it piece by piece.
//! The portraits' worker is a third process, this program with `--portraits`
//! (`afm_game::studio`), there only once portraits are on.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use afm_game::host::Host;
use afm_game::studio::{self, KeyBox, Studio};
use serde_json::{Value, json};
use tauri::Manager;
use tauri::menu::{Menu, MenuItem};

mod keychain;
mod quit;

/// Where the older builds' signed updates are kept: each build's own release
/// on the AFM repository (`app-<build>`), with a manifest (`downgrade.json`,
/// written by .github/scripts/mac-publish.sh) that points at that release's
/// own app file. The normal update manifest always points at the newest one.
const RELEASES: &str = "https://github.com/cnbville/AFM/releases/download";

/// The game's process and its pipes. One call at a time, as always: the lock
/// goes round the pipe.
struct Engine(Arc<Mutex<Host>>);

/// The portraits' worker and its key, under a lock of its own: a question
/// from the Keychain or a picture on its way never holds up the game.
struct Portraits(Arc<Mutex<Studio>>);

/// The portraits' key in the Keychain, beside the live talks key.
struct PortraitKey;

impl KeyBox for PortraitKey {
    fn get(&self) -> Result<Option<String>, String> {
        keychain::get(keychain::PORTRAITS)
    }
    fn set(&self, key: &str) -> Result<(), String> {
        keychain::set(keychain::PORTRAITS, key)
    }
    fn clear(&self) -> Result<(), String> {
        keychain::clear(keychain::PORTRAITS)
    }
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
async fn call(
    engine: tauri::State<'_, Engine>,
    portraits: tauri::State<'_, Portraits>,
    cmd: String,
    args: Value,
) -> Result<tauri::ipc::Response, String> {
    let host = engine.0.clone();
    let studio = portraits.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if studio::owns(&cmd) {
            let r = locked(&studio).call(&cmd, &args, |c, a| locked(&host).call(c, a));
            return r.map(tauri::ipc::Response::new);
        }
        let asked = Instant::now();
        let mut h = locked(&host);
        let waited = asked.elapsed();
        // The game's answer goes to the page as it came: one copy, no parse.
        let r = h.call(&cmd, &args);
        slow_call(h.home(), &cmd, waited, asked.elapsed());
        if !(matches!(cmd.as_str(), "ai_key_set" | "ai_key_clear") && r.is_ok()) {
            return r.map(tauri::ipc::Response::new);
        }
        // The Keychain may stop to ask the person (a new build is signed
        // afresh), so it runs with the game unlocked: the screens must not
        // freeze behind a question.
        drop(h);
        let saved = follow_keychain(&cmd, &args);
        locked(&host).key_status(&cmd, &args, saved).map(tauri::ipc::Response::new)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Installs build `build` of AFM over this one, newer or older (Settings,
/// "Other versions"; app/ui/versions.js). The update is the one the build was
/// published with, signed with the same key, so the updater checks it as it
/// checks any update; only the rule "install it only if it is newer" is
/// lifted, for this one call. Progress goes to the page as `version-progress`
/// events. The app is not restarted here: the page does that once it has
/// asked about any career or download in progress.
#[tauri::command]
async fn install_version(app: tauri::AppHandle, build: u32) -> Result<String, String> {
    use tauri_plugin_updater::UpdaterExt;
    let url: tauri::Url =
        format!("{RELEASES}/app-{build}/downgrade.json").parse().map_err(|e| format!("Not a build to install: {e}"))?;
    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|e| e.to_string())?
        .version_comparator(|current, release| release.version != current)
        .build()
        .map_err(|e| e.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|e| format!("Could not reach build {build}: {e}"))?
        .ok_or_else(|| format!("This already is build {build}."))?;
    fetch_install(&app, &update, "version-progress")
        .await
        .map_err(|e| format!("Build {build} did not install: {e}"))?;
    Ok(update.version.clone())
}

/// Installs the newest build from the public downloads page (`plugins.updater`
/// in tauri.conf.json), the one app.js `checkUpdate` found. Progress goes to
/// the page as `update-progress` events. Answers the version installed, which
/// is the newest at this moment even if a newer one came out since the page
/// looked.
#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<String, String> {
    use tauri_plugin_updater::UpdaterExt;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| format!("The downloads page can't be reached ({e})"))?
        .ok_or("This is already the newest version")?;
    fetch_install(&app, &update, "update-progress").await?;
    Ok(update.version.clone())
}

/// Downloads a signed update and installs it. When the update's manifest
/// offers this copy a patch (afm-patch: only what changed since this build,
/// for this Mac's chip, about 4 MB where the whole app is 122), it downloads
/// that and rebuilds the update from this copy's own program; a patch that
/// can't be had or doesn't rebuild the signed update falls back to the whole
/// download. Both come down in pieces over eight connections (the game's
/// `jobs::fetch_update`, the way worlds come down), not the updater's own
/// download, which is one connection and runs at about 1 MB a second from
/// GitHub on a fast home line. The updater checks the signature against the
/// key built into this app before it touches anything, as its own download
/// does, so a rebuilt update that isn't the build's to the byte never
/// installs. Each update leaves a line in `logs/updates.log`.
async fn fetch_install(
    app: &tauri::AppHandle,
    update: &tauri_plugin_updater::Update,
    event: &'static str,
) -> Result<(), String> {
    use tauri::Emitter;
    let started = Instant::now();
    let way = format!("{} to {}", update.current_version, update.version);
    if let Some(chip) = afm_patch::Chip::running()
        && let Some(offer) = afm_patch::offer(&update.raw_json, chip, &update.current_version)
    {
        let size = offer.size;
        match patched(app, update, chip, offer, event).await {
            Ok(Ok(())) => {
                update_log(&format!("{way}: only the changes, {:.1} MB, {:.0} s", mb(size), secs(started)));
                return Ok(());
            }
            // The update itself was right but would not install (a copy run
            // from the dmg, a password prompt turned down): the whole app
            // would fail the same way.
            Ok(Err(e)) => {
                update_log(&format!("{way}: only the changes, but it did not install ({e})"));
                return Err(e);
            }
            Err(e) => update_log(&format!("{way}: the patch did not work, so the whole app ({e})")),
        }
    }
    let (url, tell) = (update.download_url.to_string(), app.clone());
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        afm_game::jobs::fetch_update(&url, &mut |got, total| {
            let _ = tell.emit(event, json!({ "got": got, "total": total }));
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    let size = bytes.len() as u64;
    update.install(bytes).map_err(|e| e.to_string())?;
    update_log(&format!("{way}: the whole app, {:.1} MB, {:.0} s", mb(size), secs(started)));
    Ok(())
}

/// The update rebuilt from the patch `offer` names and this copy's own
/// program (the file this program runs from, read in place), installed under
/// the rebuilt update's own signature, which the manifest gives beside the
/// patch. The outer error is the patch's (the whole download then), the inner
/// one the install's.
async fn patched(
    app: &tauri::AppHandle,
    update: &tauri_plugin_updater::Update,
    chip: afm_patch::Chip,
    offer: afm_patch::Offer,
    event: &'static str,
) -> Result<Result<(), String>, String> {
    use tauri::Emitter;
    let mut rebuilt = update.clone();
    rebuilt.signature = offer.signature.clone();
    let tell = app.clone();
    let archive = tauri::async_runtime::spawn_blocking(move || {
        let patch = afm_game::jobs::fetch_update(&offer.url, &mut |got, total| {
            let _ = tell.emit(event, json!({ "got": got, "total": total, "patch": true }));
        })?;
        let program = std::env::current_exe().map_err(|e| format!("This copy's program can't be found: {e}"))?;
        afm_patch::rebuild(&program, chip, &offer, &patch)
    })
    .await
    .map_err(|e| e.to_string())??;
    rebuilt.verify(&archive).map_err(|e| format!("the rebuilt update isn't the signed one: {e}"))?;
    Ok(rebuilt.install(archive).map_err(|e| e.to_string()))
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1e6
}

fn secs(since: Instant) -> f64 {
    since.elapsed().as_secs_f64()
}

/// One line for each update in `logs/updates.log` in the game folder: which
/// way it came (only the changes or the whole app), how big and how long, and
/// why a patch fell back, so an update on a player's Mac can be read
/// afterwards. Kept small: past 64 KB the old lines move to updates.old.log.
fn update_log(line: &str) {
    let dir = afm_game::default_home().join("logs");
    let path = dir.join("updates.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 64 * 1024) {
        let _ = std::fs::rename(&path, dir.join("updates.old.log"));
    }
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{at} {line}");
    }
}

/// The live talks key follows the Keychain (live talks lane 1): a key pasted
/// into settings is saved there, and a key cleared is removed. The game has
/// already checked and kept it in memory. An error is the plain note for the
/// screen (the key then lasts until AFM quits). The key is never logged.
fn follow_keychain(cmd: &str, args: &Value) -> Result<(), String> {
    if cmd == "ai_key_set" {
        let key = args.get("key").and_then(Value::as_str).unwrap_or("").trim();
        keychain::set(keychain::TALKS, key)
            .map_err(|e| format!("The key could not be saved in the Keychain, so it lasts until you quit AFM. ({e})"))
    } else {
        keychain::clear(keychain::TALKS)
            .map_err(|e| format!("The saved key could not be removed from the Keychain. ({e})"))
    }
}

/// A call that took two seconds or more goes into `logs/slow-calls.log` in
/// the game folder, with how long it waited for the game and how long in
/// all, so a freeze on a player's Mac can be read afterwards (2026-10-30).
fn slow_call(home: &Path, cmd: &str, waited: Duration, took: Duration) {
    if took < Duration::from_secs(2) {
        return;
    }
    let dir = home.join("logs");
    let path = dir.join("slow-calls.log");
    // Kept small: past 256 KB the old lines move to slow-calls.old.log.
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
        let _ = std::fs::rename(&path, dir.join("slow-calls.old.log"));
    }
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(
            f,
            "{at} {cmd} waited {:.1} s, took {:.1} s in all (app {})",
            waited.as_secs_f64(),
            took.as_secs_f64(),
            env!("CARGO_PKG_VERSION")
        );
    }
}

/// The Mac menu's Quit, ⌘Q.
const QUIT: &str = "quit";

/// Tauri's Mac menu with its Quit item replaced: the system's ends the program
/// at once, ours closes the window, so the page asks about an open career
/// first (app.js, `mayQuit`). The other ways out are in `quit.rs`.
fn menu(app: &tauri::AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::default(app)?;
    if let Some(own) = menu.items()?.first().and_then(|m| m.as_submenu()) {
        // Quit is the last item of the app's own menu.
        own.remove_at(own.items()?.len().saturating_sub(1))?;
        own.append(&MenuItem::with_id(app, QUIT, "Quit AFM", true, Some("CmdOrCtrl+Q"))?)?;
    }
    Ok(menu)
}

fn main() {
    // The game's own process: the same program started again, never a window.
    let mut argv = std::env::args().skip(1);
    let mode = argv.next();
    let mut folder = || argv.next().map(std::path::PathBuf::from).unwrap_or_else(afm_game::default_home);
    match mode.as_deref() {
        Some("--game") => afm_game::host::serve_stdio(folder(), |_| {}),
        Some("--portraits") => studio::work(&folder()),
        _ => {}
    }
    let home = afm_game::default_home();
    let exe = std::env::current_exe().expect("AFM's own program file");
    let worker = vec!["--portraits".into(), home.clone().into()];
    let studio = Arc::new(Mutex::new(Studio::new(exe.clone(), worker, &home, Box::new(PortraitKey))));
    let mut host = Host::new(exe, vec!["--game".into(), home.clone().into()], home);
    // The live talks key, saved in the Keychain, is handed to every game once.
    match keychain::get(keychain::TALKS) {
        Ok(Some(k)) => host.set_key(&k, true),
        Ok(None) => {}
        Err(e) => eprintln!("AFM: the Keychain would not give up the live talks key. {e}"),
    }
    // A game that won't start answers every call with why, and starts again.
    if let Err(e) = host.start() {
        eprintln!("AFM: the game did not start. {e}");
    }
    // Portraits still waiting go on, once the Keychain gives up their key.
    // Beside the window, which must not wait for that.
    let first = studio.clone();
    std::thread::spawn(move || locked(&first).wake());
    let mut builder = tauri::Builder::default();
    // Only the Mac has a menu bar.
    if cfg!(target_os = "macos") {
        builder = builder.menu(menu);
    }
    builder
        .on_menu_event(|app, ev| {
            if ev.id() != QUIT {
                return;
            }
            match app.get_webview_window("main") {
                Some(w) => {
                    // The question has to be seen.
                    let _ = w.unminimize();
                    let _ = w.show();
                    let _ = w.set_focus();
                    let _ = w.close();
                }
                None => app.exit(0),
            }
        })
        .plugin(tauri_plugin_dialog::init())
        // Updates itself from the public downloads page (`plugins.updater` in
        // tauri.conf.json; the screens check at start, app.js `checkUpdate`,
        // and install through `install_update`).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(Engine(Arc::new(Mutex::new(host))))
        .manage(Portraits(studio))
        .invoke_handler(tauri::generate_handler![
            call,
            install_version,
            install_update,
            quit::quit_ready,
            quit::quit_answer
        ])
        .setup(|_app| {
            #[cfg(target_os = "macos")]
            quit::watch(_app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("AFM could not start");
}
