use mod_api::{ClientHost, Identifier, ItemKey, ItemTooltipEvent};
use std::sync::OnceLock;

const LISTE: &[(&str, &str, u8)] = &include!("bijoux_liste.rs");

static CLES: OnceLock<Vec<(ItemKey, &'static str, u8)>> = OnceLock::new();

fn trouver(host: &dyn ClientHost, cle: ItemKey) -> Option<(&'static str, u8)> {
    CLES.get_or_init(|| {
        LISTE
            .iter()
            .filter_map(|(id, pierre, rang)| {
                let i = Identifier::parse(&format!("hystoria:{id}")).ok()?;
                Some((host.item_key(&i)?, *pierre, *rang))
            })
            .collect()
    })
    .iter()
    .find(|(c, ..)| *c == cle)
    .map(|(_, pierre, rang)| (*pierre, *rang))
}

fn bonus(pierre: &str, rang: u8) -> String {
    let r = f32::from(rang);
    match pierre {
        "malachite" => format!("+{} PV max", rang),
        "diamant" => format!("+{} armure", r * 0.5),
        "ambre" => format!("+{} % d'énergie récupérée", rang * 5),
        _ => format!("Faim {} % plus lente", rang * 5),
    }
}

pub fn infobulle(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let Some(stack) = event.stack.project() else {
        return;
    };
    if let Some((pierre, rang)) = trouver(host, stack.item()) {
        let _ = event
            .lines
            .push(mod_api::Text::literal(bonus(pierre, rang)), 0xFF7CC23A);
    }
}






