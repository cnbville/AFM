//! Quit from the Dock's menu, logging out, restarting and shutting the Mac
//! down. macOS ends the program on these without closing its window, so the
//! page never got to ask about the open career. An app says whether it may
//! end in its delegate's `applicationShouldTerminate:`, which the window
//! library's delegate leaves out, so it is added here: macOS is told to wait,
//! the page asks its one question (app.js, `mayQuit`) and its answer goes
//! back. A no keeps AFM open, and stops the log out or shut down.

/// The page is listening for the question. Before that (and with no window)
/// there is no career to lose, and the app ends at once.
#[tauri::command]
pub fn quit_ready() {
    #[cfg(target_os = "macos")]
    mac::ready();
}

/// The page's answer: whether AFM may end.
#[tauri::command]
pub fn quit_answer(go: bool) {
    #[cfg(target_os = "macos")]
    mac::answer(go);
    let _ = go;
}

#[cfg(target_os = "macos")]
pub use mac::watch;

#[cfg(target_os = "macos")]
mod mac {
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{class, ffi, msg_send, sel};
    use tauri::{AppHandle, Emitter, Manager};

    /// `NSApplicationTerminateReply`.
    const CANCEL: usize = 0;
    const NOW: usize = 1;
    const LATER: usize = 2;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    static READY: AtomicBool = AtomicBool::new(false);
    /// macOS waits for the page's answer.
    static WAITING: AtomicBool = AtomicBool::new(false);

    /// Adds the question to the app's delegate. On the main thread, once the
    /// app runs.
    pub fn watch(app: &AppHandle) {
        let _ = APP.set(app.clone());
        // SAFETY: plain messages to the shared application on the main
        // thread; the method added has the signature its encoding says
        // (an unsigned long back, the object, the selector, one object).
        unsafe {
            let ns: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let delegate: *mut AnyObject = msg_send![ns, delegate];
            if delegate.is_null() {
                eprintln!("AFM: no application delegate, so Quit from the Dock can't ask first.");
                return;
            }
            let class = ffi::object_getClass(delegate) as *mut AnyClass;
            let asks: extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize = should_terminate;
            let asks =
                std::mem::transmute::<extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize, Imp>(asks);
            if !ffi::class_addMethod(class, sel!(applicationShouldTerminate:), asks, c"Q@:@".as_ptr()).as_bool() {
                eprintln!("AFM: the window library answers applicationShouldTerminate: itself now.");
            }
        }
    }

    pub fn ready() {
        READY.store(true, Ordering::SeqCst);
    }

    /// Whether the app may end now. macOS asks on the main thread and, told
    /// to wait, keeps the window running until `answer`.
    extern "C-unwind" fn should_terminate(_: *mut AnyObject, _: Sel, _: *mut AnyObject) -> usize {
        // Asked again with the question still open: that one is answered first.
        if WAITING.load(Ordering::SeqCst) {
            return CANCEL;
        }
        let window = APP.get().and_then(|a| a.get_webview_window("main"));
        let Some(w) = window.filter(|_| READY.load(Ordering::SeqCst)) else { return NOW };
        // The question has to be seen.
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        WAITING.store(true, Ordering::SeqCst);
        if w.emit("quit-asked", ()).is_err() {
            WAITING.store(false, Ordering::SeqCst);
            return NOW;
        }
        LATER
    }

    pub fn answer(go: bool) {
        if !WAITING.swap(false, Ordering::SeqCst) {
            return;
        }
        // On the main thread, after whatever it is doing: a yes ends the app,
        // which the window library must not be in the middle of a turn for.
        dispatch2::DispatchQueue::main().exec_async(move || {
            // SAFETY: a plain message to the shared application on the main thread.
            unsafe {
                let ns: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
                let _: () = msg_send![ns, replyToApplicationShouldTerminate: go];
            }
        });
    }
}
