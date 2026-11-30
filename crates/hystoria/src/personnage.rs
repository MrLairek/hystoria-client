use crate::stockage::{ConfigPath, Fichiers};
use crate::allure::{self, Allure, Vu};
use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE, SELECTION, SURVOL, VOILE};
use crate::{couper, dans, logique};
use mod_api::{
    Flow, GuiEntity, GuiEntityLook, GuiEntityView, IPayloadContext, PlayerRef, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost, Text, ToClient,
    ToServer,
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
    let liste: Vec<Vu> = valeur.liste.iter().filter_map(|texte| serde_json::from_str(texte).ok()).collect();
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
    peuples.iter().find(|p| p.id == creation.peuple).or(peuples.first()).cloned()
}

fn ajuster(creation: &mut Creation) {
    let donnees = creation.donnees.clone();
    let peaux = peuple_de(creation).map(|p| palette(&p.peaux)).unwrap_or_default();
    let a = &mut creation.allure;
    let garder = |valeur: &mut u32, liste: &[u32]| {
        if !liste.is_empty() && !liste.contains(valeur) {
            *valeur = liste[0];
        }
    };
    garder(&mut a.peau, &peaux);
    garder(&mut a.yeux, &palette(&donnees.couleurs_yeux));
    garder(&mut a.teinte_cheveux, &palette(&donnees.couleurs_cheveux));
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

pub fn recevoir_ouverture(valeur: OuvrirCreation, _: &mut dyn IPayloadContext) -> Result<(), String> {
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

fn champ_texte(draw: &mut dyn mod_api::DrawContext, zone: [f32; 4], valeur: &str, actif: bool, exemple: &str, image: u64) {
    charte::encart(draw, zone);
    if actif {
        charte::contour_or(draw, zone);
    }
    let y = zone[1] + ((zone[3] - 8.0) / 2.0).round();
    if valeur.is_empty() && !actif {
        draw.text(exemple, [zone[0] + 5.0, y], ENCRE_PALE, false);
    } else {
        let curseur = if actif && (image / 30) % 2 == 0 { "_" } else { "" };
        draw.text(&format!("{valeur}{curseur}"), [zone[0] + 5.0, y], ENCRE, false);
    }
}

fn pastille(draw: &mut dyn mod_api::DrawContext, zone: [f32; 4], couleur: u32, choisie: bool, survol: bool) {
    draw.fill(zone, BORD);
    draw.fill([zone[0] + 1.0, zone[1] + 1.0, zone[2] - 2.0, zone[3] - 2.0], 0xFF000000 | couleur);
    if choisie {
        charte::contour_or(draw, [zone[0] - 2.0, zone[1] - 2.0, zone[2] + 4.0, zone[3] + 4.0]);
    } else if survol {
        charte::contour_or(draw, [zone[0] - 1.0, zone[1] - 1.0, zone[2] + 2.0, zone[3] + 2.0]);
    }
}

pub fn dessiner(event: &mut ScreenRenderPostEvent<'_>) {
    let mut creation = CREATION.lock().unwrap();
    creation.image = creation.image.wrapping_add(1);
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let [largeur, hauteur] = draw.size();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], VOILE);
    let l = (largeur - 16.0).min(440.0).round();
    let h = (hauteur - 16.0).min(310.0).round();
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round();
    charte::feuille(draw, [x0, y0, l, h]);
    let titre = match (creation.modifier, creation.page) {
        (true, _) => "Apparence de ton personnage".to_string(),
        (false, 0) => "Création de ton personnage · 1/2".to_string(),
        _ => "Apparence de ton personnage · 2/2".to_string(),
    };
    let w = draw.text_width(&titre);
    draw.text(&titre, [x0 + (l - w) / 2.0, y0 + 9.0], ENCRE, false);
    draw.fill([x0 + 8.0, y0 + 22.0, l - 16.0, 1.0], BORD);
    if creation.page == 0 {
        page_identite(&mut creation, draw, &mut zones, souris, [x0, y0, l, h]);
    } else {
        page_apparence(&mut creation, draw, &mut zones, souris, [x0, y0, l, h]);
    }
    creation.zones = zones;
}

fn page_identite(
    creation: &mut Creation,
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    souris: [f32; 2],
    [x0, y0, l, h]: [f32; 4],
) {
    let image = creation.image;
    let gauche = x0 + 12.0;
    let etiquette = 52.0;
    let large = l - 24.0;
    let mut y = y0 + 30.0;

    draw.text("Prénom", [gauche, y + 5.0], ENCRE_DOUCE, false);
    let moitie = ((large - etiquette * 2.0 - 8.0) / 2.0).round();
    let zone_prenom = [gauche + etiquette, y, moitie, 16.0];
    champ_texte(draw, zone_prenom, &creation.prenom, creation.focus == Some(Champ::Prenom), "Aldric", image);
    zones.push((zone_prenom, Action::Focus(Champ::Prenom)));
    let x_nom = gauche + etiquette + moitie + 8.0;
    draw.text("Nom", [x_nom, y + 5.0], ENCRE_DOUCE, false);
    let zone_nom = [x_nom + etiquette - 20.0, y, moitie + 20.0, 16.0];
    champ_texte(draw, zone_nom, &creation.nom, creation.focus == Some(Champ::Nom), "de Valcourt", image);
    zones.push((zone_nom, Action::Focus(Champ::Nom)));
    y += 24.0;

    draw.text("Genre", [gauche, y + 5.0], ENCRE_DOUCE, false);
    let mut x = gauche + etiquette;
    for (valeur, libelle) in [("homme", "Homme"), ("femme", "Femme")] {
        let zone = [x, y, 60.0, 16.0];
        charte::bouton(draw, zone, libelle, creation.genre == valeur, dans(zone, souris));
        zones.push((zone, Action::Genre(valeur)));
        x += 64.0;
    }
    y += 24.0;

    draw.text("Peuple", [gauche, y + 5.0], ENCRE_DOUCE, false);
    let peuples = creation.donnees.peuples.clone();
    let nombre = peuples.len().max(1) as f32;
    let largeur_peuple = ((large - etiquette - 4.0 * (nombre - 1.0)) / nombre).floor();
    let mut x = gauche + etiquette;
    for peuple in &peuples {
        let zone = [x, y, largeur_peuple, 16.0];
        charte::bouton(draw, zone, &peuple.nom, creation.peuple == peuple.id, dans(zone, souris));
        zones.push((zone, Action::Peuple(peuple.id.clone())));
        x += largeur_peuple + 4.0;
    }
    y += 19.0;
    if let Some(peuple) = peuples.iter().find(|p| p.id == creation.peuple) {
        draw.text(&peuple.description, [gauche + etiquette, y + 1.0], ENCRE_DOUCE, false);
    }
    y += 16.0;

    draw.text("Origine", [gauche, y + 5.0], ENCRE_DOUCE, false);
    let origines = creation.donnees.origines.clone();
    let colonnes = 3usize;
    let largeur_origine = ((large - etiquette - 8.0) / colonnes as f32).floor();
    for (rang, origine) in origines.iter().enumerate() {
        let zone = [
            gauche + etiquette + (rang % colonnes) as f32 * (largeur_origine + 4.0),
            y + (rang / colonnes) as f32 * 20.0,
            largeur_origine,
            16.0,
        ];
        let choisie = creation.origine == *origine;
        if choisie {
            draw.fill(zone, SELECTION);
            draw.fill([zone[0], zone[1], 2.0, zone[3]], ROUGE);
        } else if dans(zone, souris) {
            draw.fill(zone, SURVOL);
        }
        let texte = couper(&*draw, origine, zone[2] - 8.0).into_iter().next().unwrap_or_default();
        draw.text(&texte, [zone[0] + 6.0, zone[1] + 4.0], if choisie { ENCRE } else { ENCRE_DOUCE }, false);
        zones.push((zone, Action::Origine(origine.clone())));
    }
    y += origines.len().div_ceil(colonnes) as f32 * 20.0 + 6.0;

    draw.text("Histoire", [gauche, y + 4.0], ENCRE_DOUCE, false);
    let compte = format!("{}/{LIMITE_HISTOIRE}", creation.histoire.chars().count());
    let wc = draw.text_width(&compte);
    draw.text(&compte, [gauche + large - wc, y + 4.0], ENCRE_PALE, false);
    y += 14.0;
    let bas = y0 + h - 30.0;
    let zone_histoire = [gauche, y, large, (bas - y - 4.0).max(30.0)];
    charte::encart(draw, zone_histoire);
    let actif = creation.focus == Some(Champ::Histoire);
    if actif {
        charte::contour_or(draw, zone_histoire);
    }
    if creation.histoire.is_empty() && !actif {
        draw.text("Quelques lignes sur le passé de ton personnage (facultatif).", [gauche + 6.0, y + 6.0], ENCRE_PALE, false);
    } else {
        let curseur = if actif && (image / 30) % 2 == 0 { "_" } else { "" };
        let texte = format!("{}{curseur}", creation.histoire);
        let lignes = couper(&*draw, &texte, large - 12.0);
        let places = ((zone_histoire[3] - 8.0) / 10.0).max(1.0) as usize;
        for (rang, ligne) in lignes.iter().skip(lignes.len().saturating_sub(places)).enumerate() {
            draw.text(ligne, [gauche + 6.0, y + 5.0 + rang as f32 * 10.0], ENCRE, false);
        }
    }
    zones.push((zone_histoire, Action::Focus(Champ::Histoire)));

    let bouton = [x0 + l - 112.0, y0 + h - 24.0, 100.0, 18.0];
    charte::bouton_rouge(draw, bouton, "Suivant", dans(bouton, souris));
    zones.push((bouton, Action::Page(1)));
    message(creation, draw, [gauche, y0 + h - 19.0], bouton[0] - gauche - 8.0);
}

fn message(creation: &Creation, draw: &mut dyn mod_api::DrawContext, position: [f32; 2], place: f32) {
    if !creation.message.is_empty() {
        let texte = couper(&*draw, &creation.message, place).into_iter().next().unwrap_or_default();
        draw.text(&texte, position, ROUGE, false);
    }
}

fn page_apparence(
    creation: &mut Creation,
    draw: &mut dyn mod_api::DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    souris: [f32; 2],
    [x0, y0, l, h]: [f32; 4],
) {
    let peuple = peuple_de(creation);
    let donnees = creation.donnees.clone();
    if !creation.modifier {
        creation.allure.poitrine = creation.genre == "femme";
    }
    let cadre = [x0 + 12.0, y0 + 30.0, 140.0, h - 64.0];
    charte::encart(draw, cadre);
    allure::montrer_apercu(Some((
        creation.allure.clone(),
        peuple.as_ref().map_or(1.0, |p| p.taille as f32),
        peuple.as_ref().map_or(1.0, |p| if p.largeur > 0.0 { p.largeur as f32 } else { 1.0 }),
        peuple.as_ref().is_some_and(|p| p.oreilles),
        peuple.as_ref().map(|p| p.visage.clone()).unwrap_or_default(),
    )));
    zones.push((cadre, Action::Tourner));
    let angle = creation.rotation;
    let vue = GuiEntityView::new(
        [cadre[0] + 4.0, cadre[1] + 4.0, cadre[0] + cadre[2] - 4.0, cadre[1] + cadre[3] - 4.0],
        (cadre[3] - 12.0) / 2.9,
        0.0625,
        GuiEntityLook::Turned { yaw: angle, pitch: 0.0 },
    );
    let _ = draw.entity(&GuiEntity::kind(crate::habitants::TYPE_VIVANT), vue);

    let gauche = cadre[0] + cadre[2] + 12.0;
    let etiquette = 72.0;
    let x = gauche + etiquette;
    let mut y = y0 + 30.0;
    let pas_ligne = 22.0;
    let place = x0 + l - 12.0 - x;
    let a = creation.allure.clone();

    draw.text("Carrure", [gauche, y + 5.0], ENCRE_DOUCE, false);
    for (rang, (fin, libelle)) in [(false, "Large"), (true, "Fine")].into_iter().enumerate() {
        let zone = [x + rang as f32 * 64.0, y, 60.0, 16.0];
        charte::bouton(draw, zone, libelle, a.fin == fin, dans(zone, souris));
        zones.push((zone, Action::Carrure(fin)));
    }
    y += pas_ligne;

    let mut nuancier = |draw: &mut dyn mod_api::DrawContext, y: f32, libelle: &str, teinte: Teinte, couleurs: Vec<u32>, actuelle: u32| {
        draw.text(libelle, [gauche, y + 5.0], ENCRE_DOUCE, false);
        let ecart = (place / couleurs.len().max(1) as f32).min(18.0).floor();
        let cote = (ecart - 4.0).min(14.0);
        for (rang, couleur) in couleurs.into_iter().enumerate() {
            let zone = [x + rang as f32 * ecart, y + 1.0, cote, cote];
            pastille(draw, zone, couleur, couleur == actuelle, dans(zone, souris));
            zones.push((zone, Action::Teinte(teinte, couleur)));
        }
    };
    nuancier(draw, y, "Peau", Teinte::Peau, peuple.as_ref().map(|p| palette(&p.peaux)).unwrap_or_default(), a.peau);
    y += pas_ligne;
    nuancier(draw, y, "Yeux", Teinte::Yeux, palette(&donnees.couleurs_yeux), a.yeux);
    y += pas_ligne;
    nuancier(draw, y, "Pilosité", Teinte::Cheveux, palette(&donnees.couleurs_cheveux), a.teinte_cheveux);
    y += pas_ligne;
    nuancier(draw, y, "Haut", Teinte::Tenue, palette(&donnees.couleurs_tenue), a.teinte_tenue);
    y += pas_ligne;
    nuancier(draw, y, "Bas", Teinte::Bas, palette(&donnees.couleurs_tenue), a.teinte_bas);
    y += pas_ligne + 4.0;

    for (libelle, style, liste, actuel) in [
        ("Cheveux", Style::Cheveux, &donnees.cheveux, &a.cheveux),
        ("Barbe", Style::Barbe, &donnees.barbes, &a.barbe),
        ("Tenue", Style::Tenue, &donnees.tenues, &a.tenue),
    ] {
        draw.text(libelle, [gauche, y + 5.0], ENCRE_DOUCE, false);
        let moins = [x, y, 16.0, 16.0];
        let plus = [x + 116.0, y, 16.0, 16.0];
        charte::bouton(draw, moins, "<", false, dans(moins, souris));
        charte::bouton(draw, plus, ">", false, dans(plus, souris));
        zones.push((moins, Action::Style(style, -1)));
        zones.push((plus, Action::Style(style, 1)));
        let nom = liste.iter().find(|c| c.id == *actuel).map_or(actuel.as_str(), |c| c.nom.as_str());
        let w = draw.text_width(nom);
        draw.text(nom, [x + 66.0 - w / 2.0, y + 4.0], ENCRE, false);
        y += pas_ligne;
    }

    let bas = y0 + h - 24.0;
    let mut debut_message = x0 + 12.0;
    if !creation.modifier {
        let retour = [x0 + 12.0, bas, 60.0, 18.0];
        charte::bouton(draw, retour, "Retour", false, dans(retour, souris));
        zones.push((retour, Action::Page(0)));
        debut_message = retour[0] + retour[2] + 8.0;
    }
    let texte = if creation.modifier { "Valider" } else { "Entrer dans le royaume" };
    let largeur_bouton = if creation.modifier { 80.0 } else { 138.0 };
    let bouton = [x0 + l - largeur_bouton - 12.0, bas, largeur_bouton, 18.0];
    charte::bouton_rouge(draw, bouton, texte, dans(bouton, souris));
    zones.push((bouton, Action::Valider));
    message(creation, draw, [debut_message, bas + 5.0], bouton[0] - debut_message - 8.0);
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
                creation.message = "Remplis le prénom, le nom, le genre, le peuple et l'origine.".to_string();
            } else {
                creation.message.clear();
                creation.focus = None;
                ajuster(&mut creation);
                creation.page = 1;
            }
        }
        Action::Carrure(fin) => creation.allure.fin = fin,
        Action::Teinte(teinte, couleur) => match teinte {
            Teinte::Peau => creation.allure.peau = couleur,
            Teinte::Yeux => creation.allure.yeux = couleur,
            Teinte::Cheveux => creation.allure.teinte_cheveux = couleur,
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
