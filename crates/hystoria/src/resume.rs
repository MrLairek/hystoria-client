use crate::{allure, logique, personnage};
use mod_api::{IPayloadContext, PlayerRef, ServerHost, ToClient};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};



#[derive(mod_api::Wire, Clone)]
pub struct ResumeVersClient {
    pub contenu: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<ResumeVersClient>> = OnceLock::new();







pub fn recevoir(valeur: ResumeVersClient, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let texte = crate::recoller(&valeur.contenu);
    let dossier = std::path::Path::new("hystoria");
    std::fs::create_dir_all(dossier).map_err(|e| e.to_string())?;
    std::fs::write(dossier.join("personnage.json"), texte).map_err(|e| e.to_string())
}
