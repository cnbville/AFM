//! Trial only, never on main: sizes read from `AFM_TUNE` ("NAME=VALUE ...").

use std::collections::HashMap;
use std::sync::OnceLock;

static SIZES: OnceLock<HashMap<String, f64>> = OnceLock::new();

/// The size under trial, or today's.
pub fn get(name: &str, today: f64) -> f64 {
    let sizes = SIZES.get_or_init(|| {
        let said = std::env::var("AFM_TUNE").unwrap_or_default();
        said.split_whitespace()
            .map(|x| {
                let (k, v) = x.split_once('=').expect("AFM_TUNE: NAME=VALUE");
                (k.to_string(), v.parse().expect("AFM_TUNE: a number"))
            })
            .collect()
    });
    if sizes.is_empty() { today } else { sizes.get(name).copied().unwrap_or(today) }
}
