use crate::stockage::{ConfigPath, Fichiers};
use mod_api::{Identifier, PlayerRef, RegistryEntry, ServerHost, Text};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{LazyLock, Mutex};

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Quete {
    pub titre: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub chapitre: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default)]
    pub objectifs: Vec<Objectif>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recompenses: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recompenses_texte: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suivante: Option<String>,
    #[serde(default)]
    pub fin_auto: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetable: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub delai_heures: u32,
}

fn is_zero(valeur: &u32) -> bool {
    *valeur == 0
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Objectif {
    #[serde(rename = "type")]
    pub genre: String,
    #[serde(default)]
    pub cible: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub etape: Option<String>,
    #[serde(default = "un")]
    pub nombre: u32,
    #[serde(default)]
    pub texte: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub z: f64,
    #[serde(default = "cinq")]
    pub rayon: f64,
}

impl Default for Objectif {
    fn default() -> Self {
        Objectif {
            genre: "apporter".to_string(),
            cible: String::new(),
            etape: None,
            nombre: 1,
            texte: String::new(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            rayon: 5.0,
        }
    }
}

fn un() -> u32 {
    1
}

fn cinq() -> f64 {
    5.0
}
















pub fn repetable(quete: &Quete) -> bool {
    quete
        .repetable
        .as_deref()
        .is_some_and(|valeur| !valeur.trim().is_empty() && valeur != "non")
}















#[derive(Serialize, Deserialize, Clone, Default)]
pub struct EntreeJournal {
    pub id: String,
    pub titre: String,
    pub chapitre: String,
    pub description: String,
    pub objectifs: Vec<(String, u32, u32)>,
    pub recompenses: Vec<String>,
    pub prete: bool,
    pub finie: bool,
    #[serde(default)]
    pub repetable: bool,
    #[serde(default)]
    pub attente: u64,
}



pub fn bloc_dans(host: &dyn mod_api::Host, bloc: mod_api::BlockKey, tag: &str) -> Option<bool> {
    let id = Identifier::parse(tag).ok()?;
    let tags = host.tags();
    tags.block_in_tag(bloc, tags.key(&id)?.typed())
}
