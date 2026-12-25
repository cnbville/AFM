//! Threads that a forked copy of the game can start.
//!
//! The autosave writes the world from a copy of the game (`fork`), and only
//! the thread that forked goes on in a copy. A lock that any other thread
//! held at that instant stays shut in the copy for good. The standard
//! library's own threads take one lock for the whole program each time one
//! starts and each time one ends (`LOCK` in its `stack_overflow/thread_info.rs`,
//! on Linux and on a Mac): when a thread of the game was starting or ending
//! at the fork, every thread the copy then started waited forever, and so
//! did the copy (seen on GitHub, 2026-12-24).
//!
//! A crew's threads come straight from the system (`pthread_create`), which
//! gets its own locks right in a copy. They never touch that lock, so
//! there is nothing to inherit. Whatever a save runs on many cores runs on
//! a crew, never on `std::thread` or rayon (a copy has none of its pool's
//! threads either, so waiting for one never ends).

/// What one thread of a crew does.
pub(crate) type Hand<'a> = Box<dyn FnOnce() + Send + 'a>;

/// Runs every hand on a thread of its own and `here` on this thread
/// meanwhile, and answers what `here` made once every hand is done. When the
/// system gives fewer threads than asked, the hands without one are dropped
/// and the rest do the work; with none at all this is its error, and `here`
/// doesn't run. A panic in a hand or in `here` goes on from this thread,
/// after the last hand is done.
#[cfg(unix)]
pub(crate) fn run<R>(hands: Vec<Hand<'_>>, here: impl FnOnce() -> R) -> std::io::Result<R> {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

    let asked = hands.len();
    let mut slots: Vec<Slot> = hands.into_iter().map(|h| Slot { hand: Some(h), panic: None }).collect();
    let first = slots.as_mut_ptr();
    let mut threads = Vec::with_capacity(asked);
    let mut refused = None;
    for i in 0..asked {
        // SAFETY: slot `i` is in the list, which neither moves nor goes
        // before every started thread is joined below, and only its own
        // thread touches it until then.
        match unsafe { start(first.add(i)) } {
            Ok(t) => threads.push(t),
            Err(e) => {
                refused = Some(e);
                break;
            }
        }
    }
    let started = threads.len();
    for i in started..asked {
        // SAFETY: no thread was started for these slots.
        unsafe { (*first.add(i)).hand = None };
    }
    let made = match refused {
        Some(e) if started == 0 => Err(e),
        _ => Ok(catch_unwind(AssertUnwindSafe(here))),
    };
    for t in threads {
        // SAFETY: each was started above and is joined once.
        unsafe { libc::pthread_join(t, std::ptr::null_mut()) };
    }
    if let Some(p) = slots.iter_mut().find_map(|s| s.panic.take()) {
        resume_unwind(p);
    }
    made.map(|r| r.unwrap_or_else(|p| resume_unwind(p)))
}

/// A hand on its way to its thread, and the panic that ended it.
#[cfg(unix)]
struct Slot<'a> {
    hand: Option<Hand<'a>>,
    panic: Option<Box<dyn std::any::Any + Send>>,
}

/// The room each thread has for its calls. The system only gives what is
/// used, and a Mac's own size (512 KB) is too small.
#[cfg(unix)]
const STACK: usize = 8 << 20;

/// Starts a thread on one slot.
///
/// # Safety
/// The slot must stay where it is, touched by nobody else, until the thread
/// is joined.
#[cfg(unix)]
unsafe fn start(slot: *mut Slot<'_>) -> std::io::Result<libc::pthread_t> {
    extern "C" fn go(slot: *mut libc::c_void) -> *mut libc::c_void {
        // SAFETY: the slot this thread was started on (`start`).
        let slot = unsafe { &mut *slot.cast::<Slot>() };
        if let Some(hand) = slot.hand.take() {
            slot.panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(hand)).err();
        }
        std::ptr::null_mut()
    }
    let ok = |code: i32| if code == 0 { Ok(()) } else { Err(std::io::Error::from_raw_os_error(code)) };
    let mut how = std::mem::MaybeUninit::<libc::pthread_attr_t>::uninit();
    let mut thread = std::mem::MaybeUninit::<libc::pthread_t>::uninit();
    // SAFETY: plain calls on local values, each made ready before it is
    // read; the slot is the caller's promise.
    unsafe {
        ok(libc::pthread_attr_init(how.as_mut_ptr()))?;
        let r = ok(libc::pthread_attr_setstacksize(how.as_mut_ptr(), STACK))
            .and_then(|()| ok(libc::pthread_create(thread.as_mut_ptr(), how.as_ptr(), go, slot.cast())));
        libc::pthread_attr_destroy(how.as_mut_ptr());
        r.map(|()| thread.assume_init())
    }
}

/// Where the game can't fork, the standard library's threads do.
#[cfg(not(unix))]
pub(crate) fn run<R>(hands: Vec<Hand<'_>>, here: impl FnOnce() -> R) -> std::io::Result<R> {
    std::thread::scope(|s| {
        let threads: Vec<_> = hands.into_iter().map(|h| s.spawn(h)).collect();
        let made = here();
        for t in threads {
            t.join().unwrap_or_else(|p| std::panic::resume_unwind(p));
        }
        Ok(made)
    })
}
