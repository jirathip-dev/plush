use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

use plush_sewn::{Outfit, Pattern, Sewn};

type Slot = Arc<OnceLock<Arc<Sewn>>>;

static BAKED: LazyLock<Mutex<HashMap<String, Slot>>> = LazyLock::new(Mutex::default);

/// `pattern` wearing `outfit`, baked once however many tests ask for it: the same input gives the same bytes, which `body` and `steps` hold on bakes of their own.
pub fn dressed(pattern: &Pattern, outfit: &Outfit) -> Arc<Sewn> {
    let key = format!("{pattern:?} {outfit:?}");
    let mut all = BAKED.lock().unwrap_or_else(PoisonError::into_inner);
    let slot = Arc::clone(all.entry(key).or_default());
    drop(all);
    let toy = slot.get_or_init(|| Arc::new(Sewn::dressed(pattern, outfit)));
    Arc::clone(toy)
}

pub fn bare(pattern: &Pattern) -> Arc<Sewn> {
    dressed(pattern, &Outfit::default())
}
