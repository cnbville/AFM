//! Plays AFM in a browser: serves the app's screens (`app/ui`) and the
//! game's commands on localhost, the same commands the desktop app calls.
//! For testing and for playing where the desktop app isn't built.
//! Usage: afm_play [port] [ui folder] [game folder]
//!
//! Fresh load (speed lane SP8, `docs/design/fresh-load.md`): `afm_play --game
//! <game folder>` is the game alone, in its own process, serving commands on
//! its pipes; with `AFM_FRESH_LOAD=1` the browser server runs the game that
//! way (the desktop app's path, so the cloud machine measures it). Without it
//! the game stays in this process, as before.
//!
//! Portraits of your own team (`docs/design/portraits.md`): here they are
//! always made by the pretend service, so a browser session never pays for
//! one. `afm_play --portraits <game folder>` is their worker, in its own
//! process.

use afm_game::Game;
use afm_game::studio::{self, NoBox, Studio};

/// Live talks in the browser build (`afm-ai`). `AFM_AI_FAKE=1` plays every call
/// on the fake client, which needs no key and spends nothing: this is how the
/// screens are built and seen. `AFM_AI_KEY` is a key for development, a name of
/// the game's own so it can never pick up a key set for something else. The key
/// is never printed, and never put in a browser session on the fake's behalf.
fn live_talk_from_env(game: &mut Game) {
    let fake = std::env::var("AFM_AI_FAKE").is_ok_and(|v| v == "1");
    if fake {
        game.ai.use_browser_fake();
        println!("Live talks: the fake client (AFM_AI_FAKE=1). Nothing leaves this machine.");
    }
    let key = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if key.trim().is_empty() {
        return;
    }
    match game.ai.set_key(&key) {
        Ok(()) if fake => println!("Live talks: AFM_AI_KEY kept in memory, but the fake answers every call."),
        Ok(()) => println!("Live talks: key ending ...{} from AFM_AI_KEY.", game.ai.key_tail().unwrap_or_default()),
        Err(e) => eprintln!("Live talks: AFM_AI_KEY is not used. {e}"),
    }
}

/// The game in its own process (`--game`): the live talks fake or key from
/// the environment, then commands until the pipe closes.
#[cfg(unix)]
fn serve_game(args: &[String]) -> ! {
    let home = args.get(2).map(std::path::PathBuf::from).unwrap_or_else(afm_game::default_home);
    afm_game::host::serve_stdio(home, live_talk_from_env)
}

/// The game's answer as the page reads it, from the game in this process or
/// in its own.
enum Engine {
    Here(Box<Game>),
    #[cfg(unix)]
    Apart(Box<afm_game::host::Host>),
}

impl Engine {
    fn call(&mut self, cmd: &str, args: &serde_json::Value) -> Result<String, String> {
        match self {
            Engine::Here(g) => g.call(cmd, args).map(|v| v.to_string()),
            #[cfg(unix)]
            Engine::Apart(h) => h.call(cmd, args),
        }
    }

    fn reply(&mut self, cmd: &str, args: &serde_json::Value, studio: &mut Studio) -> String {
        let r = if studio::owns(cmd) { studio.call(cmd, args, |c, a| self.call(c, a)) } else { self.call(cmd, args) };
        match r {
            Ok(text) => format!("{{\"ok\":{text}}}"),
            Err(e) => serde_json::json!({ "err": e }).to_string(),
        }
    }
}

/// The game in this process, or (`AFM_FRESH_LOAD=1`) the game in its own.
fn start_engine(home: std::path::PathBuf) -> Engine {
    #[cfg(unix)]
    if std::env::var("AFM_FRESH_LOAD").is_ok_and(|v| v == "1") {
        let exe = std::env::current_exe().expect("this program's own file");
        let mut host = afm_game::host::Host::new(exe, vec!["--game".into(), home.clone().into()], home);
        host.start().expect("the game process did not start");
        println!("Fresh load: the game runs in its own process (AFM_FRESH_LOAD=1).");
        return Engine::Apart(Box::new(host));
    }
    let mut game = Game::new(home);
    live_talk_from_env(&mut game);
    Engine::Here(Box::new(game))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // SAFETY: the first thing this program does, before any other thread.
    unsafe { std::env::set_var("AFM_PORTRAITS_FAKE", "1") };
    if args.get(1).is_some_and(|a| a == "--portraits") {
        let home = args.get(2).map(std::path::PathBuf::from).unwrap_or_else(afm_game::default_home);
        studio::work(&home);
    }
    #[cfg(unix)]
    if args.get(1).is_some_and(|a| a == "--game") {
        serve_game(&args);
    }
    let port: u16 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(7700);
    let ui = std::path::PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "app/ui".into()));
    let home = args.get(3).map(std::path::PathBuf::from).unwrap_or_else(afm_game::default_home);
    let exe = std::env::current_exe().expect("this program's own file");
    let worker = vec!["--portraits".into(), home.clone().into()];
    let mut studio = Studio::new(exe, worker, &home, Box::new(NoBox));
    studio.wake();
    let mut game = start_engine(home);
    let server = tiny_http::Server::http(("127.0.0.1", port)).expect("port in use");
    println!("AFM on http://127.0.0.1:{port}");
    for mut req in server.incoming_requests() {
        let url = req.url().to_string();
        if let Some(cmd) = url.strip_prefix("/api/") {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let args: serde_json::Value = serde_json::from_str(&body).unwrap_or(serde_json::Value::Null);
            let t = std::time::Instant::now();
            let reply = game.reply(cmd, &args, &mut studio);
            eprintln!("{cmd} {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
            let resp = tiny_http::Response::from_string(reply)
                .with_header("Content-Type: application/json".parse::<tiny_http::Header>().unwrap());
            let _ = req.respond(resp);
            continue;
        }
        let rel = url.split('?').next().unwrap_or("/").trim_start_matches('/');
        let rel = if rel.is_empty() { "index.html" } else { rel };
        let path = ui.join(rel);
        let ok = path.canonicalize().ok().zip(ui.canonicalize().ok()).is_some_and(|(p, u)| p.starts_with(u));
        match std::fs::read(&path) {
            Ok(bytes) if ok => {
                let ct = match path.extension().and_then(|e| e.to_str()) {
                    Some("html") => "text/html; charset=utf-8",
                    Some("css") => "text/css",
                    Some("js") => "text/javascript",
                    Some("svg") => "image/svg+xml",
                    Some("woff2") => "font/woff2",
                    Some("wasm") => "application/wasm",
                    Some("ttf") => "font/ttf",
                    Some("png") => "image/png",
                    Some("jpg" | "jpeg") => "image/jpeg",
                    _ => "application/octet-stream",
                };
                let resp = tiny_http::Response::from_data(bytes)
                    .with_header(format!("Content-Type: {ct}").parse::<tiny_http::Header>().unwrap());
                let _ = req.respond(resp);
            }
            _ => {
                let _ = req.respond(tiny_http::Response::from_string("not found").with_status_code(404));
            }
        }
    }
}
