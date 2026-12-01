use crate::logique;
use crate::stockage::{ConfigPath, Fichiers};
use mod_api::text::TextStyle;
use mod_api::{
    BlockDropsEvent, BlockState, ClientHost, DrawContext, HostBlockStates, IPayloadContext,
    Identifier, ItemKey, ItemStack, LevelHost, ParticleKey, ParticleOptions, PlayerRef, ServerHost,
    SoundSource, Text, ToClient,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

pub const RANGS: [&str; 3] = ["Apprenti", "Compagnon", "Maître"];
const PLAFONDS: [u32; 3] = [10, 20, 30];







pub fn plafond(rang: u8) -> u32 {
    PLAFONDS[(rang as usize).min(PLAFONDS.len() - 1)]
}




#[derive(mod_api::Wire, Clone)]
pub struct GainVersClient {
    pub texte: String,
}

pub static VERS_CLIENT: OnceLock<ToClient<GainVersClient>> = OnceLock::new();











#[derive(Default)]
struct Annonce {
    texte: String,
    total: u32,
    nom: String,
    debut: Option<Instant>,
    pensee: bool,
}

static METIER_LOCAL: Mutex<String> = Mutex::new(String::new());

pub fn metier_local() -> String {
    METIER_LOCAL.lock().unwrap().clone()
}

static ANNONCE: LazyLock<Mutex<Annonce>> = LazyLock::new(|| Mutex::new(Annonce::default()));

pub fn recevoir(valeur: GainVersClient, _: &mut dyn IPayloadContext) -> Result<(), String> {
    if let Some(metier) = valeur.texte.strip_prefix('=') {
        *METIER_LOCAL.lock().unwrap() = metier.to_string();
        return Ok(());
    }
    if let Some(pensee) = valeur.texte.strip_prefix('~') {
        let mut annonce = ANNONCE.lock().unwrap();
        annonce.texte = pensee.to_string();
        annonce.nom.clear();
        annonce.total = 0;
        annonce.pensee = true;
        annonce.debut = Some(Instant::now());
        return Ok(());
    }
    let Some((nombre, nom)) = valeur.texte.split_once('|') else {
        return Ok(());
    };
    let nombre: u32 = nombre.parse().unwrap_or(0);
    let mut annonce = ANNONCE.lock().unwrap();
    let recent = annonce
        .debut
        .is_some_and(|d| d.elapsed().as_millis() < 1500)
        && annonce.nom == nom;
    annonce.total = if recent {
        annonce.total + nombre
    } else {
        nombre
    };
    annonce.nom = nom.to_string();
    annonce.texte = format!("+{} · {}", annonce.total, nom);
    annonce.pensee = false;
    annonce.debut = Some(Instant::now());
    Ok(())
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let annonce = ANNONCE.lock().unwrap();
    let Some(debut) = annonce.debut else {
        return;
    };
    if host.mod_screen().is_some() {
        return;
    }
    let ecoule = debut.elapsed().as_secs_f32();
    let duree = if annonce.pensee { 4.5 } else { 2.5 };
    if ecoule > duree {
        return;
    }
    let alpha = if ecoule < duree - 0.5 {
        1.0
    } else {
        1.0 - (ecoule - duree + 0.5) / 0.5
    };
    let a = ((alpha * 255.0) as u32).max(5);
    let [l, h] = draw.size();
    let w = draw.text_width(&annonce.texte);
    let monte = (ecoule.min(0.25) / 0.25) * 4.0;
    let texte = if annonce.pensee {
        let mut style = TextStyle::default();
        style.italic = Some(true);
        Text::literal(annonce.texte.clone()).with_style(style)
    } else {
        Text::literal(annonce.texte.clone())
    };
    let couleur = (a << 24)
        | if annonce.pensee {
            0x00C9B79A
        } else {
            0x00E8C987
        };
    crate::charte::ecrire_texte(
        draw,
        &texte,
        [((l - w) / 2.0).round(), h - 44.0 - monte],
        1.0,
        couleur,
        true,
    );
}






pub fn minerai_reserve(id: &str) -> bool {
    id.starts_with("hystoria:minerai_")
}



pub static PARTICULE_BLOC: OnceLock<ParticleKey> = OnceLock::new();








