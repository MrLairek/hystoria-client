use crate::logique::{self, EntreeJournal};
use mod_api::{IPayloadContext, ToClient, ToServer};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

#[derive(mod_api::Wire, Clone)]
pub struct DemandeJournal {
    pub version: i32,
    pub abandon: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct ContenuJournal {
    pub entrees: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<ContenuJournal>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<DemandeJournal>> = OnceLock::new();
static A_DEMANDER: AtomicBool = AtomicBool::new(false);

pub fn recevoir_demande(_: DemandeJournal, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

#[derive(Default)]
struct Journal {
    ouvert: bool,
    entrees: std::sync::Arc<Vec<EntreeJournal>>,
    derniere_demande: Option<Instant>,
    abandon: Option<String>,
}

static JOURNAL: LazyLock<Mutex<Journal>> = LazyLock::new(|| Mutex::new(Journal::default()));

pub fn marquer(ouvert: bool) {
    JOURNAL.lock().unwrap().ouvert = ouvert;
}

pub fn recevoir_contenu(valeur: ContenuJournal, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut journal = JOURNAL.lock().unwrap();
    journal.entrees = std::sync::Arc::new(
        serde_json::from_str(&crate::recoller(&valeur.entrees)).unwrap_or_default(),
    );
    Ok(())
}

pub fn abandonner(id: String) {
    JOURNAL.lock().unwrap().abandon = Some(id);
}

pub fn entrees() -> std::sync::Arc<Vec<EntreeJournal>> {
    JOURNAL.lock().unwrap().entrees.clone()
}

pub fn demander() {
    A_DEMANDER.store(true, Ordering::Relaxed);
}

pub fn demande_a_envoyer() -> Option<DemandeJournal> {
    let mut journal = JOURNAL.lock().unwrap();
    let periodique = journal.ouvert
        && journal
            .derniere_demande
            .is_none_or(|instant| instant.elapsed().as_secs() >= 2);
    let abandon = journal.abandon.take();
    if A_DEMANDER.swap(false, Ordering::Relaxed) || periodique || abandon.is_some() {
        journal.derniere_demande = Some(Instant::now());
        return Some(DemandeJournal {
            version: 1,
            abandon: abandon.unwrap_or_default(),
        });
    }
    None
}
