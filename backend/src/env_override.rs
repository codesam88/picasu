//! Hermetic override seam for `PICASU_*` environment variables.
//!
//! `std::env::set_var`/`remove_var` are `unsafe` since the 2024 edition, so
//! tests cannot mutate the process environment. Library code reads every
//! `PICASU_*` variable through [`lookup`], which consults a process-wide
//! override map first and falls back to the real environment. Production
//! leaves the map empty, so behavior is unchanged; tests install overrides
//! hermetically. Sound under cargo-nextest (one process per test).

use std::collections::HashMap;
use std::sync::{LazyLock, PoisonError, RwLock};

// `HashMap::new` is not const on the supported toolchain, so the map is
// materialized on first lookup.
static OVERRIDES: LazyLock<RwLock<HashMap<String, String>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

/// Look up `key`: the override map first, then the real environment.
pub fn lookup(key: &str) -> Option<String> {
    let map = OVERRIDES.read().unwrap_or_else(PoisonError::into_inner);
    if let Some(v) = map.get(key) {
        return Some(v.clone());
    }
    drop(map);
    std::env::var(key).ok()
}

/// Install an override for `key`. Test seam; not used in production.
#[doc(hidden)]
pub fn set_override(key: impl Into<String>, value: impl Into<String>) {
    OVERRIDES
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(key.into(), value.into());
}

/// Remove the override for `key`. Test seam.
#[doc(hidden)]
pub fn remove_override(key: &str) {
    OVERRIDES
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(key);
}

/// Clear all overrides. Test seam.
#[doc(hidden)]
pub fn clear_overrides() {
    OVERRIDES
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}
