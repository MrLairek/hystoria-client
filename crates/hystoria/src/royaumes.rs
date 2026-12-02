use crate::logique;
use crate::stockage::{ConfigPath, Fichiers};
use mod_api::{PlayerRef, ServerHost, Text};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::sync::{LazyLock, Mutex};

#[derive(Deserialize, Clone, Default)]
pub struct Royaume {
    pub id: String,
    pub nom: String,
    pub maison: String,
    pub devise: String,
    pub couleur: String,
}

#[derive(Deserialize, Default)]
struct Donnees {
    #[serde(default)]
    membres_max_clan: usize,
    rangs: Vec<String>,
    royaumes: Vec<Royaume>,
}


static DONNEES: LazyLock<Donnees> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../donnees/royaumes.json")).unwrap_or_default()
});


pub fn membres_max_clan() -> usize {
    if DONNEES.membres_max_clan > 0 {
        DONNEES.membres_max_clan
    } else {
        5
    }
}











































