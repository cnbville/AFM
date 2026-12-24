// The real quit.rs behind a page that asks as the game's page does.
#[path = "../../../app/src-tauri/src/quit.rs"]
mod quit;
use std::io::Write;
fn log(line: &str) {
    let p = std::env::var("QC_LOG").unwrap();
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap(), "{line}").unwrap();
}
#[tauri::command]
fn note(line: String) { log(&line); }
#[tauri::command]
fn mode() -> String { std::env::var("QC_MODE").unwrap() }
// A save: seconds of work off the main thread.
#[tauri::command]
async fn save() -> String {
    tauri::async_runtime::spawn_blocking(|| std::thread::sleep(std::time::Duration::from_secs(5))).await.unwrap();
    "saved".into()
}
// A real mouse click at a place in the window, through the app's own events.
#[tauri::command]
fn click(x: f64, y: f64) {
    #[cfg(target_os = "macos")]
    dispatch2::DispatchQueue::main().exec_async(move || unsafe {
        use objc2::{class, msg_send, runtime::AnyObject, encode::{Encode, Encoding}};
        #[repr(C)] #[derive(Clone, Copy)] struct P(f64, f64);
        unsafe impl Encode for P { const ENCODING: Encoding = Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]); }
        #[repr(C)] #[derive(Clone, Copy)] struct R(P, P2);
        #[repr(C)] #[derive(Clone, Copy)] struct P2(f64, f64);
        unsafe impl Encode for P2 { const ENCODING: Encoding = Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double]); }
        unsafe impl Encode for R { const ENCODING: Encoding = Encoding::Struct("CGRect", &[P::ENCODING, P2::ENCODING]); }
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let wins: *mut AnyObject = msg_send![app, windows];
        let w: *mut AnyObject = msg_send![wins, firstObject];
        let view: *mut AnyObject = msg_send![w, contentView];
        let b: R = msg_send![view, bounds];
        let n: isize = msg_send![w, windowNumber];
        let none: *mut AnyObject = std::ptr::null_mut();
        for kind in [1usize, 2] {
            let e: *mut AnyObject = msg_send![class!(NSEvent), mouseEventWithType: kind, location: P(x, b.1.1 - y), modifierFlags: 0usize, timestamp: 0f64, windowNumber: n, context: none, eventNumber: 0isize, clickCount: 1isize, pressure: 1f32];
            let _: () = msg_send![app, postEvent: e, atStart: false];
        }
    });
    let _ = (x, y);
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![quit::quit_ready, quit::quit_answer, note, mode, save, click])
        .setup(|_app| {
            #[cfg(target_os = "macos")]
            quit::watch(_app.handle());
            log("started");
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap()
        .run(|_, e| if let tauri::RunEvent::Exit = e { log("exit event") });
}
