//! AFM on the desktop (section 8, topic 9): one window with the screens in
//! `app/ui`, and one command, `call`, that hands a screen's request to the
//! game. The game runs in a process of its own, this program started again
//! with `--game` (fresh load, speed lane SP8, `docs/design/fresh-load.md`),
//! so a long Continue never freezes the window and a load throws the old
//! world away by ending its process instead of freeing it piece by piece.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use afm_game::host::Host;
use serde_json::{Value, json};

mod keychain;

/// Where the older builds' signed updates are kept: each build's own release
/// on the AFM repository (`app-<build>`), with a manifest (`downgrade.json`,
/// written by .github/scripts/mac-publish.sh) that points at that release's
/// own app file. The normal update manifest always points at the newest one.
const RELEASES: &str = "https://github.com/cnbville/AFM/releases/download";

/// The game's process and its pipes. One call at a time, as always: the lock
/// goes round the pipe.
struct Engine(Arc<Mutex<Host>>);

fn locked(host: &Mutex<Host>) -> MutexGuard<'_, Host> {
    host.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
async fn call(engine: tauri::State<'_, Engine>, cmd: String, args: Value) -> Result<tauri::ipc::Response, String> {
    let host = engine.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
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

/// Downloads a signed update in pieces over eight connections (the game's
/// `jobs::fetch_update`, the way worlds come down), not the updater's own
/// download, which is one connection and runs at about 1 MB a second from
/// GitHub on a fast home line. The updater's `install` checks the signature
/// against the key built into this app before it touches anything, as its
/// own download does.
async fn fetch_install(
    app: &tauri::AppHandle,
    update: &tauri_plugin_updater::Update,
    event: &'static str,
) -> Result<(), String> {
    use tauri::Emitter;
    let (url, tell) = (update.download_url.to_string(), app.clone());
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        afm_game::jobs::fetch_update(&url, &mut |got, total| {
            let _ = tell.emit(event, json!({ "got": got, "total": total }));
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    update.install(bytes).map_err(|e| e.to_string())
}

/// The live talks key follows the Keychain (live talks lane 1): a key pasted
/// into settings is saved there, and a key cleared is removed. The game has
/// already checked and kept it in memory. An error is the plain note for the
/// screen (the key then lasts until AFM quits). The key is never logged.
fn follow_keychain(cmd: &str, args: &Value) -> Result<(), String> {
    if cmd == "ai_key_set" {
        let key = args.get("key").and_then(Value::as_str).unwrap_or("").trim();
        keychain::set(key)
            .map_err(|e| format!("The key could not be saved in the Keychain, so it lasts until you quit AFM. ({e})"))
    } else {
        keychain::clear().map_err(|e| format!("The saved key could not be removed from the Keychain. ({e})"))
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

fn main() {
    // The game's own process: the same program started again, never a window.
    let mut argv = std::env::args().skip(1);
    if argv.next().as_deref() == Some("--game") {
        let home = argv.next().map(std::path::PathBuf::from).unwrap_or_else(afm_game::default_home);
        afm_game::host::serve_stdio(home, |_| {});
    }
    let home = afm_game::default_home();
    let exe = std::env::current_exe().expect("AFM's own program file");
    let mut host = Host::new(exe, vec!["--game".into(), home.clone().into()], home);
    // The live talks key, saved in the Keychain, is handed to every game once.
    match keychain::get() {
        Ok(Some(k)) => host.set_key(&k, true),
        Ok(None) => {}
        Err(e) => eprintln!("AFM: the Keychain would not give up the live talks key. {e}"),
    }
    // A game that won't start answers every call with why, and starts again.
    if let Err(e) = host.start() {
        eprintln!("AFM: the game did not start. {e}");
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Updates itself from the public downloads page (`plugins.updater` in
        // tauri.conf.json; the screens check at start, app.js `checkUpdate`,
        // and install through `install_update`).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(Engine(Arc::new(Mutex::new(host))))
        .invoke_handler(tauri::generate_handler![call, install_version, install_update])
        .run(tauri::generate_context!())
        .expect("AFM could not start");
}
