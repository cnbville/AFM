//! TEMPORARY trial switches from the environment (this lane only; never merged).
use std::sync::OnceLock;
macro_rules! knobs { ($($f:ident $n:literal),*) => { $(pub fn $f() -> f64 {
    static V: OnceLock<f64> = OnceLock::new();
    *V.get_or_init(|| std::env::var($n).ok().and_then(|x| x.parse().ok()).unwrap_or(0.0))
})* } }
knobs!(ask "K_ASK", once "K_ONCE", ret "K_RET", talk "K_TALK", x1 "K_X1", x2 "K_X2", x3 "K_X3", x4 "K_X4");
