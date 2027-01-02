//! A crew's threads (`crew.rs`): every hand works beside the caller, on what
//! the caller lent it, and a panic comes back whole; and none is one of the
//! standard library's threads, which a forked copy can wait on forever. Real
//! autosaves in a busy game are `afm-game/tests/autosave_copies.rs`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::sync_channel;

use crate::crew::{Hand, run};

#[test]
fn the_hands_and_the_caller_work_at_once() {
    let lent = [3, 5, 7, 11];
    // Room for none: a hand only gets rid of its number while the caller reads.
    let (tx, rx) = sync_channel(0);
    let hands = lent
        .iter()
        .map(|n| {
            let tx = tx.clone();
            Box::new(move || tx.send(*n).unwrap()) as Hand
        })
        .collect();
    drop(tx);
    assert_eq!(run(hands, || rx.into_iter().sum::<i32>()).unwrap(), 26);
    assert_eq!(run(Vec::new(), || "alone").unwrap(), "alone");
}

#[test]
fn a_panic_comes_back_once_every_hand_is_done() {
    let done = AtomicUsize::new(0);
    let words = |f: &dyn Fn()| *catch_unwind(AssertUnwindSafe(f)).unwrap_err().downcast::<&str>().unwrap();
    let count = || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        done.fetch_add(1, Ordering::SeqCst);
    };
    // `resume_unwind` panics without a message in the test's output.
    let bad = || std::panic::resume_unwind(Box::new("a bug"));
    let in_hand = words(&|| run(vec![Box::new(count), Box::new(bad), Box::new(count)], || ()).unwrap());
    assert_eq!((in_hand, done.load(Ordering::SeqCst)), ("a bug", 2));
    let here = words(&|| run(vec![Box::new(count)], bad).unwrap());
    assert_eq!((here, done.load(Ordering::SeqCst)), ("a bug", 3));
}

/// Whether the standard library started this thread: it gives each of its
/// own a stack for signals, under the same lock a copy can hang on.
#[cfg(unix)]
fn librarys_own() -> bool {
    let mut s = std::mem::MaybeUninit::<libc::stack_t>::uninit();
    // SAFETY: only asks for this thread's signal stack.
    unsafe {
        assert_eq!(libc::sigaltstack(std::ptr::null(), s.as_mut_ptr()), 0);
        s.assume_init().ss_flags & libc::SS_DISABLE == 0
    }
}

#[cfg(unix)]
#[test]
fn no_hand_is_a_thread_of_the_standard_library() {
    assert!(std::thread::spawn(librarys_own).join().unwrap(), "the check no longer tells them apart");
    let theirs = AtomicUsize::new(0);
    let look = || {
        theirs.fetch_add(librarys_own() as usize, Ordering::SeqCst);
    };
    run(vec![Box::new(look), Box::new(look), Box::new(look)], || ()).unwrap();
    assert_eq!(theirs.load(Ordering::SeqCst), 0);
}

/// The caller only waits: `here` runs on a crew thread of its own, so a
/// forked copy never parks the thread that forked, whose wait object a Mac
/// doesn't carry into the copy (`crew.rs`, an autosave crash on 0.2.1390).
#[cfg(unix)]
#[test]
fn the_caller_only_waits() {
    // SAFETY: only asks which thread this is.
    let caller = unsafe { libc::pthread_self() } as usize;
    let here = run(vec![Box::new(|| ())], || {
        // SAFETY: as above.
        (unsafe { libc::pthread_self() } as usize, librarys_own())
    })
    .unwrap();
    assert_ne!(here.0, caller, "`here` ran on the caller's thread");
    assert!(!here.1, "`here` ran on one of the standard library's threads");
}

/// Copies of this process start a crew each while other threads start and
/// end without a pause: every copy ends. With the standard library's
/// threads about one in a hundred never did.
#[cfg(unix)]
#[test]
fn a_copy_never_waits_for_a_lock_left_shut() {
    use std::time::{Duration, Instant};
    let done = std::sync::atomic::AtomicBool::new(false);
    let copy = || {
        let (tx, rx) = sync_channel(1);
        let hands = (0..4)
            .map(|_| {
                let tx = tx.clone();
                Box::new(move || tx.send(vec![1u8; 10_000]).unwrap()) as Hand
            })
            .collect();
        drop(tx);
        run(hands, || rx.into_iter().map(|b| b.len()).sum::<usize>()).is_ok_and(|n| n == 40_000)
    };
    let failed = std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    std::thread::scope(|t| {
                        for _ in 0..4 {
                            t.spawn(|| std::hint::black_box(vec![1u8; 4096]));
                        }
                    });
                }
            });
        }
        let start = Instant::now();
        let mut failed = None;
        while failed.is_none() && start.elapsed() < Duration::from_secs(4) {
            // This thread waits once on a channel first, as a save by hand
            // does, so its parking holds a wait object from before the fork.
            let (tx, rx) = sync_channel(0);
            let late = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_micros(300));
                tx.send(()).unwrap();
            });
            rx.recv().unwrap();
            late.join().unwrap();
            // SAFETY: the copy runs one crew and leaves; the parent waits
            // for it, or ends it, by the number it was given.
            unsafe {
                let pid = libc::fork();
                assert!(pid >= 0, "{}", std::io::Error::last_os_error());
                if pid == 0 {
                    libc::_exit(if copy() { 0 } else { 1 });
                }
                let (from, mut status) = (Instant::now(), 0);
                while libc::waitpid(pid, &mut status, libc::WNOHANG) == 0 {
                    if from.elapsed() > Duration::from_secs(20) {
                        libc::kill(pid, libc::SIGKILL);
                    }
                    std::thread::sleep(Duration::from_micros(200));
                }
                failed = (status != 0).then_some(status);
            }
        }
        done.store(true, Ordering::Relaxed);
        failed
    });
    assert_eq!(failed, None, "a copy of the game hung or failed");
}

/// The season's packed rows and sealed frames are written by a copy too
/// (2027-01-02): until then both went through rayon, whose threads a copy
/// doesn't have, so from the middle of a season on every autosave hung until
/// the game ended it.
#[cfg(unix)]
#[test]
fn a_copy_writes_the_seasons_packed_rows() {
    use crate::calendar::{Date, Level};
    use crate::world::tally::{file::Frames, players};
    use std::time::{Duration, Instant};
    // The game's pool is up, as it always is by then.
    rayon::broadcast(|_| ());
    let mut men = players::Open::default();
    for id in 0..6_000u32 {
        men.add(Level::College, Date(0), 1, 1, players::Game { id, played: true, ..Default::default() });
    }
    // Then one man plays on, and the others' rows are packed.
    for week in 1..=3 {
        men.add(Level::College, Date(7 * week), 1, 1, players::Game { id: 0, played: true, ..Default::default() });
    }
    let mut games = Frames::default();
    for k in 0..6 {
        games.push(k, &vec![k as u8; 1000]);
        games.seal();
    }
    let whole = || (rmp_serde::to_vec_named(&men).unwrap().len(), rmp_serde::to_vec_named(&games).unwrap().len());
    assert!(men.held().1 > 5_000, "{:?}: the rows are packed", men.held());
    let here = whole();
    // SAFETY: the copy writes both to its own memory and leaves; the parent
    // waits for it, or ends it, by the number it was given.
    let status = unsafe {
        let pid = libc::fork();
        assert!(pid >= 0, "{}", std::io::Error::last_os_error());
        if pid == 0 {
            libc::_exit(if whole() == here { 0 } else { 1 });
        }
        let (from, mut status) = (Instant::now(), 0);
        while libc::waitpid(pid, &mut status, libc::WNOHANG) == 0 {
            if from.elapsed() > Duration::from_secs(20) {
                libc::kill(pid, libc::SIGKILL);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        status
    };
    assert_eq!(status, 0, "the copy hung or wrote something else");
}
