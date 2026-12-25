//! Does a forked copy crash when the thread that forked waits on a std
//! channel? Before the fork that thread waits once (as a save by hand does),
//! so its parking holds a wait object from before the fork.
use std::sync::mpsc::sync_channel;
use std::time::Duration;

fn park_once() {
    let (tx, rx) = sync_channel(0);
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        tx.send(()).unwrap();
    });
    rx.recv().unwrap();
    t.join().unwrap();
}

/// In the copy: a fresh system thread sends late, and the receiver waits.
fn copy_waits(on_own_thread: bool) -> i32 {
    extern "C" fn sender(p: *mut libc::c_void) -> *mut libc::c_void {
        let tx = unsafe { Box::from_raw(p.cast::<std::sync::mpsc::SyncSender<u32>>()) };
        unsafe { libc::usleep(100_000) };
        tx.send(7).unwrap();
        std::ptr::null_mut()
    }
    extern "C" fn receiver(p: *mut libc::c_void) -> *mut libc::c_void {
        let rx = unsafe { Box::from_raw(p.cast::<std::sync::mpsc::Receiver<u32>>()) };
        let got = rx.recv().unwrap();
        got as usize as *mut libc::c_void
    }
    let (tx, rx) = sync_channel::<u32>(0);
    unsafe {
        let mut s: libc::pthread_t = std::mem::zeroed();
        libc::pthread_create(&mut s, std::ptr::null(), sender, Box::into_raw(Box::new(tx)).cast());
        let got = if on_own_thread {
            let mut r: libc::pthread_t = std::mem::zeroed();
            libc::pthread_create(&mut r, std::ptr::null(), receiver, Box::into_raw(Box::new(rx)).cast());
            let mut out = std::ptr::null_mut();
            libc::pthread_join(r, &mut out);
            out as usize as u32
        } else {
            rx.recv().unwrap()
        };
        libc::pthread_join(s, std::ptr::null_mut());
        if got == 7 { 0 } else { 3 }
    }
}

fn run(on_own_thread: bool) -> String {
    park_once();
    // A second thread alive at the fork, as in the game.
    let (_keep, hold) = sync_channel::<()>(0);
    let busy = std::thread::spawn(move || {
        let _ = hold.recv_timeout(Duration::from_secs(5));
    });
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        let code = copy_waits(on_own_thread);
        unsafe { libc::_exit(code) };
    }
    let mut status = 0;
    unsafe { libc::waitpid(pid, &mut status, 0) };
    drop(_keep);
    busy.join().unwrap();
    let (sig, code) = (status & 0x7f, (status >> 8) & 0xff);
    if sig != 0 { format!("crashed, signal {sig}") } else { format!("exit {code}") }
}

fn main() {
    for round in 0..5 {
        println!("round {round}: waits on the forking thread: {}", run(false));
        println!("round {round}: waits on a thread of its own: {}", run(true));
    }
}
