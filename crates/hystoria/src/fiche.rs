use crate::allure::{self, Allure};
use crate::charte;
use crate::{blason, clans, dans, logique, metiers, personnage, royaumes};
use mod_api::{
    ClientHost, DrawContext, Flow, IPayloadContext, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent,
    ServerHost, Text, ToClient, ToServer,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;

mod menu;
pub(crate) use menu::{BOUCLIER, CY, H, L, PERSO, RESULTAT, armure, artisanat, sac};
pub use menu::{
    caractere_inventaire, cliquer_inventaire, cliquer_parure, dessiner_bulle, dessiner_inventaire,
    dessiner_suivi, disposer, molette_inventaire, tick_inventaire, touche_inventaire,
};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

const LIMITE_NOTE: usize = 200;
const LIMITE_RECHERCHE: usize = 24;

#[derive(mod_api::Wire, Clone)]
pub struct DemandeFiche {
    pub cle: String,
    pub note: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct ContenuFiche {
    pub contenu: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<ContenuFiche>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<DemandeFiche>> = OnceLock::new();

#[derive(Serialize, Deserialize, Clone, Default)]
struct Personne {
    cle: String,
    nom: String,
    peuple: String,
    genre: String,
    origine: String,
    rencontre: u64,
    note: String,
    couches: Vec<(String, u32)>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct InfoMetier {
    nom: String,
    icone: String,
    rang: u8,
    niveau: u32,
    xp: u32,
    debut: u32,
    fin: u32,
    plafond: u32,
    gains: Vec<(String, u32)>,
    permis: Vec<(u8, String)>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct InfoRoyaume {
    id: String,
    nom: String,
    maison: String,
    devise: String,
    couleur: u32,
    rang: u8,
    ennemis: Vec<String>,
    #[serde(default)]
    seigneur: bool,
    #[serde(default)]
    hostilites: Vec<String>,
    #[serde(default)]
    membres: Vec<(String, String, u8)>,
    #[serde(default)]
    clans: Vec<(u32, String, String, bool)>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct Membre {
    cle: String,
    nom: String,
    chef: bool,
    moi: bool,
    couches: Vec<(String, u32)>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct InfoClan {
    nom: String,
    chef: bool,
    creation: u64,
    max: usize,
    membres: Vec<Membre>,
    invites: Vec<(String, String)>,
    invitables: Vec<(String, String)>,
    #[serde(default)]
    hostilites: Vec<String>,
    #[serde(default)]
    royaume: Option<(String, String, u32, String)>,
    #[serde(default)]
    blason: Vec<(String, u8)>,
    #[serde(default)]
    fond: u32,
    #[serde(default)]
    devise: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct Donnees {
    clan: Option<InfoClan>,
    invitations: Vec<(u32, String)>,
    royaume: Option<InfoRoyaume>,
    royaumes: Vec<InfoRoyaume>,
    rangs: Vec<String>,
    prenom: String,
    nom: String,
    genre: String,
    peuple: String,
    origine: String,
    histoire: String,
    creation: u64,
    maintenant: u64,
    finies: usize,
    en_cours: usize,
    allure: Option<Allure>,
    taille: f32,
    largeur: f32,
    oreilles: bool,
    visage: String,
    gens: Vec<Personne>,
    metier: Option<InfoMetier>,
    metiers: Vec<(String, String, String)>,
}



pub fn recevoir_demande(_: DemandeFiche, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum Champ {
    Recherche,
    Note,
    Clan,
    Motif,
    Devise,
}

#[derive(Clone)]
enum Action {
    Personne(String),
    Focus(Champ),
    Clan(String, String),
    Royaume(String, String),
    Calque(usize),
    AjouterCalque,
    Deplacer(usize, isize),
    RetirerCalque(usize),
    Motif(String),
    Teinte(u8),
    Enregistrer,
    AnnulerBlason,
    Onglet(u8),
    Quete(String),
    Terminees(bool),
    Suivre(String),
    Abandonner(String),
    Carte,
    Inviter,
    Viser(String),
    Fermer,
    Rien,
}

#[derive(Default)]
struct Fiche {
    recu: bool,
    donnees: std::sync::Arc<Donnees>,
    onglet: u8,
    selection: String,
    recherche: String,
    note: String,
    note_de: String,
    focus: Option<Champ>,
    defilement: usize,
    defilement_histoire: usize,
    zones: Vec<([f32; 4], Action)>,
    image: u64,
    saisie: bool,
    envois: Vec<DemandeFiche>,
    nom_clan: String,
    motif: String,
    page: usize,
    gestion: bool,
    confirmation: Option<(String, String)>,
    edition: Option<Vec<(String, u8)>>,
    calque: usize,
    devise: String,
    quete: String,
    terminees: bool,
    suivie: String,
    invitation: bool,
    vise: String,
    defile_motifs: usize,
    defile_quetes: usize,
}

static FICHE: LazyLock<Mutex<Fiche>> = LazyLock::new(|| Mutex::new(Fiche::default()));

pub fn envois() -> Vec<DemandeFiche> {
    std::mem::take(&mut FICHE.lock().unwrap().envois)
}

fn blason_modifie(fiche: &Fiche) -> bool {
    match (&fiche.edition, &fiche.donnees.clan) {
        (Some(edition), Some(clan)) => *edition != clan.blason || fiche.devise != clan.devise,
        _ => false,
    }
}

fn quitter_blason(fiche: &mut Fiche, cible: u8) -> bool {
    if fiche.onglet != 3 || cible == 3 || !blason_modifie(fiche) {
        return true;
    }
    let cle = cible.to_string();
    if fiche
        .confirmation
        .as_ref()
        .is_some_and(|(v, a)| v == "quitter_blason" && *a == cle)
    {
        fiche.confirmation = None;
        return true;
    }
    fiche.confirmation = Some(("quitter_blason".to_string(), cle));
    false
}

pub(crate) fn onglet() -> u8 {
    FICHE.lock().unwrap().onglet
}

fn changer_onglet(fiche: &mut Fiche, onglet: u8) {
    fiche.edition = None;
    if fiche.focus == Some(Champ::Note) {
        sauver_note(fiche);
    }
    fiche.onglet = onglet;
    fiche.focus = None;
    fiche.saisie = false;
    crate::journal::marquer(onglet == 5);
    if onglet == 5 {
        crate::journal::demander();
    }
    if onglet == 3 {
        fiche.edition = fiche
            .donnees
            .clan
            .as_ref()
            .filter(|c| c.chef)
            .map(|c| c.blason.clone());
        fiche.devise = fiche
            .donnees
            .clan
            .as_ref()
            .map(|c| c.devise.clone())
            .unwrap_or_default();
        fiche.calque = 0;
    }
    menu::disposer_onglet(onglet);
}

pub fn recevoir_contenu(valeur: ContenuFiche, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut fiche = FICHE.lock().unwrap();
    fiche.donnees = std::sync::Arc::new(
        serde_json::from_str(&crate::recoller(&valeur.contenu)).unwrap_or_default(),
    );
    fiche.recu = true;
    if !fiche.donnees.gens.iter().any(|g| g.cle == fiche.selection) {
        let premiere = fiche
            .donnees
            .gens
            .first()
            .map(|g| g.cle.clone())
            .unwrap_or_default();
        choisir(&mut fiche, premiere);
    } else if fiche.focus != Some(Champ::Note) {
        let cle = fiche.selection.clone();
        choisir(&mut fiche, cle);
    }
    Ok(())
}

fn choisir(fiche: &mut Fiche, cle: String) {
    sauver_note(fiche);
    fiche.note = fiche
        .donnees
        .gens
        .iter()
        .find(|g| g.cle == cle)
        .map(|g| g.note.clone())
        .unwrap_or_default();
    fiche.note_de = cle.clone();
    fiche.selection = cle;
}

fn sauver_note(fiche: &mut Fiche) {
    if fiche.note_de.is_empty() {
        return;
    }
    let avant = fiche
        .donnees
        .gens
        .iter()
        .find(|g| g.cle == fiche.note_de)
        .map(|g| g.note.clone());
    if avant.as_deref().is_some_and(|n| n != fiche.note.trim()) {
        let cle = fiche.note_de.clone();
        let note = fiche.note.trim().to_string();
        if let Some(personne) = std::sync::Arc::make_mut(&mut fiche.donnees)
            .gens
            .iter_mut()
            .find(|g| g.cle == cle)
        {
            personne.note = note.clone();
        }
        fiche.envois.push(DemandeFiche { cle, note });
    }
}

fn duree(secondes: u64) -> String {
    let jours = secondes / 86_400;
    match jours {
        0 => "aujourd'hui".to_string(),
        1 => "hier".to_string(),
        n => format!("il y a {n} jours"),
    }
}

fn tete(draw: &mut dyn DrawContext, couches: &[(String, u32)], [x, y]: [f32; 2], taille: i32) {
    draw.fill(
        [x - 1.0, y - 1.0, taille as f32 + 2.0, taille as f32 + 2.0],
        crate::theme::NOIR,
    );
    if couches.is_empty() {
        draw.fill([x, y, taille as f32, taille as f32], 0xFFB89A7A);
        return;
    }
    let mut ordres = Vec::new();
    for (u, v) in [(8.0, 8.0), (40.0, 8.0)] {
        for (texture, teinte) in couches {
            ordres.push(charte::Morceau {
                texture: texture.clone(),
                zone: [x.round(), y.round(), taille as f32, taille as f32],
                uv: [u, v],
                src: [8, 8],
                tex: [64, 64],
                teinte: 0xFF000000 | teinte,
            });
        }
    }
    charte::peindre(draw, &ordres);
}

fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    let souris = event.screen.mouse;
    let action = fiche
        .zones
        .iter()
        .rev()
        .find(|(zone, _)| dans(*zone, souris))
        .map_or(Action::Rien, |(_, action)| action.clone());
    if !matches!(action, Action::Focus(Champ::Note)) && fiche.focus == Some(Champ::Note) {
        sauver_note(&mut fiche);
    }
    match action {
        Action::Onglet(o) => {
            if !quitter_blason(&mut fiche, o) {
                return Flow::Cancel;
            }
            changer_onglet(&mut fiche, o);
        }
        Action::Quete(id) => {
            fiche.quete = id;
            fiche.confirmation = None;
        }
        Action::Terminees(t) => {
            fiche.terminees = t;
            fiche.quete.clear();
        }
        Action::Suivre(id) => {
            fiche.suivie = if fiche.suivie == id {
                String::new()
            } else {
                id
            };
        }
        Action::Abandonner(id) => {
            let confirme = fiche
                .confirmation
                .as_ref()
                .is_some_and(|(v, a)| v == "abandon" && *a == id);
            if confirme {
                fiche.confirmation = None;
                crate::journal::abandonner(id);
            } else {
                fiche.confirmation = Some(("abandon".to_string(), id));
            }
        }
        Action::Carte => {
            if !quitter_blason(&mut fiche, 6) {
                return Flow::Cancel;
            }
            if fiche.focus == Some(Champ::Note) {
                sauver_note(&mut fiche);
            }
            menu::CARTE.store(true, Ordering::Relaxed);
        }
        Action::Fermer => {}
        Action::Inviter => fiche.invitation = !fiche.invitation,
        Action::Viser(id) => fiche.vise = id,
        Action::Personne(cle) => {
            choisir(&mut fiche, cle);
            fiche.focus = None;
        }
        Action::Focus(champ) => fiche.focus = Some(champ),
        Action::Royaume(verbe, arg) => {
            let confirme = fiche
                .confirmation
                .as_ref()
                .is_some_and(|(v, a)| *v == verbe && *a == arg);
            if verbe == "hostilite" && !confirme {
                fiche.confirmation = Some((verbe, arg));
            } else {
                let note = if verbe == "hostilite" {
                    std::mem::take(&mut fiche.motif)
                } else {
                    String::new()
                };
                fiche.envois.push(DemandeFiche {
                    cle: format!("royaume:{verbe}:{arg}"),
                    note,
                });
                fiche.confirmation = None;
                fiche.focus = None;
            }
        }
        Action::Calque(i) => fiche.calque = i,
        Action::AjouterCalque => {
            let mut nouveau = None;
            if let Some(c) = fiche.edition.as_mut()
                && c.len() < blason::MAX_CALQUES
            {
                c.push(("stripe_center".to_string(), 15));
                nouveau = Some(c.len() - 1);
            }
            if let Some(n) = nouveau {
                fiche.calque = n;
            }
        }
        Action::Deplacer(i, pas) => {
            let mut nouveau = None;
            if let Some(c) = fiche.edition.as_mut() {
                let j = i as isize + pas;
                if i < c.len() && j >= 0 && (j as usize) < c.len() {
                    c.swap(i, j as usize);
                    nouveau = Some(j as usize);
                }
            }
            if let Some(j) = nouveau {
                fiche.calque = j;
            }
        }
        Action::RetirerCalque(i) => {
            let reste = fiche
                .edition
                .as_mut()
                .map(|c| {
                    if i < c.len() {
                        c.remove(i);
                    }
                    c.len()
                })
                .unwrap_or(0);
            fiche.calque = fiche.calque.min(reste.saturating_sub(1));
        }
        Action::Motif(id) => {
            let i = fiche.calque;
            if let Some(c) = fiche.edition.as_mut().and_then(|c| c.get_mut(i)) {
                c.0 = id;
            }
        }
        Action::Teinte(t) => {
            let i = fiche.calque;
            if let Some(c) = fiche.edition.as_mut().and_then(|c| c.get_mut(i)) {
                c.1 = t;
            }
        }
        Action::Enregistrer => {
            if let Some(c) = fiche.edition.take() {
                let cle = format!("clan:blason:{}", blason::encoder(&c));
                let note = std::mem::take(&mut fiche.devise);
                fiche.envois.push(DemandeFiche { cle, note });
                fiche.focus = None;
            }
        }
        Action::AnnulerBlason => {
            fiche.edition = None;
            fiche.focus = None;
        }
        Action::Clan(verbe, arg) => {
            let danger = matches!(verbe.as_str(), "quitter" | "exclure" | "dissoudre");
            let confirme = fiche
                .confirmation
                .as_ref()
                .is_some_and(|(v, a)| *v == verbe && *a == arg);
            if danger && !confirme {
                fiche.confirmation = Some((verbe, arg));
            } else {
                let note = if matches!(verbe.as_str(), "fonder" | "renommer") {
                    std::mem::take(&mut fiche.nom_clan)
                } else {
                    String::new()
                };
                fiche.envois.push(DemandeFiche {
                    cle: format!("clan:{verbe}:{arg}"),
                    note,
                });
                fiche.confirmation = None;
                fiche.focus = None;
                if verbe == "quitter" || verbe == "dissoudre" {
                    fiche.gestion = false;
                }
            }
        }
        Action::Rien => {
            fiche.focus = None;
            fiche.confirmation = None;
        }
    }
    Flow::Cancel
}

fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    match (event.key, fiche.focus) {
        ("key.keyboard.escape", Some(champ)) => {
            if champ == Champ::Note {
                sauver_note(&mut fiche);
            }
            fiche.focus = None;
            Flow::Cancel
        }
        ("key.keyboard.enter" | "key.keyboard.keypad.enter", Some(champ)) => {
            if champ == Champ::Note {
                sauver_note(&mut fiche);
            }
            fiche.focus = None;
            Flow::Cancel
        }
        ("key.keyboard.backspace", Some(Champ::Recherche)) => {
            fiche.recherche.pop();
            fiche.defilement = 0;
            Flow::Cancel
        }
        ("key.keyboard.backspace", Some(Champ::Note)) => {
            fiche.note.pop();
            Flow::Cancel
        }
        ("key.keyboard.backspace", Some(Champ::Clan)) => {
            fiche.nom_clan.pop();
            Flow::Cancel
        }
        ("key.keyboard.backspace", Some(Champ::Devise)) => {
            fiche.devise.pop();
            Flow::Cancel
        }
        ("key.keyboard.backspace", Some(Champ::Motif)) => {
            fiche.motif.pop();
            Flow::Cancel
        }
        (_, Some(_)) => Flow::Cancel,
        _ => Flow::Continue,
    }
}

fn caractere(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    if event.c.is_control() {
        return Flow::Cancel;
    }
    match fiche.focus {
        Some(Champ::Recherche) if fiche.recherche.chars().count() < LIMITE_RECHERCHE => {
            fiche.recherche.push(event.c);
            fiche.defilement = 0;
        }
        Some(Champ::Note) if fiche.note.chars().count() < LIMITE_NOTE => fiche.note.push(event.c),
        Some(Champ::Clan) if fiche.nom_clan.chars().count() < 24 => fiche.nom_clan.push(event.c),
        Some(Champ::Motif) if fiche.motif.chars().count() < 120 => fiche.motif.push(event.c),
        Some(Champ::Devise) if fiche.devise.chars().count() < blason::LIMITE_DEVISE => {
            fiche.devise.push(event.c)
        }
        _ => {}
    }
    Flow::Cancel
}
