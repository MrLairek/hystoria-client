use crate::{habitants, logique};
use mod_api::{BlockEntityDrawContext, ClientHost, IPayloadContext, ServerHost, ToClient};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(mod_api::Wire, Clone)]
pub struct MarqueursVersClient {
    pub liste: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<MarqueursVersClient>> = OnceLock::new();
static MARQUEURS: LazyLock<Mutex<HashMap<u32, u8>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

const A_RENDRE: u8 = 1;
const DISPONIBLE: u8 = 2;
const EN_COURS: u8 = 3;
const MARCHAND: u8 = 4;

pub fn statut(entite: u32) -> Option<&'static str> {
    match MARQUEURS.lock().unwrap().get(&entite).copied()? {
        A_RENDRE => Some("Quête à rendre"),
        DISPONIBLE => Some("Quête disponible"),
        EN_COURS => Some("Quête en cours"),
        MARCHAND => Some("Marchand"),
        _ => None,
    }
}



pub fn recevoir(valeur: MarqueursVersClient, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let liste: Vec<(u32, u8)> =
        serde_json::from_str(&crate::recoller(&valeur.liste)).unwrap_or_default();
    *MARQUEURS.lock().unwrap() = liste.into_iter().collect();
    Ok(())
}

pub fn dessiner(
    host: &dyn ClientHost,
    entite: u32,
    corps: f32,
    draw: &mut dyn BlockEntityDrawContext,
) {
    let Some(genre) = MARQUEURS.lock().unwrap().get(&entite).copied() else {
        return;
    };
    let nom = match genre {
        A_RENDRE => "rendre",
        DISPONIBLE => "quete",
        EN_COURS => "en_cours",
        _ => "marchand",
    };
    let regard = host
        .local_player()
        .and_then(|joueur| joueur.entity().rotation(host))
        .map_or(0.0, |rotation| rotation[0]);
    let texture = format!("hystoria:entity/marqueur/{nom}");
    let d = 0.28;
    draw.push();
    draw.set_light(0x00F0_00F0);
    draw.translate([0.0, 3.0, 0.0]);
    draw.rotate_about([0.0, 1.0, 0.0], corps + 180.0 - regard, [0.0; 3]);
    let _ = draw.quad(
        &texture,
        [[-d, d, 0.0], [-d, -d, 0.0], [d, -d, 0.0], [d, d, 0.0]],
        [0.0, 0.0, 16.0, 16.0],
        0xFFFFFF,
    );
    draw.pop();
}
