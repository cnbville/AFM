//! Coach development: your ten attributes and your archetype's two
//! abilities on screen (`docs/design/coach-system-visualization-decisions.md`),
//! and what the setup page needs to pick an archetype. The numbers and the
//! rules are the engine's (`world::ten`); this only words them.

use afm_engine::world::ten::Attr;
use afm_engine::world::ten::archetype::{Archetype, Gift};
use serde_json::{Value, json};

/// The ten, in the order every page shows them.
pub(crate) fn attributes() -> Vec<Value> {
    Attr::ALL.iter().map(|&a| json!({ "key": a.key(), "name": a.name(), "builds": a.builds() })).collect()
}

fn gift(g: &Gift) -> Value {
    json!({
        "key": g.key, "name": g.name, "line": g.line,
        "steps": g.steps.iter().map(|s| json!({
            "college": s.college, "nfl": s.nfl, "earn_college": s.earn_college, "earn_nfl": s.earn_nfl,
        })).collect::<Vec<_>>(),
    })
}

/// The archetypes a career can start as.
pub(crate) fn archetypes() -> Vec<Value> {
    Archetype::ALL
        .iter()
        .map(|a| {
            let k = a.kind();
            json!({
                "key": k.key, "name": k.name, "line": k.line, "strong": k.strong, "price": k.price, "like": k.like,
                "start": k.start, "gifts": k.gifts.iter().map(|g| gift(g)).collect::<Vec<_>>(),
            })
        })
        .collect()
}
