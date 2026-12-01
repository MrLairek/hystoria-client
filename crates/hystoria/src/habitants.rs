use crate::stockage::{ConfigPath, Fichiers};
use crate::{Horaire, Pnj};
use mod_api::{PlayerRef, ServerHost};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

pub const TAG_COMMUN: &str = "hystoria_pnj";
pub const TYPE_VIVANT: &str = "hystoria:pnj";

#[derive(Serialize, Deserialize, Clone)]
pub struct Place {
    pub dimension: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: f32,
}











pub fn tag(id: &str) -> String {
    format!("{TAG_COMMUN}_{id}")
}

fn base64(octets: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for bloc in octets.chunks(3) {
        let n = (bloc[0] as u32) << 16
            | (*bloc.get(1).unwrap_or(&0) as u32) << 8
            | *bloc.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= bloc.len() {
                s.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn nettoyer(texte: &str) -> String {
    texte.replace(['"', '\\'], "")
}

pub fn nbt(pnj: &Pnj, monde: bool) -> String {
    let modele = if pnj.modele == "fin" { "slim" } else { "wide" };
    let pose = match pnj.pose.as_str() {
        "accroupi" => "crouching",
        "allonge" => "sleeping",
        _ => "standing",
    };
    let vie = if pnj.vie.is_finite() && pnj.vie > 0.0 {
        pnj.vie
    } else {
        20.0
    };
    let profil = if let Some(url) = crate::corps::adresse_skin(&pnj.skin_url) {
        let metadonnees = if modele == "slim" {
            ",\"metadata\":{\"model\":\"slim\"}"
        } else {
            ""
        };
        let json = format!(
            "{{\"textures\":{{\"SKIN\":{{\"url\":\"{}\"{metadonnees}}}}}}}",
            nettoyer(&url)
        );
        format!(
            "profile:{{properties:[{{name:\"textures\",value:\"{}\"}}],model:\"{modele}\"}}",
            base64(json.as_bytes())
        )
    } else {
        format!(
            "profile:{{texture:\"hystoria:entity/pnj/{}\",model:\"{modele}\"}}",
            nettoyer(&pnj.skin)
        )
    };
    let mut champs = vec![
        profil,
        format!("pose:\"{pose}\""),
        "immovable:1b".to_string(),
        "Silent:1b".to_string(),
        format!("Invulnerable:{}b", u8::from(pnj.invulnerable)),
        format!("attributes:[{{id:\"minecraft:max_health\",base:{vie}d}}]"),
        format!("Health:{vie}f"),
    ];
    let equipement: Vec<String> = [
        ("mainhand", &pnj.equipement.main),
        ("offhand", &pnj.equipement.secondaire),
        ("head", &pnj.equipement.tete),
        ("chest", &pnj.equipement.torse),
        ("legs", &pnj.equipement.jambes),
        ("feet", &pnj.equipement.pieds),
    ]
    .into_iter()
    .filter(|(_, objet)| !objet.trim().is_empty())
    .map(|(emplacement, objet)| {
        format!(
            "{emplacement}:{{id:\"{}\",count:1}}",
            nettoyer(objet.trim())
        )
    })
    .collect();
    if !equipement.is_empty() {
        champs.push(format!("equipment:{{{}}}", equipement.join(",")));
    }
    if monde {
        champs.retain(|champ| {
            !(champ.starts_with("profile:") && !champ.contains("properties:"))
                && !champ.starts_with("pose:")
                && !champ.starts_with("immovable:")
                && !champ.starts_with("attributes:")
        });
        champs.push(format!("attributes:[{{id:\"minecraft:max_health\",base:{vie}d}},{{id:\"minecraft:knockback_resistance\",base:1d}}]"));
        champs.push("DespawnDelay:0".to_string());
        champs.push("Offers:{Recipes:[]}".to_string());
        champs.push(
            "drop_chances:{mainhand:0f,offhand:0f,head:0f,chest:0f,legs:0f,feet:0f}".to_string(),
        );
    }
    if monde {
        champs.push(format!("Tags:[\"{TAG_COMMUN}\",\"{}\"]", tag(&pnj.id)));
        champs.push("PersistenceRequired:1b".to_string());
        champs.push(format!("CustomName:\"{}\"", nettoyer(&pnj.nom)));
        champs.push("CustomNameVisible:1b".to_string());
        if pnj.titre.trim().is_empty() {
            champs.push("hide_description:1b".to_string());
        } else {
            champs.push(format!("description:\"{}\"", nettoyer(&pnj.titre)));
        }
    } else {
        champs.push("hide_description:1b".to_string());
    }
    format!("{{{}}}", champs.join(","))
}

pub fn horaire_actif(routine: &[Horaire], heure: u32) -> Option<usize> {
    let rangs = 0..routine.len();
    rangs
        .clone()
        .filter(|&rang| routine[rang].heure <= heure)
        .max_by_key(|&rang| routine[rang].heure)
        .or_else(|| rangs.max_by_key(|&rang| routine[rang].heure))
}











