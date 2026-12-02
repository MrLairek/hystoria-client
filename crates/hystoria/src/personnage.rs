use crate::allure::{self, Allure, Vu};
use crate::stockage::{ConfigPath, Fichiers};
use crate::theme as t;
use crate::{dans, logique};
use mod_api::{
    Flow, GuiEntity, GuiEntityLook, GuiEntityView, IPayloadContext, PlayerRef,
    ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenRenderPostEvent, ServerHost, Text, ToClient, ToServer,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

pub const DONNEES: &str = include_str!("../donnees/personnage.json");
const LIMITE_HISTOIRE: usize = 600;



#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Peuple {
    pub id: String,
    pub nom: String,
    pub taille: f64,
    #[serde(default)]
    pub largeur: f64,
    #[serde(default)]
    pub oreilles: bool,
    #[serde(default)]
    pub visage: String,
    pub description: String,
    #[serde(default)]
    pub peaux: Vec<String>,
    #[serde(default)]
    pub masculin: String,
    #[serde(default)]
    pub feminin: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Choix {
    pub id: String,
    pub nom: String,
    #[serde(default)]
    pub peint: Option<String>,
    #[serde(default)]
    pub cubes: Vec<allure::Cube>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Donnees {
    pub peuples: Vec<Peuple>,
    pub origines: Vec<String>,
    #[serde(default)]
    pub cheveux: Vec<Choix>,
    #[serde(default)]
    pub barbes: Vec<Choix>,
    #[serde(default)]
    pub tenues: Vec<Choix>,
    #[serde(default)]
    pub couleurs_cheveux: Vec<String>,
    #[serde(default)]
    pub couleurs_yeux: Vec<String>,
    #[serde(default)]
    pub couleurs_tenue: Vec<String>,
    #[serde(default)]
    pub noms_cheveux: Vec<String>,
    #[serde(default)]
    pub noms_yeux: Vec<String>,
}

fn palette(liste: &[String]) -> Vec<u32> {
    liste.iter().map(|c| allure::couleur(c)).collect()
}

pub fn donnees() -> Donnees {
    serde_json::from_str(DONNEES).unwrap_or_default()
}

#[derive(mod_api::Wire, Clone)]
pub struct OuvrirCreation {
    pub message: String,
    pub fermer: bool,
    pub modifier: bool,
    pub peuple: String,
    pub allure: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct FicheVersServeur {
    pub prenom: String,
    pub nom: String,
    pub genre: String,
    pub peuple: String,
    pub origine: String,
    pub histoire: String,
    pub allure: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct NomsVersClient {
    pub liste: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<OuvrirCreation>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<FicheVersServeur>> = OnceLock::new();
pub static NOMS_VERS_CLIENT: OnceLock<ToClient<NomsVersClient>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);



















pub fn recevoir_fiche(_: FicheVersServeur, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}








pub fn recevoir_noms(valeur: NomsVersClient, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let liste: Vec<Vu> = valeur
        .liste
        .iter()
        .filter_map(|texte| serde_json::from_str(texte).ok())
        .collect();
    *allure::VUS.lock().unwrap() = liste.into_iter().map(|vu| (vu.entite, vu)).collect();
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Champ {
    Prenom,
    Nom,
    Histoire,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Style {
    Cheveux,
    Barbe,
    Tenue,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Teinte {
    Peau,
    Yeux,
    Cheveux,
    Pointes,
    Tenue,
    Bas,
}

#[derive(Clone, Debug)]
enum Action {
    Focus(Champ),
    Genre(&'static str),
    Peuple(String),
    Origine(String),
    Page(u8),
    Carrure(bool),
    Style(Style, i32),
    Teinte(Teinte, u32),
    Choisir(Style, String),
    Pivoter(f32),
    Valider,
    Tourner,
    Rien,
}

#[derive(Default)]
struct Creation {
    ouvert: bool,
    donnees: Donnees,
    prenom: String,
    nom: String,
    genre: String,
    peuple: String,
    origine: String,
    histoire: String,
    focus: Option<Champ>,
    message: String,
    zones: Vec<([f32; 4], Action)>,
    image: u64,
    envoi: Option<FicheVersServeur>,
    page: u8,
    modifier: bool,
    allure: Allure,
    rotation: f32,
    saisie: bool,
}

static CREATION: LazyLock<Mutex<Creation>> = LazyLock::new(|| Mutex::new(Creation::default()));

pub fn ouvert() -> bool {
    CREATION.lock().unwrap().ouvert
}

pub fn marquer(ouvert: bool) {
    CREATION.lock().unwrap().ouvert = ouvert;
    if !ouvert {
        allure::montrer_apercu(None);
    }
}

pub fn envoi() -> Option<FicheVersServeur> {
    CREATION.lock().unwrap().envoi.take()
}

fn peuple_de(creation: &Creation) -> Option<Peuple> {
    let peuples = &creation.donnees.peuples;
    peuples
        .iter()
        .find(|p| p.id == creation.peuple)
        .or(peuples.first())
        .cloned()
}

fn ajuster(creation: &mut Creation) {
    let donnees = creation.donnees.clone();
    let peaux = peuple_de(creation)
        .map(|p| palette(&p.peaux))
        .unwrap_or_default();
    let a = &mut creation.allure;
    let garder = |valeur: &mut u32, liste: &[u32]| {
        if !liste.is_empty() && !liste.contains(valeur) {
            *valeur = liste[0];
        }
    };
    garder(&mut a.peau, &peaux);
    garder(&mut a.yeux, &palette(&donnees.couleurs_yeux));
    garder(&mut a.teinte_cheveux, &palette(&donnees.couleurs_cheveux));
    if a.pointes
        .is_some_and(|c| !palette(&donnees.couleurs_cheveux).contains(&c))
    {
        a.pointes = None;
    }
    garder(&mut a.teinte_tenue, &palette(&donnees.couleurs_tenue));
    garder(&mut a.teinte_bas, &palette(&donnees.couleurs_tenue));
    let garder_style = |valeur: &mut String, liste: &[Choix]| {
        if !liste.is_empty() && !liste.iter().any(|c| c.id == *valeur) {
            *valeur = liste[0].id.clone();
        }
    };
    garder_style(&mut a.cheveux, &donnees.cheveux);
    garder_style(&mut a.barbe, &donnees.barbes);
    garder_style(&mut a.tenue, &donnees.tenues);
}

pub fn recevoir_ouverture(
    valeur: OuvrirCreation,
    _: &mut dyn IPayloadContext,
) -> Result<(), String> {
    let mut creation = CREATION.lock().unwrap();
    if valeur.fermer {
        creation.message.clear();
        A_FERMER.store(true, Ordering::Relaxed);
        return Ok(());
    }
    creation.donnees = donnees();
    if !valeur.message.is_empty() {
        creation.message = valeur.message;
    }
    if !creation.ouvert {
        creation.modifier = valeur.modifier;
        creation.message.clear();
        if valeur.modifier {
            creation.page = 1;
            creation.peuple = valeur.peuple;
            if let Ok(actuelle) = serde_json::from_str::<Allure>(&valeur.allure) {
                creation.allure = actuelle;
            }
        } else {
            creation.page = 0;
            if creation.focus.is_none() && creation.prenom.is_empty() {
                creation.focus = Some(Champ::Prenom);
            }
        }
        ajuster(&mut creation);
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
    Ok(())
}

const SANS: u32 = u32::MAX;

fn champ_texte(
    draw: &mut dyn mod_api::DrawContext,
    zone: [f32; 4],
    valeur: &str,
    actif: bool,
    exemple: &str,
    image: u64,
) {
    t::cadre(
        draw,
        zone,
        t::CASE,
        if actif { t::OR_FONCE } else { t::BORD },
    );
    draw.fill([zone[0] + 1.0, zone[1] + 1.0, zone[2] - 2.0, 1.0], t::NOIR);
    let y = zone[1] + (zone[3] - 8.0) / 2.0;
    if valeur.is_empty() && !actif {
        t::texte(draw, exemple, [zone[0] + 5.0, y], 8, false, t::SOMBRE);
        return;
    }
    let w = t::texte(draw, valeur, [zone[0] + 5.0, y], 8, false, t::TEXTE);
    if actif && (image / 30).is_multiple_of(2) {
        draw.fill([zone[0] + 6.0 + w, y, 1.0, 9.0], t::OR);
    }
}

fn etiquette(draw: &mut dyn mod_api::DrawContext, s: &str, [x, y]: [f32; 2]) {
    t::texte(draw, &s.to_uppercase(), [x, y], 6, true, t::OR);
}

fn bascule(
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    r: [f32; 4],
    s: &str,
    choisi: bool,
    souris: [f32; 2],
    action: Action,
) {
    if choisi {
        t::relief(draw, r, t::OR, t::OR_CLAIR, t::OR_FONCE);
    } else {
        t::cadre(
            draw,
            r,
            if dans(r, souris) { t::ACTIF } else { t::FOND },
            t::LIGNE,
        );
    }
    t::texte_centre(
        draw,
        s,
        r,
        7,
        choisi,
        if choisi { t::FOND } else { t::CLAIR },
    );
    zones.push((r, action));
}

fn etapes(draw: &mut dyn mod_api::DrawContext, centre: f32, y: f32, page: u8, modifier: bool) {
    let noms: &[&str] = if modifier {
        &["Apparence"]
    } else {
        &["Identité", "Apparence", "Entrée"]
    };
    let mut largeurs = Vec::new();
    for n in noms {
        largeurs.push(14.0 + 4.0 + t::largeur(&*draw, n, 8, false));
    }
    let total: f32 = largeurs.iter().sum::<f32>() + (noms.len().saturating_sub(1)) as f32 * 30.0;
    let mut x = centre - total / 2.0;
    for (i, n) in noms.iter().enumerate() {
        let etape = if modifier { 1 } else { i as u8 };
        let fait = etape < page;
        let actif = etape == page;
        let fond = if actif {
            t::OR
        } else if fait {
            t::VERT
        } else {
            t::RELIEF
        };
        t::relief(draw, [x, y, 14.0, 14.0], fond, 0x4DFFFFFF, 0x59000000);
        if fait {
            t::icone(draw, "coche", [x + 3.0, y + 3.0], 8.0, 255);
        } else {
            t::texte_centre(
                draw,
                &(i + 1).to_string(),
                [x, y + 3.0, 14.0, 7.0],
                7,
                true,
                t::FOND,
            );
        }
        let couleur = if actif {
            t::OR_CLAIR
        } else if fait {
            t::DOUX
        } else {
            t::SOMBRE
        };
        t::texte(draw, n, [x + 18.0, y + 4.0], 8, actif, couleur);
        x += largeurs[i];
        if i + 1 < noms.len() {
            draw.fill(
                [x + 3.0, y + 6.0, 24.0, 2.0],
                if fait { t::VERT } else { t::RELIEF },
            );
            x += 30.0;
        }
    }
}

pub fn dessiner(host: &dyn mod_api::ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let mut creation = CREATION.lock().unwrap();
    creation.image = creation.image.wrapping_add(1);
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    t::echelle(host, &*draw);
    let [largeur, hauteur] = draw.size();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], 0xC0060A0D);
    let haut = ((hauteur - 360.0) / 2.0).max(0.0);
    let centre = largeur / 2.0;
    let w = t::largeur(&*draw, "HYSTORIA", 18, true);
    t::texte_ombre(
        draw,
        "HYSTORIA",
        [centre - w / 2.0, haut + 12.0],
        18,
        true,
        t::OR,
    );
    etapes(draw, centre, haut + 36.0, creation.page, creation.modifier);
    let panneau = [(centre - 270.0).round(), haut + 72.0, 540.0, 256.0];
    t::panneau(draw, panneau);
    let pied = [panneau[0], haut + 334.0, panneau[2]];
    if creation.page == 0 {
        page_identite(&mut creation, draw, &mut zones, souris, panneau, pied);
    } else {
        page_apparence(&mut creation, draw, &mut zones, souris, panneau, pied);
    }
    creation.zones = zones;
}

fn apercu(
    creation: &mut Creation,
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    souris: [f32; 2],
    [x, y]: [f32; 2],
) {
    let peuple = peuple_de(creation);
    let e = [x, y, 160.0, 240.0];
    t::encart(draw, e);
    let boite = [x + 7.0, y + 7.0, 146.0, 192.0];
    draw.fill(boite, 0xFF161210);
    draw.fill([boite[0] + 16.0, boite[1] + 40.0, 114.0, 140.0], 0xFF1E1713);
    draw.fill([boite[0] + 34.0, boite[1] + 80.0, 78.0, 100.0], 0xFF2A2018);
    draw.fill([boite[0] + 4.0, boite[1] + 178.0, 138.0, 4.0], 0x99070504);
    let mut a = creation.allure.clone();
    if !creation.modifier {
        a.poitrine = creation.genre == "femme";
    }
    allure::montrer_apercu(Some((
        a,
        peuple.as_ref().map_or(1.0, |p| p.taille as f32),
        peuple.as_ref().map_or(1.0, |p| {
            if p.largeur > 0.0 {
                p.largeur as f32
            } else {
                1.0
            }
        }),
        peuple.as_ref().is_some_and(|p| p.oreilles),
        peuple
            .as_ref()
            .map(|p| p.visage.clone())
            .unwrap_or_default(),
    )));
    zones.push((boite, Action::Tourner));
    let vue = GuiEntityView::new(
        [
            boite[0] + 4.0,
            boite[1] + 4.0,
            boite[0] + boite[2] - 4.0,
            boite[1] + boite[3] - 6.0,
        ],
        (boite[3] - 16.0) / 2.9,
        0.0625,
        GuiEntityLook::Turned {
            yaw: creation.rotation,
            pitch: 0.0,
        },
    );
    let _ = draw.entity(&GuiEntity::kind(crate::habitants::TYPE_VIVANT), vue);
    for (dx, sens, signe) in [(4.0, -30.0, "<"), (126.0, 30.0, ">")] {
        let b = [boite[0] + dx, boite[1] + 88.0, 16.0, 16.0];
        t::bouton(draw, b, signe, t::Style::Brun, dans(b, souris));
        zones.push((b, Action::Pivoter(sens)));
    }
    let nom = format!("{} {}", creation.prenom.trim(), creation.nom.trim());
    let nom = if nom.trim().is_empty() {
        "Ton personnage".to_string()
    } else {
        nom
    };
    let nom = t::court(&*draw, &nom, 12, true, 146.0);
    t::texte_centre(draw, &nom, [x, y + 204.0, 160.0, 12.0], 12, true, t::TEXTE);
    let mut sous = Vec::new();
    if let Some(p) = &peuple {
        sous.push(p.nom.clone());
    }
    if !creation.genre.is_empty() {
        sous.push(if creation.genre == "femme" {
            "Femme".to_string()
        } else {
            "Homme".to_string()
        });
    }
    if !creation.origine.is_empty() {
        sous.push(creation.origine.clone());
    }
    let sous = t::court(&*draw, &sous.join(" · "), 7, false, 150.0);
    t::texte_centre(draw, &sous, [x, y + 222.0, 160.0, 7.0], 7, false, t::DOUX);
}

fn page_identite(
    creation: &mut Creation,
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    souris: [f32; 2],
    p: [f32; 4],
    [px, py, pl]: [f32; 3],
) {
    apercu(creation, draw, zones, souris, [p[0] + 8.0, p[1] + 8.0]);
    let image = creation.image;
    let x = p[0] + 176.0;
    let y = p[1] + 8.0;
    etiquette(draw, "Prénom", [x, y]);
    let zp = [x, y + 8.0, 130.0, 17.0];
    champ_texte(
        draw,
        zp,
        &creation.prenom,
        creation.focus == Some(Champ::Prenom),
        "Aldric",
        image,
    );
    zones.push((zp, Action::Focus(Champ::Prenom)));
    etiquette(draw, "Nom", [x + 136.0, y]);
    let zn = [x + 136.0, y + 8.0, 130.0, 17.0];
    champ_texte(
        draw,
        zn,
        &creation.nom,
        creation.focus == Some(Champ::Nom),
        "de Valcourt",
        image,
    );
    zones.push((zn, Action::Focus(Champ::Nom)));
    etiquette(draw, "Genre", [x + 272.0, y]);
    for (i, (valeur, libelle)) in [("homme", "Homme"), ("femme", "Femme")]
        .into_iter()
        .enumerate()
    {
        let r = [x + 272.0 + i as f32 * 42.0, y + 8.0, 41.0, 17.0];
        bascule(
            draw,
            zones,
            r,
            libelle,
            creation.genre == valeur,
            souris,
            Action::Genre(valeur),
        );
    }

    let yc = y + 34.0;
    t::titre(draw, "Peuple", [x, yc, 160.0]);
    let peuples = creation.donnees.peuples.clone();
    for (i, peuple) in peuples.iter().enumerate() {
        let r = [x, yc + 12.0 + i as f32 * 27.0, 160.0, 25.0];
        let choisi = creation.peuple == peuple.id;
        t::cadre(
            draw,
            r,
            if choisi {
                t::ACTIF
            } else if dans(r, souris) {
                0xFF1F1813
            } else {
                t::FOND
            },
            if choisi { t::OR } else { t::LIGNE },
        );
        if choisi {
            draw.fill([r[0], r[1], 2.0, r[3]], t::OR);
        }
        let peau = peuple
            .peaux
            .get(1)
            .or(peuple.peaux.first())
            .map_or(0xFFB89A7A, |c| allure::couleur(c) | 0xFF000000);
        t::cadre(draw, [r[0] + 5.0, r[1] + 5.0, 15.0, 15.0], peau, t::NOIR);
        draw.fill([r[0] + 6.0, r[1] + 6.0, 13.0, 4.0], 0xFF3A2618);
        t::texte(
            draw,
            &peuple.nom,
            [r[0] + 25.0, r[1] + 4.0],
            8,
            choisi,
            if choisi { t::OR_CLAIR } else { t::TEXTE },
        );
        let desc = t::court(&*draw, &peuple.description, 6, false, 130.0);
        t::texte(draw, &desc, [r[0] + 25.0, r[1] + 15.0], 6, false, t::PALE);
        zones.push((r, Action::Peuple(peuple.id.clone())));
    }

    let xo = x + 168.0;
    let lo = p[0] + p[2] - 8.0 - xo;
    t::titre(draw, "Origine", [xo, yc, lo]);
    let origines = creation.donnees.origines.clone();
    let lb = ((lo - 2.0) / 2.0).floor();
    for (i, origine) in origines.iter().enumerate() {
        let r = [
            xo + (i % 2) as f32 * (lb + 2.0),
            yc + 12.0 + (i / 2) as f32 * 18.0,
            lb,
            16.0,
        ];
        let texte = t::court(&*draw, origine, 6, false, lb - 6.0);
        let choisie = creation.origine == *origine;
        if choisie {
            t::relief(draw, r, t::OR, t::OR_CLAIR, t::OR_FONCE);
        } else {
            t::cadre(
                draw,
                r,
                if dans(r, souris) { t::ACTIF } else { t::FOND },
                t::LIGNE,
            );
        }
        t::texte_centre(
            draw,
            &texte,
            r,
            6,
            choisie,
            if choisie { t::FOND } else { t::CLAIR },
        );
        zones.push((r, Action::Origine(origine.clone())));
    }
    let yh = yc + 12.0 + origines.len().div_ceil(2) as f32 * 18.0 + 6.0;
    t::titre(draw, "Histoire", [xo, yh, lo]);
    let zh = [xo, yh + 12.0, lo, p[1] + p[3] - 22.0 - (yh + 12.0)];
    t::parchemin(draw, zh);
    let actif = creation.focus == Some(Champ::Histoire);
    if actif {
        draw.fill([zh[0], zh[1], zh[2], 1.0], t::OR);
    }
    if creation.histoire.is_empty() && !actif {
        for (i, l) in t::couper(
            &*draw,
            "Quelques lignes sur le passé de ton personnage (facultatif).",
            7,
            false,
            lo - 12.0,
        )
        .iter()
        .enumerate()
        {
            t::texte(
                draw,
                l,
                [zh[0] + 6.0, zh[1] + 6.0 + i as f32 * 9.5],
                7,
                false,
                0xFF8A6A48,
            );
        }
    } else {
        let lignes = t::couper(&*draw, &creation.histoire, 7, false, lo - 12.0);
        let places = ((zh[3] - 10.0) / 9.5).max(1.0) as usize;
        let debut = lignes.len().saturating_sub(places);
        let mut fin = [zh[0] + 6.0, zh[1] + 6.0];
        for (i, l) in lignes.iter().skip(debut).enumerate() {
            let yl = zh[1] + 6.0 + i as f32 * 9.5;
            let w = t::texte(draw, l, [zh[0] + 6.0, yl], 7, false, t::ENCRE_PARCHEMIN);
            fin = [zh[0] + 6.0 + w, yl];
        }
        if actif && (image / 30).is_multiple_of(2) {
            draw.fill([fin[0] + 1.0, fin[1], 4.0, 8.0], t::ENCRE_PARCHEMIN);
        }
    }
    zones.push((zh, Action::Focus(Champ::Histoire)));
    t::texte_droite(
        draw,
        &format!(
            "{} / {LIMITE_HISTOIRE} caractères",
            creation.histoire.chars().count()
        ),
        [zh[0] + zh[2], zh[1] + zh[3] + 4.0],
        6,
        false,
        t::SOMBRE,
    );

    let suivant = [px + pl - 80.0, py, 80.0, 16.0];
    t::bouton(
        draw,
        suivant,
        "Suivant >",
        t::Style::Or,
        dans(suivant, souris),
    );
    zones.push((suivant, Action::Page(1)));
    if creation.message.is_empty() {
        t::texte(
            draw,
            "Ton prénom et ton nom seront visibles par les autres joueurs.",
            [px, py + 5.0],
            6,
            false,
            t::PALE,
        );
    } else {
        let m = t::court(&*draw, &creation.message, 7, false, pl - 90.0);
        t::texte(draw, &m, [px, py + 4.0], 7, false, t::BRAISE);
    }
}

fn bloc(draw: &mut dyn mod_api::DrawContext, r: [f32; 4], titre: &str) {
    t::encart(draw, r);
    t::titre(draw, titre, [r[0] + 6.0, r[1] + 5.0, r[2] - 12.0]);
}

fn nuancier(
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [x, y, l]: [f32; 3],
    teinte: Teinte,
    couleurs: &[u32],
    actuelle: u32,
) -> f32 {
    let cote = 10.0;
    let par_rang = ((l + 1.0) / (cote + 2.0)).floor().max(1.0) as usize;
    for (i, couleur) in couleurs.iter().enumerate() {
        let r = [
            x + (i % par_rang) as f32 * (cote + 2.0),
            y + (i / par_rang) as f32 * (cote + 2.0),
            cote,
            cote,
        ];
        if *couleur == SANS {
            t::carre_couleur(draw, [r[0], r[1], cote], 0xFFE9DCC0, actuelle == SANS);
            draw.fill([r[0] + 2.0, r[1] + 4.0, cote - 4.0, 1.0], t::ROUGE_FONCE);
        } else {
            t::carre_couleur(
                draw,
                [r[0], r[1], cote],
                0xFF000000 | couleur,
                *couleur == actuelle,
            );
        }
        zones.push((r, Action::Teinte(teinte, *couleur)));
    }
    couleurs.len().div_ceil(par_rang).max(1) as f32 * (cote + 2.0)
}

fn puces(
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    souris: [f32; 2],
    [x, y, l]: [f32; 3],
    style: Style,
    liste: &[Choix],
    actuel: &str,
) -> f32 {
    let mut cx = x;
    let mut cy = y;
    for c in liste {
        let w = t::largeur(&*draw, &c.nom, 6, false) + 8.0;
        if cx + w > x + l && cx > x {
            cx = x;
            cy += 14.0;
        }
        let r = [cx, cy, w, 13.0];
        let choisi = c.id == actuel;
        if choisi {
            t::relief(draw, r, t::OR, t::OR_CLAIR, t::OR_FONCE);
        } else {
            t::cadre(
                draw,
                r,
                if dans(r, souris) { t::ACTIF } else { t::FOND },
                t::LIGNE,
            );
        }
        t::texte_centre(
            draw,
            &c.nom,
            r,
            6,
            choisi,
            if choisi { t::FOND } else { t::CLAIR },
        );
        zones.push((r, Action::Choisir(style, c.id.clone())));
        cx += w + 2.0;
    }
    cy + 14.0 - y
}

fn page_apparence(
    creation: &mut Creation,
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    souris: [f32; 2],
    p: [f32; 4],
    [px, py, pl]: [f32; 3],
) {
    let peuple = peuple_de(creation);
    let donnees = creation.donnees.clone();
    apercu(creation, draw, zones, souris, [p[0] + 8.0, p[1] + 8.0]);
    let a = creation.allure.clone();
    let x = p[0] + 176.0;
    let l = 174.0;
    let interieur = l - 12.0;
    let mut gy = p[1] + 8.0;
    let mut dy = p[1] + 8.0;

    let peaux = peuple
        .as_ref()
        .map(|p| palette(&p.peaux))
        .unwrap_or_default();
    let h = 18.0 + ((peaux.len().max(1) as f32 * 12.0) / interieur).ceil() * 12.0 + 4.0;
    bloc(draw, [x, gy, l, h], "Peau");
    nuancier(
        draw,
        zones,
        [x + 6.0, gy + 17.0, interieur],
        Teinte::Peau,
        &peaux,
        a.peau,
    );
    gy += h + 4.0;

    let yeux = palette(&donnees.couleurs_yeux);
    let h = 18.0 + ((yeux.len() as f32 * 12.0) / interieur).ceil() * 12.0 + 4.0;
    bloc(draw, [x + l + 8.0, dy, l, h], "Yeux");
    nuancier(
        draw,
        zones,
        [x + l + 14.0, dy + 17.0, interieur],
        Teinte::Yeux,
        &yeux,
        a.yeux,
    );
    dy += h + 4.0;

    let cheveux = palette(&donnees.couleurs_cheveux);
    let haut_puces = {
        let mut cx = 0.0;
        let mut rangs = 1.0;
        for c in &donnees.cheveux {
            let w = t::largeur(&*draw, &c.nom, 6, false) + 10.0;
            if cx + w > interieur && cx > 0.0 {
                cx = 0.0;
                rangs += 1.0;
            }
            cx += w;
        }
        rangs * 14.0
    };
    let haut_teintes = ((cheveux.len() as f32 * 12.0) / interieur).ceil() * 12.0;
    let h = 18.0 + haut_puces + 4.0 + haut_teintes + 4.0;
    bloc(draw, [x, gy, l, h], "Cheveux");
    let hp = puces(
        draw,
        zones,
        souris,
        [x + 6.0, gy + 17.0, interieur],
        Style::Cheveux,
        &donnees.cheveux,
        &a.cheveux,
    );
    nuancier(
        draw,
        zones,
        [x + 6.0, gy + 17.0 + hp + 3.0, interieur],
        Teinte::Cheveux,
        &cheveux,
        a.teinte_cheveux,
    );
    gy += h + 4.0;

    let mut pointes = vec![SANS];
    pointes.extend(cheveux.iter().copied());
    let h = 18.0 + ((pointes.len() as f32 * 12.0) / interieur).ceil() * 12.0 + 4.0;
    bloc(draw, [x + l + 8.0, dy, l, h], "Pointes · dégradé");
    nuancier(
        draw,
        zones,
        [x + l + 14.0, dy + 17.0, interieur],
        Teinte::Pointes,
        &pointes,
        a.pointes.unwrap_or(SANS),
    );
    dy += h + 4.0;

    let haut_barbes = {
        let mut cx = 0.0;
        let mut rangs = 1.0;
        for c in &donnees.barbes {
            let w = t::largeur(&*draw, &c.nom, 6, false) + 10.0;
            if cx + w > interieur && cx > 0.0 {
                cx = 0.0;
                rangs += 1.0;
            }
            cx += w;
        }
        rangs * 14.0
    };
    let h = 18.0 + haut_barbes + 3.0;
    bloc(draw, [x + l + 8.0, dy, l, h], "Pilosité");
    puces(
        draw,
        zones,
        souris,
        [x + l + 14.0, dy + 17.0, interieur],
        Style::Barbe,
        &donnees.barbes,
        &a.barbe,
    );
    dy += h + 4.0;

    let h = 36.0;
    bloc(draw, [x, gy, l, h], "Carrure");
    for (i, (fin, libelle)) in [(true, "Fine"), (false, "Large")].into_iter().enumerate() {
        let r = [
            x + 6.0 + i as f32 * (interieur / 2.0),
            gy + 17.0,
            interieur / 2.0,
            14.0,
        ];
        bascule(
            draw,
            zones,
            r,
            libelle,
            a.fin == fin,
            souris,
            Action::Carrure(fin),
        );
    }
    gy += h + 4.0;

    let y = gy.max(dy);
    let tenues = palette(&donnees.couleurs_tenue);
    let lt = l * 2.0 + 8.0;
    let h = (p[1] + p[3] - 8.0 - y).max(50.0);
    bloc(draw, [x, y, lt, h], "Tenue");
    let nom = donnees
        .tenues
        .iter()
        .find(|c| c.id == a.tenue)
        .map_or(a.tenue.clone(), |c| c.nom.clone());
    let moins = [x + 6.0, y + 16.0, 14.0, 13.0];
    let plus = [x + 120.0, y + 16.0, 14.0, 13.0];
    t::bouton(draw, moins, "<", t::Style::Brun, dans(moins, souris));
    t::bouton(draw, plus, ">", t::Style::Brun, dans(plus, souris));
    zones.push((moins, Action::Style(Style::Tenue, -1)));
    zones.push((plus, Action::Style(Style::Tenue, 1)));
    let nom = t::court(&*draw, &nom, 7, false, 96.0);
    t::texte_centre(
        draw,
        &nom,
        [x + 20.0, y + 19.0, 100.0, 7.0],
        7,
        false,
        t::TEXTE,
    );
    t::texte(draw, "Haut", [x + 6.0, y + 34.0], 6, false, t::DOUX);
    nuancier(
        draw,
        zones,
        [x + 30.0, y + 32.0, lt / 2.0 - 34.0],
        Teinte::Tenue,
        &tenues,
        a.teinte_tenue,
    );
    t::texte(
        draw,
        "Bas",
        [x + lt / 2.0 + 4.0, y + 34.0],
        6,
        false,
        t::DOUX,
    );
    nuancier(
        draw,
        zones,
        [x + lt / 2.0 + 24.0, y + 32.0, lt / 2.0 - 30.0],
        Teinte::Bas,
        &tenues,
        a.teinte_bas,
    );

    let texte = if creation.modifier {
        "Valider"
    } else {
        "Entrer dans le royaume"
    };
    let wb = if creation.modifier { 80.0 } else { 120.0 };
    let valider = [px + pl - wb, py, wb, 16.0];
    t::bouton(draw, valider, texte, t::Style::Or, dans(valider, souris));
    zones.push((valider, Action::Valider));
    let mut debut = px;
    if !creation.modifier {
        let retour = [px, py, 80.0, 16.0];
        t::bouton(
            draw,
            retour,
            "< Retour",
            t::Style::Brun,
            dans(retour, souris),
        );
        zones.push((retour, Action::Page(0)));
        debut += 88.0;
    }
    let place = valider[0] - debut - 8.0;
    if creation.message.is_empty() {
        if !creation.modifier {
            let n = t::court(
                &*draw,
                "Tu pourras changer de tenue en jeu, pas de peuple.",
                6,
                false,
                place,
            );
            t::texte_droite(draw, &n, [valider[0] - 8.0, py + 5.0], 6, false, t::PALE);
        }
    } else {
        let m = t::court(&*draw, &creation.message, 7, false, place);
        t::texte_droite(draw, &m, [valider[0] - 8.0, py + 4.0], 7, false, t::BRAISE);
    }
}

pub fn glisser(event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> Flow {
    let mut creation = CREATION.lock().unwrap();
    if creation.saisie {
        creation.rotation = (creation.rotation - event.delta[0] * 2.0).rem_euclid(360.0);
    }
    Flow::Cancel
}

pub fn relacher() -> Flow {
    CREATION.lock().unwrap().saisie = false;
    Flow::Cancel
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let mut creation = CREATION.lock().unwrap();
    let souris = event.screen.mouse;
    let action = creation
        .zones
        .iter()
        .rev()
        .find(|(zone, _)| dans(*zone, souris))
        .map_or(Action::Rien, |(_, action)| action.clone());
    match action {
        Action::Tourner => creation.saisie = true,
        Action::Focus(champ) => creation.focus = Some(champ),
        Action::Genre(genre) => {
            creation.genre = genre.to_string();
            creation.allure.fin = genre == "femme";
        }
        Action::Peuple(peuple) => {
            creation.peuple = peuple;
            ajuster(&mut creation);
        }
        Action::Origine(origine) => creation.origine = origine,
        Action::Page(0) => {
            creation.page = 0;
            creation.message.clear();
        }
        Action::Page(_) => {
            let manque = creation.prenom.trim().is_empty()
                || creation.nom.trim().is_empty()
                || creation.genre.is_empty()
                || creation.peuple.is_empty()
                || creation.origine.is_empty();
            if manque {
                creation.message =
                    "Remplis le prénom, le nom, le genre, le peuple et l'origine.".to_string();
            } else {
                creation.message.clear();
                creation.focus = None;
                ajuster(&mut creation);
                creation.page = 1;
            }
        }
        Action::Carrure(fin) => creation.allure.fin = fin,
        Action::Pivoter(sens) => creation.rotation = (creation.rotation + sens).rem_euclid(360.0),
        Action::Choisir(style, id) => match style {
            Style::Cheveux => creation.allure.cheveux = id,
            Style::Barbe => creation.allure.barbe = id,
            Style::Tenue => creation.allure.tenue = id,
        },
        Action::Teinte(teinte, couleur) => match teinte {
            Teinte::Peau => creation.allure.peau = couleur,
            Teinte::Yeux => creation.allure.yeux = couleur,
            Teinte::Cheveux => creation.allure.teinte_cheveux = couleur,
            Teinte::Pointes => creation.allure.pointes = (couleur != SANS).then_some(couleur),
            Teinte::Tenue => creation.allure.teinte_tenue = couleur,
            Teinte::Bas => creation.allure.teinte_bas = couleur,
        },
        Action::Style(style, sens) => {
            let donnees = creation.donnees.clone();
            let (liste, valeur) = match style {
                Style::Cheveux => (&donnees.cheveux, &mut creation.allure.cheveux),
                Style::Barbe => (&donnees.barbes, &mut creation.allure.barbe),
                Style::Tenue => (&donnees.tenues, &mut creation.allure.tenue),
            };
            if !liste.is_empty() {
                let rang = liste.iter().position(|c| c.id == *valeur).unwrap_or(0) as i32;
                let suivant = (rang + sens).rem_euclid(liste.len() as i32) as usize;
                *valeur = liste[suivant].id.clone();
            }
        }
        Action::Valider => {
            creation.message = "Vérification…".to_string();
            creation.envoi = Some(FicheVersServeur {
                prenom: creation.prenom.clone(),
                nom: creation.nom.clone(),
                genre: creation.genre.clone(),
                peuple: creation.peuple.clone(),
                origine: creation.origine.clone(),
                histoire: creation.histoire.clone(),
                allure: serde_json::to_string(&creation.allure).unwrap_or_default(),
            });
        }
        Action::Rien => creation.focus = None,
    }
    Flow::Cancel
}

fn texte_actif(creation: &mut Creation) -> Option<(&mut String, usize)> {
    if creation.page != 0 {
        return None;
    }
    match creation.focus? {
        Champ::Prenom => Some((&mut creation.prenom, 20)),
        Champ::Nom => Some((&mut creation.nom, 20)),
        Champ::Histoire => Some((&mut creation.histoire, LIMITE_HISTOIRE)),
    }
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let mut creation = CREATION.lock().unwrap();
    match event.key {
        "key.keyboard.escape" if creation.modifier => {
            A_FERMER.store(true, Ordering::Relaxed);
        }
        "key.keyboard.backspace" => {
            if let Some((texte, _)) = texte_actif(&mut creation) {
                texte.pop();
            }
        }
        "key.keyboard.tab" if creation.page == 0 => {
            creation.focus = match creation.focus {
                Some(Champ::Prenom) => Some(Champ::Nom),
                Some(Champ::Nom) => Some(Champ::Histoire),
                _ => Some(Champ::Prenom),
            };
        }
        _ => {}
    }
    Flow::Cancel
}

pub fn caractere(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    let mut creation = CREATION.lock().unwrap();
    if event.c.is_control() {
        return Flow::Cancel;
    }
    if let Some((texte, limite)) = texte_actif(&mut creation)
        && texte.chars().count() < limite
    {
        texte.push(event.c);
    }
    Flow::Cancel
}
