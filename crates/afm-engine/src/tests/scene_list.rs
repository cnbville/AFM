//! The meeting list never drops a meeting that is still open (screen gaps
//! 12-22, gap 3): a summer of portal and family calls once deleted the
//! first team meeting on the calendar and a ruling counting down, with no
//! word. Only finished meetings make room.

use super::legacy::seat;
use crate::world::folk::scene::{self, KEPT, Kind, Scene};

#[test]
fn a_pile_of_calls_never_deletes_an_open_meeting() {
    let mut w = seat("college");
    // A new job files meetings of its own.
    let before = w.folk.scenes.len();
    let mut first = Scene::new(Kind::InstallMeeting, w.today.add(20), "Your first team meeting");
    first.stops = true;
    let first = scene::add(&mut w, first);
    // Far more open calls than the list keeps, none of them finished.
    for k in 0..KEPT + 40 {
        let mut s = Scene::new(Kind::FamilyCall, w.today, "A family calls");
        s.a = k as u64;
        s.stops = false;
        scene::add(&mut w, s);
    }
    assert_eq!(w.folk.scenes.len(), before + KEPT + 41, "every open meeting is kept");
    assert!(w.folk.scenes.iter().any(|s| s.id == first && !s.done), "the team meeting is still on");
    // Once the calls are over, the next meeting trims the finished ones
    // back to the list's size, and the open meeting stays.
    for s in w.folk.scenes.iter_mut().filter(|s| s.kind == Kind::FamilyCall) {
        s.done = true;
    }
    let mut last = Scene::new(Kind::FamilyCall, w.today, "One more call");
    last.stops = false;
    let last = scene::add(&mut w, last);
    let open = w.folk.scenes.iter().filter(|s| !s.done).count();
    assert_eq!(w.folk.scenes.len(), KEPT.max(open), "finished meetings make room down to the list's size");
    assert!(w.folk.scenes.iter().any(|s| s.id == first), "the team meeting is still on");
    assert!(w.folk.scenes.iter().any(|s| s.id == last), "the newest call is kept");
}
