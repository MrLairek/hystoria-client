use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};

static KIND: RwLock<Option<String>> = RwLock::new(None);
static DRAWING: AtomicBool = AtomicBool::new(false);

pub fn set_kind(kind: Option<String>) {
    *KIND.write().unwrap_or_else(|e| e.into_inner()) = kind;
}

pub fn kind() -> Option<String> {
    KIND.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn drawing() -> bool {
    DRAWING.load(Ordering::Relaxed)
}

pub(crate) fn set_drawing(drawing: bool) {
    DRAWING.store(drawing, Ordering::Relaxed);
}
