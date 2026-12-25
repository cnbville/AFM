//! fork_check <std|crew> <seconds>: copies of a busy program that start
//! threads of the standard library, or a crew's (the engine's own file).
#[path = "../../../crates/afm-engine/src/crew.rs"]
mod crew;
use std::time::{Duration, Instant};
struct D(Vec<u8>);
impl Drop for D {
    fn drop(&mut self) {
        std::hint::black_box(&self.0);
    }
}
thread_local! { static T: D = D(vec![1; 200]); }
fn pack(tx: std::sync::mpsc::SyncSender<Vec<u8>>) {
    T.with(|t| std::hint::black_box(t.0.len()));
    for _ in 0..3 {
        tx.send(vec![1u8; 100_000]).unwrap();
    }
}
fn copy(crew: bool) -> i32 {
    let (tx, rx) = std::sync::mpsc::sync_channel(2);
    let sum = |rx: std::sync::mpsc::Receiver<Vec<u8>>| rx.into_iter().map(|b| b.len()).sum::<usize>();
    let n = if crew {
        let hands = (0..4).map(|_| { let tx = tx.clone(); Box::new(move || pack(tx)) as crew::Hand }).collect();
        drop(tx);
        crew::run(hands, || sum(rx)).unwrap()
    } else {
        std::thread::scope(|s| {
            for _ in 0..4 { let tx = tx.clone(); s.spawn(move || pack(tx)); }
            drop(tx);
            sum(rx)
        })
    };
    if n == 1_200_000 { 0 } else { 4 }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (crew, secs) = (a[1] == "crew", a[2].parse().unwrap());
    for _ in 0..3 {
        std::thread::spawn(|| loop {
            std::thread::scope(|s| for _ in 0..4 { s.spawn(|| T.with(|t| std::hint::black_box(t.0.len()))); });
        });
    }
    let (t0, mut n, mut hung, mut bad) = (Instant::now(), 0u32, 0u32, 0u32);
    while t0.elapsed() < Duration::from_secs(secs) {
        n += 1;
        let p = unsafe { libc::fork() };
        if p == 0 { let c = copy(crew); unsafe { libc::_exit(c) } }
        let (t, mut st) = (Instant::now(), 0);
        while unsafe { libc::waitpid(p, &mut st, libc::WNOHANG) } != p {
            if t.elapsed() > Duration::from_secs(4) {
                hung += 1;
                if hung == 1 && cfg!(target_os = "macos") {
                    let _ = std::process::Command::new("sample").args([&p.to_string(), "1", "-mayDie"]).status();
                }
                unsafe { libc::kill(p, libc::SIGKILL); libc::waitpid(p, &mut st, 0); }
                st = 0;
                break;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        bad += (st != 0) as u32;
    }
    println!("{}: {n} copies, {hung} hung, {bad} ended badly", a[1]);
}
