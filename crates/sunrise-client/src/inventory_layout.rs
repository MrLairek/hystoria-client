use std::sync::{Arc, RwLock};

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub slots: Vec<(usize, [f32; 2])>,
    pub preview: [f32; 4],
    pub preview_size: f32,
    pub book: [f32; 2],
}

static LAYOUT: RwLock<Option<Arc<Layout>>> = RwLock::new(None);
static CHESTS: RwLock<[Option<Arc<Layout>>; 7]> =
    RwLock::new([None, None, None, None, None, None, None]);

pub fn set_chest(rows: usize, layout: Option<Layout>) {
    if let Some(slot) = CHESTS
        .write()
        .unwrap_or_else(|e| e.into_inner())
        .get_mut(rows)
    {
        *slot = layout.map(Arc::new);
    }
}

pub fn chest(rows: usize) -> Option<Arc<Layout>> {
    CHESTS
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(rows)
        .cloned()
        .flatten()
}

pub fn set(layout: Option<Layout>) {
    *LAYOUT.write().unwrap_or_else(|e| e.into_inner()) = layout.map(Arc::new);
}

pub fn get() -> Option<Arc<Layout>> {
    LAYOUT.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn slot(i: usize) -> Option<(f32, f32)> {
    LAYOUT
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|l| l.slot(i))
}

impl Layout {
    pub fn slot(&self, i: usize) -> Option<(f32, f32)> {
        self.slots
            .iter()
            .find(|(s, _)| *s == i)
            .map(|(_, [x, y])| (*x, *y))
    }
}
