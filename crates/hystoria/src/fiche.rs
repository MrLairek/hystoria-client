use crate::allure::{self, Allure};
use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE, SELECTION, SURVOL, VOILE};
use crate::{blason, clans, couper, dans, logique, metiers, personnage, royaumes};
use mod_api::{
    ClientHost, DrawContext, Flow, Identifier, GuiEntity, GuiEntityLook, GuiEntityView, IPayloadContext, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseDraggedPreEvent,
    ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, ServerHost, Text, ToClient, ToServer,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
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
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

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
    Onglet(u8),
    Tourner,
    Personne(String),
    Focus(Champ),
    Clan(String, String),
    Royaume(String, String),
    VueRoyaume(bool),
    Page(isize),
    Gestion,
    Blason,
    Calque(usize),
    AjouterCalque,
    Deplacer(usize, isize),
    RetirerCalque(usize),
    Motif(String),
    Teinte(u8),
    Enregistrer,
    AnnulerBlason,
    Fermer,
    Rien,
}

#[derive(Default)]
struct Fiche {
    ouvert: bool,
    recu: bool,
    donnees: Donnees,
    onglet: u8,
    selection: String,
    recherche: String,
    note: String,
    note_de: String,
    focus: Option<Champ>,
    defilement: usize,
    defilement_histoire: usize,
    zones: Vec<([f32; 4], Action)>,
    liste: [f32; 4],
    histoire: [f32; 4],
    image: u64,
    rotation: f32,
    saisie: bool,
    envois: Vec<DemandeFiche>,
    debut: Option<Instant>,
    nom_clan: String,
    motif: String,
    page: usize,
    vue_royaume: bool,
    gestion: bool,
    confirmation: Option<(String, String)>,
    edition: Option<Vec<(String, u8)>>,
    calque: usize,
    devise: String,
}

static FICHE: LazyLock<Mutex<Fiche>> = LazyLock::new(|| Mutex::new(Fiche::default()));

pub fn ouvert() -> bool {
    FICHE.lock().unwrap().ouvert
}

pub fn marquer(ouvert: bool) {
    let mut fiche = FICHE.lock().unwrap();
    if fiche.ouvert && !ouvert {
        sauver_note(&mut fiche);
        allure::montrer_apercu(None);
    }
    if fiche.ouvert && !ouvert {
        crate::journal::marquer(false);
    }
    if ouvert && !fiche.ouvert {
        if fiche.onglet == 2 {
            crate::journal::marquer(true);
            crate::journal::demander();
        }
        fiche.saisie = false;
        fiche.focus = None;
        fiche.debut = Some(Instant::now());
        fiche.envois.push(DemandeFiche { cle: String::new(), note: String::new() });
    }
    fiche.ouvert = ouvert;
}

pub fn envois() -> Vec<DemandeFiche> {
    std::mem::take(&mut FICHE.lock().unwrap().envois)
}

pub fn touche_monde(host: &dyn ClientHost, key: &str) {
    let onglet = match key {
        "key.keyboard.k" => 0,
        "key.keyboard.j" => 2,
        _ => return,
    };
    if host.mod_screen().is_some() {
        return;
    }
    if host.observed_screen_id().is_none_or(|ecran| ecran.id == "playing") {
        let mut fiche = FICHE.lock().unwrap();
        if !fiche.ouvert {
            fiche.onglet = onglet;
        }
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
}

fn changer_onglet(fiche: &mut Fiche, onglet: u8) {
    fiche.edition = None;
    if fiche.focus == Some(Champ::Note) {
        sauver_note(fiche);
    }
    fiche.onglet = onglet;
    fiche.focus = None;
    fiche.saisie = false;
    crate::journal::marquer(onglet == 2);
    if onglet == 2 {
        crate::journal::demander();
    }
}

pub fn recevoir_contenu(valeur: ContenuFiche, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut fiche = FICHE.lock().unwrap();
    fiche.donnees = serde_json::from_str(&crate::recoller(&valeur.contenu)).unwrap_or_default();
    fiche.recu = true;
    if !fiche.donnees.gens.iter().any(|g| g.cle == fiche.selection) {
        let premiere = fiche.donnees.gens.first().map(|g| g.cle.clone()).unwrap_or_default();
        choisir(&mut fiche, premiere);
    } else if fiche.focus != Some(Champ::Note) {
        let cle = fiche.selection.clone();
        choisir(&mut fiche, cle);
    }
    Ok(())
}

fn choisir(fiche: &mut Fiche, cle: String) {
    sauver_note(fiche);
    fiche.note = fiche.donnees.gens.iter().find(|g| g.cle == cle).map(|g| g.note.clone()).unwrap_or_default();
    fiche.note_de = cle.clone();
    fiche.selection = cle;
}

fn sauver_note(fiche: &mut Fiche) {
    if fiche.note_de.is_empty() {
        return;
    }
    let avant = fiche.donnees.gens.iter().find(|g| g.cle == fiche.note_de).map(|g| g.note.clone());
    if avant.as_deref().is_some_and(|n| n != fiche.note.trim()) {
        let cle = fiche.note_de.clone();
        let note = fiche.note.trim().to_string();
        if let Some(personne) = fiche.donnees.gens.iter_mut().find(|g| g.cle == cle) {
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

fn ecrire(draw: &mut dyn DrawContext, texte: &str, at: [f32; 2], couleur: u32, k: f32) {
    charte::ecrire(draw, texte, at, couleur, k);
}

fn raccourcir(draw: &dyn DrawContext, texte: &str, largeur: f32) -> String {
    if draw.text_width(texte) <= largeur {
        return texte.to_string();
    }
    let mut court = texte.to_string();
    while !court.is_empty() && draw.text_width(&format!("{court}…")) > largeur {
        court.pop();
    }
    format!("{court}…")
}

fn tete(draw: &mut dyn DrawContext, couches: &[(String, u32)], [x, y]: [f32; 2], taille: i32) {
    draw.fill([x - 1.0, y - 1.0, taille as f32 + 2.0, taille as f32 + 2.0], ENCRE);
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

fn section(draw: &mut dyn DrawContext, titre: &str, [x, y, l]: [f32; 3]) {
    draw.text(titre, [x, y], ROUGE, false);
    let w = draw.text_width(titre);
    draw.fill([x + w + 6.0, y + 4.0, l - w - 6.0, 1.0], BORD);
}

fn ligne(draw: &mut dyn DrawContext, libelle: &str, valeur: &str, [x, y, l]: [f32; 3]) {
    draw.text(libelle, [x, y], ENCRE_PALE, false);
    let valeur = raccourcir(&*draw, valeur, l - draw.text_width(libelle) - 10.0);
    let w = draw.text_width(&valeur);
    draw.text(&valeur, [x + l - w, y], ENCRE, false);
    let mut px = x;
    while px < x + l {
        draw.fill([px, y + 10.0, 1.0, 1.0], 0xFFCDBB92);
        px += 3.0;
    }
}

fn champ(draw: &mut dyn DrawContext, zone: [f32; 4], valeur: &str, actif: bool, exemple: &str, image: u64) {
    charte::encart(draw, zone);
    if actif {
        charte::contour_or(draw, zone);
    }
    let y = zone[1] + ((zone[3] - 8.0) / 2.0).round();
    if valeur.is_empty() && !actif {
        draw.text(exemple, [zone[0] + 5.0, y], ENCRE_PALE, false);
    } else {
        let curseur = if actif && (image / 30) % 2 == 0 { "_" } else { "" };
        let complet = format!("{valeur}{curseur}");
        let texte = if actif {
            let mut t = complet;
            while !t.is_empty() && draw.text_width(&t) > zone[2] - 10.0 {
                t.remove(0);
            }
            t
        } else {
            raccourcir(&*draw, &complet, zone[2] - 10.0)
        };
        draw.text(&texte, [zone[0] + 5.0, y], ENCRE, false);
    }
}

pub fn dessiner(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let mut fiche = FICHE.lock().unwrap();
    fiche.image = fiche.image.wrapping_add(1);
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let [largeur, hauteur] = draw.size();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], VOILE);
    let l = (largeur - 16.0).min(470.0).round();
    let h = (hauteur - 36.0).min(290.0).round();
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0 + 6.0).round();

    let onglets: [(&str, Option<Action>); 6] = [
        ("Personnage", Some(Action::Onglet(0))),
        ("Connaissances", Some(Action::Onglet(1))),
        ("Quêtes", Some(Action::Onglet(2))),
        ("Parure", None),
        ("Métier", Some(Action::Onglet(3))),
        (if fiche.donnees.clan.is_some() { "Clan" } else { "Royaume" }, Some(Action::Onglet(4))),
    ];
    let mut xo = x0 + 8.0;
    for (rang, (nom, action)) in onglets.iter().enumerate() {
        let actif = matches!(action, Some(Action::Onglet(o)) if *o == fiche.onglet);
        let verrou = action.is_none();
        let largeur_texte = draw.text_width(nom) + if verrou { 12.0 } else { 0.0 };
        let zone = [xo, y0 - if actif { 15.0 } else { 13.0 }, largeur_texte + 14.0, if actif { 18.0 } else { 14.0 }];
        let survol = !verrou && dans(zone, souris);
        charte::neuf(draw, if actif { "bouton_actif" } else if survol { "bouton_survol" } else { "bouton" }, zone, [24, 16], 2);
        let mut xt = zone[0] + 7.0;
        if verrou {
            charte::image(draw, "cadenas", [xt - 1.0, zone[1] + 3.0], 9, 16);
            xt += 11.0;
        }
        let couleur = if actif { ENCRE } else if verrou { ENCRE_PALE } else { ENCRE_DOUCE };
        draw.text(nom, [xt, zone[1] + 4.0], couleur, false);
        if let Some(action) = action {
            zones.push((zone, action.clone()));
        }
        xo += zone[2] + 3.0;
        let _ = rang;
    }

    charte::feuille(draw, [x0, y0, l, h]);
    let fermer = [x0 + l - 21.0, y0 + 5.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    zones.push((fermer, Action::Fermer));

    if !fiche.recu {
        draw.text("Ouverture de la fiche…", [x0 + 14.0, y0 + 14.0], ENCRE_PALE, false);
    } else if fiche.donnees.prenom.is_empty() {
        draw.text("Tu n'as pas encore de personnage.", [x0 + 14.0, y0 + 14.0], ENCRE_PALE, false);
    } else if fiche.onglet == 0 {
        page_personnage(&mut fiche, draw, &mut zones, souris, [x0, y0, l, h]);
    } else if fiche.onglet == 1 {
        page_gens(&mut fiche, draw, &mut zones, souris, [x0, y0, l, h]);
    } else if fiche.onglet == 3 {
        let d = fiche.donnees.clone();
        match &d.metier {
            Some(info) => page_metier(host, draw, info, [x0, y0, l, h]),
            None => page_sans_metier(host, draw, &d.metiers, [x0, y0, l, h]),
        }
    } else if fiche.onglet == 4 {
        let d = fiche.donnees.clone();
        match (&d.royaume, &d.clan) {
            (Some(info), Some(_)) if fiche.vue_royaume => page_royaume(&mut fiche, draw, &mut zones, souris, info, &d.rangs, [x0, y0, l, h]),
            (_, Some(clan)) => page_clan(&mut fiche, draw, &mut zones, souris, clan, [x0, y0, l, h]),
            (Some(info), None) => page_royaume(&mut fiche, draw, &mut zones, souris, info, &d.rangs, [x0, y0, l, h]),
            (None, None) => page_sans_royaume(&mut fiche, draw, &mut zones, souris, &d, [x0, y0, l, h]),
        }
    } else {
        crate::journal::dessiner_dans(draw, souris, [x0, y0, l, h]);
    }

    let pied = match (fiche.focus.is_some(), fiche.onglet) {
        (true, _) => "Entrée pour valider · Échap pour fermer",
        (false, 0) => "Maintiens le clic sur ton personnage pour le tourner · K pour fermer",
        (false, 2) => "J ou Échap pour fermer",
        _ => "K ou Échap pour fermer",
    };
    let w = draw.text_width(pied);
    draw.text(pied, [((largeur - w) / 2.0).round(), y0 + h + 4.0], 0xFFD9CDB0, true);
    fiche.zones = zones;
}

fn page_personnage(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, _: [f32; 2], [x0, y0, l, h]: [f32; 4]) {
    let d = fiche.donnees.clone();
    let gauche = 150.0;
    draw.text("FICHE DE PERSONNAGE", [x0 + 12.0, y0 + 10.0], ENCRE_PALE, false);
    let cadre = [x0 + 18.0, y0 + 24.0, gauche - 24.0, h - 92.0];
    charte::encart(draw, cadre);
    draw.fill([cadre[0] + cadre[2] / 2.0 - 22.0, cadre[1] + cadre[3] - 10.0, 44.0, 3.0], 0x283B2F22);
    zones.push((cadre, Action::Tourner));
    if let Some(apparence) = &d.allure {
        allure::montrer_apercu(Some((apparence.clone(), d.taille, d.largeur, d.oreilles, d.visage.clone())));
        let vue = GuiEntityView::new(
            [cadre[0] + 4.0, cadre[1] + 4.0, cadre[0] + cadre[2] - 4.0, cadre[1] + cadre[3] - 4.0],
            (cadre[3] - 14.0) / 2.9,
            0.0625,
            GuiEntityLook::Turned { yaw: fiche.rotation, pitch: 0.0 },
        );
        let _ = draw.entity(&GuiEntity::kind(crate::habitants::TYPE_VIVANT), vue);
        allure::montrer_apercu(None);
    }
    let nom = format!("{} {}", d.prenom, d.nom);
    let k = if draw.text_width(&nom) * 1.5 <= gauche - 12.0 { 1.5 } else { 1.0 };
    let w = draw.text_width(&nom) * k;
    let centre = x0 + 18.0 + (gauche - 24.0) / 2.0;
    ecrire(draw, &nom, [(centre - w / 2.0).round(), cadre[1] + cadre[3] + 6.0], ENCRE, k);
    let sous = format!("{} · {}", d.peuple, d.genre);
    let w = draw.text_width(&sous);
    draw.text(&sous, [(centre - w / 2.0).round(), cadre[1] + cadre[3] + 21.0], ENCRE_DOUCE, false);
    let depuis = if d.creation == 0 { String::new() } else { format!("Arrivé(e) {}", duree(d.maintenant.saturating_sub(d.creation))) };
    if !depuis.is_empty() {
        let w = draw.text_width(&depuis) + 16.0;
        let ruban = [(centre - w / 2.0).round(), cadre[1] + cadre[3] + 33.0, w, 12.0];
        draw.fill(ruban, 0x1F8E2F25);
        charte::contour_or(draw, ruban);
        draw.text(&depuis, [ruban[0] + 8.0, ruban[1] + 2.0], ROUGE, false);
    }
    draw.fill([x0 + gauche, y0 + 12.0, 1.0, h - 24.0], BORD);

    let x = x0 + gauche + 12.0;
    let lr = x0 + l - 12.0 - x;
    let mut y = y0 + 12.0;
    section(draw, "IDENTITÉ", [x, y, lr - 20.0]);
    y += 13.0;
    for (libelle, valeur) in [("Prénom", &d.prenom), ("Nom", &d.nom), ("Genre", &d.genre), ("Peuple", &d.peuple), ("Origine", &d.origine)] {
        ligne(draw, libelle, valeur, [x, y, lr]);
        y += 13.0;
    }
    y += 5.0;
    section(draw, "HISTOIRE", [x, y, lr]);
    y += 12.0;
    let lignes = couper(&*draw, &d.histoire, lr - 12.0);
    let hauteur_histoire = (lignes.len().clamp(2, 6) as f32 * 10.0 + 8.0).min(y0 + h - 76.0 - y);
    let zone = [x, y, lr, hauteur_histoire];
    charte::encart(draw, zone);
    fiche.histoire = zone;
    let places = ((zone[3] - 8.0) / 10.0).max(1.0) as usize;
    fiche.defilement_histoire = fiche.defilement_histoire.min(lignes.len().saturating_sub(places));
    for (rang, morceau) in lignes.iter().skip(fiche.defilement_histoire).take(places).enumerate() {
        draw.text(morceau, [x + 5.0, y + 5.0 + rang as f32 * 10.0], ENCRE, false);
    }
    if lignes.len() > places {
        let piste = zone[3] - 8.0;
        let pouce = (piste * places as f32 / lignes.len() as f32).max(6.0);
        let haut = (piste - pouce) * fiche.defilement_histoire as f32 / (lignes.len() - places) as f32;
        draw.fill([x + lr - 4.0, y + 4.0 + haut, 2.0, pouce], BORD);
    }
    let y = y + hauteur_histoire + 10.0;
    section(draw, "DANS LE ROYAUME", [x, y, lr]);
    let y = y + 13.0;
    let case = ((lr - 8.0) / 3.0).floor();
    let hauteur_case = (y0 + h - 14.0 - y).clamp(34.0, 56.0);
    for (rang, (icone, nombre, libelle)) in [
        ("lettre", d.finies, "quêtes accomplies"),
        ("etoile", d.en_cours, "quêtes en cours"),
        ("coche", d.gens.len(), "connaissances"),
    ]
    .into_iter()
    .enumerate()
    {
        let zone = [x + rang as f32 * (case + 4.0), y, case, hauteur_case];
        charte::encart(draw, zone);
        charte::image(draw, icone, [zone[0] + 6.0, zone[1] + 6.0], 16, 16);
        ecrire(draw, &nombre.to_string(), [zone[0] + 28.0, zone[1] + 6.0], ENCRE, 2.0);
        for (rang_ligne, morceau) in couper(&*draw, libelle, case - 12.0).iter().take(2).enumerate() {
            draw.text(morceau, [zone[0] + 6.0, zone[1] + 26.0 + rang_ligne as f32 * 10.0], ENCRE_DOUCE, false);
        }
    }
}

fn page_gens(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], [x0, y0, l, h]: [f32; 4]) {
    let gauche = 176.0;
    let filtre = fiche.recherche.to_lowercase();
    let gens: Vec<Personne> = fiche
        .donnees
        .gens
        .iter()
        .filter(|g| filtre.is_empty() || g.nom.to_lowercase().contains(&filtre) || g.peuple.to_lowercase().contains(&filtre))
        .cloned()
        .collect();
    draw.text(&format!("LES GENS QUE TU CONNAIS · {}", fiche.donnees.gens.len()), [x0 + 12.0, y0 + 10.0], ENCRE_PALE, false);
    let recherche = [x0 + 12.0, y0 + 23.0, gauche - 22.0, 16.0];
    let image = fiche.image;
    champ(draw, recherche, &fiche.recherche, fiche.focus == Some(Champ::Recherche), "Chercher un nom…", image);
    zones.push((recherche, Action::Focus(Champ::Recherche)));
    let liste = [x0 + 12.0, y0 + 44.0, gauche - 22.0, h - 56.0];
    fiche.liste = liste;
    let pas = 22.0;
    let places = (liste[3] / pas).max(1.0) as usize;
    fiche.defilement = fiche.defilement.min(gens.len().saturating_sub(places));
    for (rang, personne) in gens.iter().skip(fiche.defilement).take(places).enumerate() {
        let zone = [liste[0], liste[1] + rang as f32 * pas, liste[2], pas - 2.0];
        let choisie = personne.cle == fiche.selection;
        if choisie {
            draw.fill(zone, SELECTION);
            draw.fill([zone[0], zone[1], 2.0, zone[3]], ROUGE);
        } else if dans(zone, souris) {
            draw.fill(zone, SURVOL);
        }
        tete(draw, &personne.couches, [zone[0] + 5.0, zone[1] + 2.0], 16);
        let nom = raccourcir(&*draw, &personne.nom, zone[2] - 30.0);
        draw.text(&nom, [zone[0] + 27.0, zone[1] + 2.0], ENCRE, false);
        let detail = if personne.rencontre == 0 {
            personne.peuple.clone()
        } else {
            format!("{} · {}", personne.peuple, duree(fiche.donnees.maintenant.saturating_sub(personne.rencontre)))
        };
        let detail = raccourcir(&*draw, &detail, zone[2] - 30.0);
        draw.text(&detail, [zone[0] + 27.0, zone[1] + 11.0], ENCRE_DOUCE, false);
        zones.push((zone, Action::Personne(personne.cle.clone())));
    }
    if gens.len() > places {
        let pouce = (liste[3] * places as f32 / gens.len() as f32).max(8.0);
        let haut = (liste[3] - pouce) * fiche.defilement as f32 / (gens.len() - places) as f32;
        draw.fill([liste[0] + liste[2] + 3.0, liste[1] + haut, 2.0, pouce], BORD);
    }
    if fiche.donnees.gens.is_empty() {
        for (rang, morceau) in couper(&*draw, "Personne ne s'est encore présenté à toi. Fais un clic droit sur un joueur pour te présenter.", liste[2]).iter().enumerate() {
            draw.text(morceau, [liste[0], liste[1] + rang as f32 * 10.0], ENCRE_PALE, false);
        }
    } else if gens.is_empty() {
        draw.text("Aucun résultat.", [liste[0], liste[1]], ENCRE_PALE, false);
    }
    draw.fill([x0 + gauche, y0 + 12.0, 1.0, h - 24.0], BORD);

    let x = x0 + gauche + 12.0;
    let lr = x0 + l - 12.0 - x;
    let Some(personne) = fiche.donnees.gens.iter().find(|g| g.cle == fiche.selection).cloned() else {
        if !fiche.donnees.gens.is_empty() {
            draw.text("Choisis une personne.", [x, y0 + 14.0], ENCRE_PALE, false);
        }
        return;
    };
    let mut y = y0 + 12.0;
    tete(draw, &personne.couches, [x + 1.0, y + 1.0], 32);
    let k = if draw.text_width(&personne.nom) * 1.5 <= lr - 44.0 { 1.5 } else { 1.0 };
    ecrire(draw, &personne.nom, [x + 42.0, y + 6.0], ENCRE, k);
    draw.text(&format!("{} · {}", personne.peuple, personne.genre), [x + 42.0, y + 21.0], ENCRE_DOUCE, false);
    y += 44.0;
    section(draw, "CE QUE TU SAIS", [x, y, lr]);
    y += 13.0;
    let rencontre = if personne.rencontre == 0 {
        "Il y a longtemps".to_string()
    } else {
        let texte = duree(fiche.donnees.maintenant.saturating_sub(personne.rencontre));
        let mut lettres = texte.chars();
        lettres.next().map(|c| c.to_uppercase().chain(lettres).collect()).unwrap_or(texte)
    };
    ligne(draw, "Rencontre", &rencontre, [x, y, lr]);
    y += 13.0;
    ligne(draw, "Origine", &personne.origine, [x, y, lr]);
    y += 18.0;
    section(draw, "TES NOTES", [x, y, lr]);
    y += 12.0;
    let zone = [x, y, lr, (y0 + h - 40.0 - y).max(30.0)];
    charte::encart(draw, zone);
    let actif = fiche.focus == Some(Champ::Note);
    if actif {
        charte::contour_or(draw, zone);
    }
    zones.push((zone, Action::Focus(Champ::Note)));
    if fiche.note.is_empty() && !actif {
        for (rang, morceau) in couper(&*draw, "Clique ici pour écrire une note sur cette personne. Elle n'est visible que par toi.", lr - 12.0).iter().enumerate() {
            draw.text(morceau, [x + 5.0, y + 5.0 + rang as f32 * 10.0], ENCRE_PALE, false);
        }
    } else {
        let curseur = if actif && (fiche.image / 30) % 2 == 0 { "_" } else { "" };
        let places = ((zone[3] - 8.0) / 10.0).max(1.0) as usize;
        let lignes = couper(&*draw, &format!("{}{curseur}", fiche.note), lr - 12.0);
        let debut = lignes.len().saturating_sub(places);
        for (rang, morceau) in lignes.iter().skip(debut).enumerate() {
            draw.text(morceau, [x + 5.0, y + 5.0 + rang as f32 * 10.0], ENCRE, false);
        }
    }
    let avis = "Si elle change d'apparence, tu ne la reconnaîtras plus.";
    let avis = raccourcir(&*draw, avis, lr);
    draw.text(&avis, [x, y0 + h - 32.0], ENCRE_PALE, false);
}

fn icone(host: &dyn ClientHost, draw: &mut dyn DrawContext, id: &str, position: [f32; 2], taille: f32) {
    if let Some(cle) = Identifier::parse(id).ok().and_then(|cle| host.item_key(&cle)) {
        draw.item(cle, position, taille);
    }
}

fn page_metier(host: &dyn ClientHost, draw: &mut dyn DrawContext, info: &InfoMetier, [x0, y0, l, h]: [f32; 4]) {
    let gauche = 150.0;
    let centre = x0 + 12.0 + (gauche - 18.0) / 2.0;
    draw.text("TON MÉTIER", [x0 + 12.0, y0 + 10.0], ENCRE_PALE, false);
    let cadre = [(centre - 36.0).round(), y0 + 28.0, 72.0, 72.0];
    charte::encart(draw, cadre);
    icone(host, draw, &info.icone, [cadre[0] + 12.0, cadre[1] + 12.0], 48.0);
    let w = draw.text_width(&info.nom) * 2.0;
    ecrire(draw, &info.nom, [(centre - w / 2.0).round(), cadre[1] + cadre[3] + 8.0], ENCRE, 2.0);
    let rang = format!("{} · niveau {}", metiers::RANGS[info.rang as usize], info.niveau);
    let w = draw.text_width(&rang) + 16.0;
    let ruban = [(centre - w / 2.0).round(), cadre[1] + cadre[3] + 28.0, w, 12.0];
    draw.fill(ruban, 0x1F8E2F25);
    charte::contour_or(draw, ruban);
    draw.text(&rang, [ruban[0] + 8.0, ruban[1] + 2.0], ROUGE, false);
    let mut y = ruban[1] + 24.0;
    let largeur_barre = gauche - 24.0;
    let xb = x0 + 12.0;
    draw.text("Expérience", [xb, y], ENCRE_PALE, false);
    let compte = format!("{} / {}", info.xp, info.fin.max(info.xp));
    let wc = draw.text_width(&compte);
    draw.text(&compte, [xb + largeur_barre - wc, y], ENCRE, false);
    y += 11.0;
    let part = if info.fin > info.debut { (info.xp.saturating_sub(info.debut)) as f32 / (info.fin - info.debut) as f32 } else { 1.0 };
    draw.fill([xb, y, largeur_barre, 4.0], 0xFFA89068);
    draw.fill([xb, y, (largeur_barre * part.clamp(0.0, 1.0)).round(), 4.0], 0xFF4F7A35);
    y += 8.0;
    let message = if info.niveau >= info.plafond {
        "Niveau maximum de ton rang".to_string()
    } else {
        format!("Encore {} pour le niveau {}", info.fin.saturating_sub(info.xp), info.niveau + 1)
    };
    for morceau in couper(&*draw, &message, largeur_barre) {
        draw.text(&morceau, [xb, y], ENCRE_PALE, false);
        y += 10.0;
    }
    draw.fill([x0 + gauche, y0 + 12.0, 1.0, h - 24.0], BORD);

    let x = x0 + gauche + 12.0;
    let lr = x0 + l - 12.0 - x;
    let mut y = y0 + 12.0;
    section(draw, "TA PROGRESSION", [x, y, lr - 20.0]);
    y += 16.0;
    let pas = lr / 3.0;
    draw.fill([x + pas / 2.0, y + 7.0, pas * 2.0, 2.0], 0xFFC9B58A);
    for (rang, nom) in metiers::RANGS.iter().enumerate() {
        let cx = x + pas * rang as f32 + pas / 2.0;
        let carre = [(cx - 8.0).round(), y, 16.0, 16.0];
        let (fond, encre) = match (rang as u8).cmp(&info.rang) {
            std::cmp::Ordering::Less => (0xFF8E2F25, 0xFFF0E3C4),
            std::cmp::Ordering::Equal => (0xFFC9A25A, ENCRE),
            std::cmp::Ordering::Greater => (0xFFD8C9A6, ENCRE_PALE),
        };
        draw.fill(carre, fond);
        if rang as u8 == info.rang {
            charte::contour_or(draw, [carre[0] - 2.0, carre[1] - 2.0, 20.0, 20.0]);
        }
        let lettre = &nom[..1];
        let wl = draw.text_width(lettre);
        draw.text(lettre, [(cx - wl / 2.0).round(), y + 4.0], encre, false);
        let wn = draw.text_width(nom);
        draw.text(nom, [(cx - wn / 2.0).round(), y + 20.0], if rang as u8 <= info.rang { ENCRE } else { ENCRE_PALE }, false);
        let niveaux = format!("niv. {} à {}", if rang == 0 { 1 } else { metiers::plafond(rang as u8 - 1) + 1 }, metiers::plafond(rang as u8));
        let wv = draw.text_width(&niveaux);
        draw.text(&niveaux, [(cx - wv / 2.0).round(), y + 30.0], ENCRE_PALE, false);
    }
    y += 44.0;
    let conseil = if (info.rang as usize) < metiers::RANGS.len() - 1 {
        format!(
            "Au niveau {}, va voir le maître de ta guilde : sa quête te fera passer {}.",
            info.plafond,
            metiers::RANGS[info.rang as usize + 1]
        )
    } else {
        "Tu es Maître de ton métier.".to_string()
    };
    for morceau in couper(&*draw, &conseil, lr) {
        draw.text(&morceau, [x, y], ENCRE_DOUCE, false);
        y += 10.0;
    }
    y += 6.0;
    section(draw, "GAGNER DE L'EXPÉRIENCE", [x, y, lr]);
    y += 13.0;
    if info.gains.is_empty() {
        draw.text("Ce métier gagnera son expérience en fabriquant.", [x, y], ENCRE_PALE, false);
        y += 13.0;
    }
    for (libelle, xp) in &info.gains {
        let valeur = format!("+{xp}");
        let wv = draw.text_width(&valeur);
        let texte = raccourcir(&*draw, libelle, lr - wv - 10.0);
        draw.text(&texte, [x, y], ENCRE, false);
        draw.text(&valeur, [x + lr - wv, y], 0xFF4F7A35, false);
        let mut px = x;
        while px < x + lr {
            draw.fill([px, y + 10.0, 1.0, 1.0], 0xFFCDBB92);
            px += 3.0;
        }
        y += 13.0;
    }
    y += 5.0;
    section(draw, "CE QUE TON MÉTIER PERMET", [x, y, lr]);
    y += 13.0;
    if info.permis.is_empty() {
        draw.text("Les fabrications réservées arriveront bientôt.", [x, y], ENCRE_PALE, false);
    }
    for (rang, texte) in &info.permis {
        let acquis = *rang <= info.rang;
        charte::icone(draw, if acquis { "coche" } else { "cadenas" }, [x, y - 2.0]);
        let texte = if acquis { texte.clone() } else { format!("{} : {texte}", metiers::RANGS[*rang as usize]) };
        let lignes = couper(&*draw, &texte, lr - 16.0);
        for morceau in lignes {
            draw.text(&morceau, [x + 15.0, y], if acquis { ENCRE } else { ENCRE_PALE }, false);
            y += 10.0;
        }
        y += 3.0;
    }
}

fn page_sans_metier(host: &dyn ClientHost, draw: &mut dyn DrawContext, liste: &[(String, String, String)], [x0, y0, l, h]: [f32; 4]) {
    let x = x0 + 14.0;
    let lr = l - 28.0;
    charte::image(draw, "ecu", [x, y0 + 12.0], 20, 48);
    ecrire(draw, "Tu n'as pas encore de métier", [x + 26.0, y0 + 11.0], ENCRE, 1.5);
    draw.text("Rends-toi auprès d'une guilde du royaume. Tu ne pourras en exercer qu'un seul.", [x + 26.0, y0 + 25.0], ENCRE_DOUCE, false);
    let mut y = y0 + 44.0;
    section(draw, "LES GUILDES DU ROYAUME", [x, y, lr - 20.0]);
    y += 13.0;
    let colonnes = 4.0;
    let ecart = 5.0;
    let case = ((lr - ecart * (colonnes - 1.0)) / colonnes).floor();
    let hauteur = ((y0 + h - 30.0 - y - ecart * 2.0) / 3.0).floor().min(42.0);
    for (rang, (nom, description, id)) in liste.iter().enumerate() {
        let cx = x + (rang % 4) as f32 * (case + ecart);
        let cy = y + (rang / 4) as f32 * (hauteur + ecart);
        let zone = [cx, cy, case, hauteur];
        charte::encart(draw, zone);
        icone(host, draw, id, [cx + 4.0, cy + 4.0], 16.0);
        draw.text(nom, [cx + 24.0, cy + 5.0], ENCRE, false);
        for (rang_ligne, morceau) in couper(&*draw, description, case - 10.0).iter().take(2).enumerate() {
            draw.text(morceau, [cx + 5.0, cy + 22.0 + rang_ligne as f32 * 9.0], ENCRE_DOUCE, false);
        }
    }
    let note = "Changer de métier coûte de l'argent, demande l'accord d'un MJ et fait perdre rang et expérience.";
    let note = raccourcir(&*draw, note, lr);
    draw.text(&note, [x, y0 + h - 22.0], ENCRE_PALE, false);
}

fn blason(draw: &mut dyn DrawContext, id: &str, [x, y, t]: [f32; 3]) {
    if t >= 64.0 {
        charte::image(draw, &format!("blason_{id}"), [x, y], t as i32, 64);
    } else {
        charte::image(draw, &format!("blason_{id}_petit"), [x, y], t as i32, 32);
    }
}

fn page_royaume(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], info: &InfoRoyaume, rangs: &[String], [x0, y0, l, h]: [f32; 4]) {
    let gauche = 150.0;
    let centre = x0 + 12.0 + (gauche - 18.0) / 2.0;
    draw.text("TON ROYAUME", [x0 + 12.0, y0 + 10.0], ENCRE_PALE, false);
    blason(draw, &info.id, [(centre - 32.0).round(), y0 + 28.0, 64.0]);
    let w = draw.text_width(&info.nom) * 2.0;
    ecrire(draw, &info.nom, [(centre - w / 2.0).round(), y0 + 102.0], ENCRE, 2.0);
    for (rang, morceau) in couper(&*draw, &info.maison, gauche - 20.0).iter().take(2).enumerate() {
        let w = draw.text_width(morceau);
        draw.text(morceau, [(centre - w / 2.0).round(), y0 + 124.0 + rang as f32 * 10.0], info.couleur, false);
    }
    let devise = format!("« {} »", info.devise);
    for (rang, morceau) in couper(&*draw, &devise, gauche - 20.0).iter().take(3).enumerate() {
        let w = draw.text_width(morceau);
        draw.text(morceau, [(centre - w / 2.0).round(), y0 + 150.0 + rang as f32 * 10.0], ENCRE_DOUCE, false);
    }
    let retour = [x0 + 18.0, y0 + h - 50.0, gauche - 24.0, 16.0];
    charte::bouton(draw, retour, "Retour au clan", false, dans(retour, souris));
    zones.push((retour, Action::VueRoyaume(false)));
    if info.seigneur {
        let gerer = [x0 + 18.0, y0 + h - 30.0, gauche - 24.0, 16.0];
        charte::bouton(draw, gerer, if fiche.gestion { "Fermer la gestion" } else { "Gérer le royaume" }, fiche.gestion, dans(gerer, souris));
        zones.push((gerer, Action::Gestion));
    }
    let x = x0 + gauche + 12.0;
    let lr = x0 + l - 12.0 - x;
    if info.seigneur && fiche.gestion {
        gestion_royaume(fiche, draw, zones, souris, info, rangs, [x, y0, lr, h]);
        return;
    }
    let mut y = y0 + 12.0;
    section(draw, "TON RANG", [x, y, lr - 20.0]);
    y += 14.0;
    for (rang, nom) in rangs.iter().enumerate() {
        let zone = [x, y, lr, 16.0];
        let actuel = rang as u8 == info.rang;
        if actuel {
            draw.fill(zone, SELECTION);
            draw.fill([zone[0], zone[1], 2.0, zone[3]], info.couleur);
        }
        let couleur = if rang as u8 <= info.rang { ENCRE } else { ENCRE_PALE };
        draw.text(&format!("{}. {}", rang + 1, nom), [x + 8.0, y + 4.0], couleur, false);
        if actuel {
            let t = "ton rang";
            draw.text(t, [x + lr - draw.text_width(t) - 6.0, y + 4.0], info.couleur, false);
        }
        y += 18.0;
    }
    y += 8.0;
    section(draw, "GUERRES EN COURS", [x, y, lr]);
    y += 14.0;
    if info.ennemis.is_empty() {
        draw.text("Le royaume est en paix.", [x + 4.0, y], ENCRE_DOUCE, false);
    } else {
        for ennemi in &info.ennemis {
            draw.text(&format!("⚔ En guerre contre {ennemi}"), [x + 4.0, y], ROUGE, false);
            y += 11.0;
        }
        draw.text("Ses sujets peuvent être attaqués, et tu peux les attaquer.", [x + 4.0, y + 3.0], ENCRE_PALE, false);
        y += 14.0;
    }
    if !info.hostilites.is_empty() {
        y += 14.0;
        section(draw, "CLANS HOSTILES", [x, y, lr]);
        y += 14.0;
        for ligne in &info.hostilites {
            draw.text(&raccourcir(&*draw, ligne, lr - 4.0), [x + 4.0, y], ROUGE, false);
            y += 11.0;
        }
    }
}

fn gestion_royaume(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], info: &InfoRoyaume, rangs: &[String], [x, y0, lr, h]: [f32; 4]) {
    let mut y = y0 + 12.0;
    section(draw, &format!("SUJETS DU ROYAUME · {}", info.membres.len()), [x, y, lr - 20.0]);
    y += 14.0;
    let par_page = 5;
    let pages = info.membres.len().div_ceil(par_page).max(1);
    fiche.page = fiche.page.min(pages - 1);
    let seigneur = rangs.len().saturating_sub(1) as u8;
    for (cle, nom, rang) in info.membres.iter().skip(fiche.page * par_page).take(par_page) {
        let titre = rangs.get(*rang as usize).cloned().unwrap_or_default();
        draw.text(&raccourcir(&*draw, nom, lr - 210.0), [x + 4.0, y + 5.0], ENCRE, false);
        draw.text(&titre, [x + lr - 200.0, y + 5.0], info.couleur, false);
        if *rang < seigneur {
            if *rang + 1 < seigneur {
                let b = [x + lr - 126.0, y + 1.0, 62.0, 16.0];
                charte::bouton(draw, b, "Promouvoir", false, dans(b, souris));
                zones.push((b, Action::Royaume("promouvoir".into(), cle.clone())));
            }
            if *rang > 0 {
                let b = [x + lr - 62.0, y + 1.0, 62.0, 16.0];
                charte::bouton(draw, b, "Rétrograder", false, dans(b, souris));
                zones.push((b, Action::Royaume("retrograder".into(), cle.clone())));
            }
        }
        y += 19.0;
    }
    if pages > 1 {
        let avant = [x, y, 16.0, 14.0];
        let apres = [x + 60.0, y, 16.0, 14.0];
        charte::bouton(draw, avant, "<", false, dans(avant, souris));
        charte::bouton(draw, apres, ">", false, dans(apres, souris));
        zones.push((avant, Action::Page(-1)));
        zones.push((apres, Action::Page(1)));
        draw.text(&format!("{}/{}", fiche.page + 1, pages), [x + 24.0, y + 3.0], ENCRE_DOUCE, false);
    }
    y = y0 + 12.0 + 14.0 + par_page as f32 * 19.0 + 20.0;
    section(draw, "DÉCLARER UN CLAN HOSTILE (48 H)", [x, y, lr]);
    y += 13.0;
    let image = fiche.image;
    let saisie = [x, y, lr, 16.0];
    champ(draw, saisie, &fiche.motif, fiche.focus == Some(Champ::Motif), "Motif visible de tous (10 caractères min.)…", image);
    zones.push((saisie, Action::Focus(Champ::Motif)));
    y += 20.0;
    if info.clans.is_empty() {
        draw.text("Aucun clan n'existe pour l'instant.", [x + 4.0, y + 2.0], ENCRE_PALE, false);
    }
    let places = ((y0 + h - 10.0 - y) / 18.0).max(0.0) as usize;
    for (id, nom, etat, possible) in info.clans.iter().take(places) {
        draw.text(&raccourcir(&*draw, nom, lr - 190.0), [x + 4.0, y + 4.0], ENCRE, false);
        draw.text(etat, [x + lr - 180.0, y + 4.0], if *possible { ENCRE_PALE } else { ROUGE }, false);
        if *possible {
            let b = [x + lr - 62.0, y, 62.0, 16.0];
            let attente = fiche.confirmation.as_ref().is_some_and(|(v, a)| v == "hostilite" && *a == id.to_string());
            charte::bouton_rouge(draw, b, if attente { "Confirmer ?" } else { "Déclarer" }, dans(b, souris) || attente);
            zones.push((b, Action::Royaume("hostilite".into(), id.to_string())));
        }
        y += 18.0;
    }
}

fn page_sans_royaume(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], d: &Donnees, [x0, y0, l, h]: [f32; 4]) {
    let liste = &d.royaumes;
    let x = x0 + 14.0;
    let lr = l - 28.0;
    charte::image(draw, "ecu", [x, y0 + 12.0], 20, 48);
    ecrire(draw, "Tu ne fais partie d'aucun clan", [x + 26.0, y0 + 11.0], ENCRE, 1.5);
    draw.text("Fonde ou rejoins un clan. Un clan peut ensuite servir un royaume, auprès de ses émissaires.", [x + 26.0, y0 + 25.0], ENCRE_DOUCE, false);
    let mut y = y0 + 44.0;
    section(draw, "LES ROYAUMES", [x, y, lr - 20.0]);
    y += 13.0;
    let ecart = 5.0;
    let n = liste.len().max(1) as f32;
    let case = ((lr - ecart * (n - 1.0)) / n).floor();
    let hauteur = 116.0;
    for (rang, r) in liste.iter().enumerate() {
        let cx = x + rang as f32 * (case + ecart);
        let zone = [cx, y, case, hauteur];
        charte::encart(draw, zone);
        let milieu = cx + case / 2.0;
        blason(draw, &r.id, [(milieu - 16.0).round(), y + 8.0, 32.0]);
        let w = draw.text_width(&r.nom);
        draw.text(&r.nom, [(milieu - w / 2.0).round(), y + 46.0], ENCRE, false);
        let mut yl = y + 59.0;
        for morceau in couper(&*draw, &r.maison, case - 8.0).iter().take(2) {
            let w = draw.text_width(morceau);
            draw.text(morceau, [(milieu - w / 2.0).round(), yl], r.couleur, false);
            yl += 10.0;
        }
        yl += 4.0;
        for morceau in couper(&*draw, &format!("« {} »", r.devise), case - 8.0).iter().take(3) {
            let w = draw.text_width(morceau);
            draw.text(morceau, [(milieu - w / 2.0).round(), yl], ENCRE_DOUCE, false);
            yl += 10.0;
        }
    }
    let mut y = y + hauteur + 8.0;
    section(draw, "FONDER OU REJOINDRE UN CLAN", [x, y, lr]);
    y += 13.0;
    for (id, nom) in d.invitations.iter().take(2) {
        let zone = [x, y, lr, 18.0];
        draw.fill(zone, SURVOL);
        draw.text(&raccourcir(&*draw, &format!("Le clan « {nom} » t'invite."), lr - 150.0), [x + 6.0, y + 5.0], ENCRE, false);
        let accepter = [x + lr - 140.0, y + 1.0, 68.0, 16.0];
        let refuser = [x + lr - 69.0, y + 1.0, 68.0, 16.0];
        charte::bouton(draw, accepter, "Accepter", false, dans(accepter, souris));
        charte::bouton(draw, refuser, "Refuser", false, dans(refuser, souris));
        zones.push((accepter, Action::Clan("accepter".into(), id.to_string())));
        zones.push((refuser, Action::Clan("refuser".into(), id.to_string())));
        y += 21.0;
    }
    let image = fiche.image;
    let saisie = [x, y, lr - 112.0, 16.0];
    champ(draw, saisie, &fiche.nom_clan, fiche.focus == Some(Champ::Clan), "Nom de ton futur clan…", image);
    zones.push((saisie, Action::Focus(Champ::Clan)));
    let fonder = [x + lr - 106.0, y, 106.0, 16.0];
    charte::bouton(draw, fonder, "Fonder un clan", false, dans(fonder, souris));
    zones.push((fonder, Action::Clan("fonder".into(), String::new())));
    let note = format!("Un clan compte au plus {} membres. Sans royaume, personne ne peut t'attaquer.", royaumes::membres_max_clan());
    let note = raccourcir(&*draw, &note, lr);
    draw.text(&note, [x, y0 + h - 18.0], ENCRE_PALE, false);
}

fn bouton_clan(fiche: &Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], zone: [f32; 4], texte: &str, verbe: &str, arg: &str, danger: bool) {
    let attente = fiche.confirmation.as_ref().is_some_and(|(v, a)| v == verbe && a == arg);
    let texte = if attente { "Confirmer ?" } else { texte };
    if danger {
        charte::bouton_rouge(draw, zone, texte, dans(zone, souris) || attente);
    } else {
        charte::bouton(draw, zone, texte, false, dans(zone, souris));
    }
    zones.push((zone, Action::Clan(verbe.into(), arg.into())));
}

fn page_clan(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], clan: &InfoClan, [x0, y0, l, h]: [f32; 4]) {
    let gauche = 150.0;
    let centre = x0 + 12.0 + (gauche - 18.0) / 2.0;
    let largeur_gauche = gauche - 24.0;
    draw.text("TON CLAN", [x0 + 12.0, y0 + 10.0], ENCRE_PALE, false);
    let apercu = fiche.edition.clone().unwrap_or_else(|| clan.blason.clone());
    blason::dessiner(draw, clan.fond, &apercu, [(centre - 12.0).round(), y0 + 26.0], 2);
    let k = if draw.text_width(&clan.nom) * 2.0 <= largeur_gauche { 2.0 } else { 1.0 };
    let nom = raccourcir(&*draw, &clan.nom, largeur_gauche / k);
    let w = draw.text_width(&nom) * k;
    ecrire(draw, &nom, [(centre - w / 2.0).round(), y0 + 72.0], ENCRE, k);
    let compte = format!("{} / {} membres", clan.membres.len(), clan.max);
    let w = draw.text_width(&compte);
    draw.text(&compte, [(centre - w / 2.0).round(), y0 + 92.0], ENCRE_DOUCE, false);
    let age = format!("Fondé {}", duree(fiche.donnees.maintenant.saturating_sub(clan.creation)));
    let w = draw.text_width(&age);
    draw.text(&age, [(centre - w / 2.0).round(), y0 + 103.0], ENCRE_PALE, false);
    let bx = x0 + 18.0;
    match &clan.royaume {
        Some((id, nom, couleur, rang)) => {
            let texte = raccourcir(&*draw, &format!("{nom} · {rang}"), largeur_gauche - 20.0);
            let w = draw.text_width(&texte) + 20.0;
            let gx = (centre - w / 2.0).round();
            blason(draw, id, [gx, y0 + 114.0, 16.0]);
            draw.text(&texte, [gx + 20.0, y0 + 118.0], *couleur, false);
        }
        None => {
            let texte = "Clan libre";
            let w = draw.text_width(texte);
            draw.text(texte, [(centre - w / 2.0).round(), y0 + 118.0], ENCRE_DOUCE, false);
        }
    }
    let mut by = y0 + 136.0;
    if clan.chef {
        let gerer = [bx, by, largeur_gauche, 16.0];
        charte::bouton(draw, gerer, if fiche.gestion { "Fermer la gestion" } else { "Gérer le clan" }, fiche.gestion, dans(gerer, souris));
        zones.push((gerer, Action::Gestion));
        by += 20.0;
        let modele = [bx, by, largeur_gauche, 16.0];
        charte::bouton(draw, modele, "Blason du clan", fiche.edition.is_some(), dans(modele, souris));
        zones.push((modele, Action::Blason));
        by += 20.0;
    }
    if clan.royaume.is_some() {
        let voir = [bx, by, largeur_gauche, 16.0];
        charte::bouton(draw, voir, "Voir le royaume", false, dans(voir, souris));
        zones.push((voir, Action::VueRoyaume(true)));
        by += 20.0;
    }
    if !fiche.gestion {
        bouton_clan(fiche, draw, zones, souris, [bx, by, largeur_gauche, 16.0], "Bannière du clan", "banniere", "", false);
        by += 20.0;
    }
    bouton_clan(fiche, draw, zones, souris, [bx, by, largeur_gauche, 16.0], "Quitter le clan", "quitter", "", true);
    by += 26.0;
    if clan.chef && fiche.gestion {
        let image = fiche.image;
        let saisie = [bx, by, largeur_gauche, 16.0];
        champ(draw, saisie, &fiche.nom_clan, fiche.focus == Some(Champ::Clan), "Nouveau nom…", image);
        zones.push((saisie, Action::Focus(Champ::Clan)));
        by += 19.0;
        bouton_clan(fiche, draw, zones, souris, [bx, by, largeur_gauche, 16.0], "Renommer", "renommer", "", false);
        by += 26.0;
        bouton_clan(fiche, draw, zones, souris, [bx, by, largeur_gauche, 16.0], "Dissoudre le clan", "dissoudre", "", true);
    }
    let x = x0 + gauche + 12.0;
    let lr = x0 + l - 12.0 - x;
    if clan.chef
        && let Some(calques) = fiche.edition.clone()
    {
        editeur_blason(fiche, draw, zones, souris, clan, &calques, [x, y0, lr, h]);
        return;
    }
    let mut y = y0 + 12.0;
    if !clan.devise.is_empty() {
        let texte = raccourcir(&*draw, &format!("« {} »", clan.devise), lr - 24.0);
        let w = draw.text_width(&texte);
        draw.text(&texte, [(x + (lr - 20.0 - w) / 2.0).round(), y], ENCRE_DOUCE, false);
        y += 14.0;
    }
    section(draw, "MEMBRES", [x, y, lr - 20.0]);
    y += 14.0;
    for m in &clan.membres {
        let zone = [x, y, lr, 20.0];
        if m.moi {
            draw.fill(zone, SELECTION);
        }
        tete(draw, &m.couches, [x + 3.0, y + 2.0], 16);
        let mut nom = m.nom.clone();
        if m.chef {
            nom.push_str("  · chef");
        }
        draw.text(&raccourcir(&*draw, &nom, lr - 150.0), [x + 24.0, y + 6.0], if m.chef { ROUGE } else { ENCRE }, false);
        if clan.chef && fiche.gestion && !m.moi {
            bouton_clan(fiche, draw, zones, souris, [x + lr - 64.0, y + 2.0, 62.0, 16.0], "Exclure", "exclure", &m.cle, true);
            let titre = if m.chef { "Retirer chef" } else { "Nommer chef" };
            bouton_clan(fiche, draw, zones, souris, [x + lr - 144.0, y + 2.0, 78.0, 16.0], titre, "chef", &m.cle, false);
        }
        y += 22.0;
    }
    for (cle, nom) in &clan.invites {
        draw.text(&raccourcir(&*draw, &format!("{nom} (invité)"), lr - 90.0), [x + 24.0, y + 6.0], ENCRE_PALE, false);
        if clan.chef && fiche.gestion {
            bouton_clan(fiche, draw, zones, souris, [x + lr - 64.0, y + 2.0, 62.0, 16.0], "Annuler", "annuler", cle, false);
        }
        y += 22.0;
    }
    if !(clan.chef && fiche.gestion) && !clan.hostilites.is_empty() {
        y += 6.0;
        section(draw, "HOSTILITÉS", [x, y, lr]);
        y += 14.0;
        for ligne in &clan.hostilites {
            for morceau in couper(&*draw, ligne, lr - 8.0).iter().take(2) {
                draw.text(morceau, [x + 4.0, y], if ligne.starts_with('⚔') { ROUGE } else { ENCRE_DOUCE }, false);
                y += 10.0;
            }
            y += 3.0;
        }
    }
    if clan.chef && fiche.gestion {
        y += 4.0;
        section(draw, "INVITER UNE CONNAISSANCE", [x, y, lr]);
        y += 14.0;
        let place = clan.membres.len() + clan.invites.len() < clan.max;
        if !place {
            draw.text("Le clan est complet.", [x + 4.0, y + 2.0], ENCRE_PALE, false);
        } else if clan.invitables.is_empty() {
            draw.text("Aucune connaissance sans royaume ni clan.", [x + 4.0, y + 2.0], ENCRE_PALE, false);
        } else {
            let places = ((y0 + h - 12.0 - y) / 20.0).max(0.0) as usize;
            for (cle, nom) in clan.invitables.iter().take(places) {
                draw.text(&raccourcir(&*draw, nom, lr - 80.0), [x + 4.0, y + 5.0], ENCRE, false);
                bouton_clan(fiche, draw, zones, souris, [x + lr - 64.0, y, 62.0, 16.0], "Inviter", "inviter", cle, false);
                y += 20.0;
            }
        }
    }
}

fn editeur_blason(fiche: &mut Fiche, draw: &mut dyn DrawContext, zones: &mut Vec<([f32; 4], Action)>, souris: [f32; 2], clan: &InfoClan, calques: &[(String, u8)], [x, y0, lr, h]: [f32; 4]) {
    let mut y = y0 + 12.0;
    section(draw, &format!("CALQUES  {} / {}", calques.len(), blason::MAX_CALQUES), [x, y, lr]);
    y += 14.0;
    if calques.is_empty() {
        draw.text("Aucun calque : ajoute-en un pour orner l'écu.", [x + 4.0, y + 4.0], ENCRE_PALE, false);
        y += 17.0;
    }
    for (i, (motif, teinte)) in calques.iter().enumerate() {
        let zone = [x, y, lr, 16.0];
        if i == fiche.calque {
            draw.fill(zone, SELECTION);
        } else if dans(zone, souris) {
            draw.fill(zone, SURVOL);
        }
        zones.push((zone, Action::Calque(i)));
        draw.fill([x + 3.0, y + 3.0, 10.0, 10.0], BORD);
        draw.fill([x + 4.0, y + 4.0, 8.0, 8.0], blason::couleur(*teinte));
        let texte = format!("{} · {}", blason::nom_motif(motif), blason::nom_couleur(*teinte));
        draw.text(&raccourcir(&*draw, &texte, lr - 74.0), [x + 17.0, y + 4.0], ENCRE, false);
        for (k, (symbole, action)) in [("▲", Action::Deplacer(i, -1)), ("▼", Action::Deplacer(i, 1)), ("✕", Action::RetirerCalque(i))].into_iter().enumerate() {
            let b = [x + lr - 53.0 + k as f32 * 18.0, y + 1.0, 16.0, 14.0];
            charte::bouton(draw, b, symbole, false, dans(b, souris));
            zones.push((b, action));
        }
        y += 17.0;
    }
    if calques.len() < blason::MAX_CALQUES {
        let b = [x, y + 1.0, 110.0, 15.0];
        charte::bouton(draw, b, "Ajouter un calque", false, dans(b, souris));
        zones.push((b, Action::AjouterCalque));
        y += 19.0;
    }
    y += 3.0;
    if let Some((choisi, teinte)) = calques.get(fiche.calque).cloned() {
        section(draw, "COULEUR", [x, y, lr]);
        y += 13.0;
        for (i, (_, c)) in blason::COULEURS.iter().enumerate() {
            let b = [x + i as f32 * 16.0, y, 14.0, 14.0];
            draw.fill(b, BORD);
            draw.fill([b[0] + 1.0, b[1] + 1.0, 12.0, 12.0], *c);
            if i as u8 == teinte {
                charte::contour_or(draw, [b[0] - 1.0, b[1] - 1.0, 16.0, 16.0]);
            }
            zones.push((b, Action::Teinte(i as u8)));
        }
        y += 19.0;
        let par_ligne = ((lr + 3.0) / 17.0).floor().max(1.0) as usize;
        let haut = y;
        y += 13.0;
        let mut survol = None;
        for (i, (id, nom)) in blason::MOTIFS.iter().enumerate() {
            let b = [x + (i % par_ligne) as f32 * 17.0, y + (i / par_ligne) as f32 * 26.0, 14.0, 24.0];
            blason::dessiner(draw, clan.fond, &[((*id).to_string(), teinte)], [b[0] + 1.0, b[1] + 1.0], 1);
            if *id == choisi {
                charte::contour_or(draw, [b[0] - 1.0, b[1] - 1.0, 16.0, 26.0]);
            }
            if dans(b, souris) {
                survol = Some(*nom);
            }
            zones.push((b, Action::Motif((*id).to_string())));
        }
        let titre = format!("MOTIF · {}", survol.unwrap_or(blason::nom_motif(&choisi)).to_uppercase());
        section(draw, &titre, [x, haut, lr]);
    }
    let bas = y0 + h - 24.0;
    let image = fiche.image;
    let saisie = [x, bas, lr - 176.0, 16.0];
    champ(draw, saisie, &fiche.devise, fiche.focus == Some(Champ::Devise), "Devise du clan (facultative)…", image);
    zones.push((saisie, Action::Focus(Champ::Devise)));
    let enregistrer = [x + lr - 170.0, bas, 84.0, 16.0];
    charte::bouton(draw, enregistrer, "Enregistrer", false, dans(enregistrer, souris));
    zones.push((enregistrer, Action::Enregistrer));
    let annuler = [x + lr - 82.0, bas, 82.0, 16.0];
    charte::bouton(draw, annuler, "Annuler", false, dans(annuler, souris));
    zones.push((annuler, Action::AnnulerBlason));
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    let souris = event.screen.mouse;
    let action = fiche.zones.iter().rev().find(|(zone, _)| dans(*zone, souris)).map_or(Action::Rien, |(_, action)| action.clone());
    if fiche.onglet == 2 && matches!(action, Action::Rien) {
        drop(fiche);
        return crate::journal::cliquer(event);
    }
    if !matches!(action, Action::Focus(Champ::Note)) && fiche.focus == Some(Champ::Note) {
        sauver_note(&mut fiche);
    }
    match action {
        Action::Onglet(onglet) => changer_onglet(&mut fiche, onglet),
        Action::Tourner => {
            fiche.saisie = true;
            fiche.focus = None;
        }
        Action::Personne(cle) => {
            choisir(&mut fiche, cle);
            fiche.focus = None;
        }
        Action::Focus(champ) => fiche.focus = Some(champ),
        Action::VueRoyaume(vue) => {
            fiche.vue_royaume = vue;
            fiche.edition = None;
            fiche.gestion = false;
            fiche.confirmation = None;
        }
        Action::Page(pas) => {
            fiche.page = fiche.page.saturating_add_signed(pas);
        }
        Action::Royaume(verbe, arg) => {
            let confirme = fiche.confirmation.as_ref().is_some_and(|(v, a)| *v == verbe && *a == arg);
            if verbe == "hostilite" && !confirme {
                fiche.confirmation = Some((verbe, arg));
            } else {
                let note = if verbe == "hostilite" { std::mem::take(&mut fiche.motif) } else { String::new() };
                fiche.envois.push(DemandeFiche { cle: format!("royaume:{verbe}:{arg}"), note });
                fiche.confirmation = None;
                fiche.focus = None;
            }
        }
        Action::Gestion => {
            fiche.gestion = !fiche.gestion;
            fiche.confirmation = None;
            fiche.edition = None;
        }
        Action::Blason => {
            fiche.edition = match fiche.edition {
                Some(_) => None,
                None => Some(fiche.donnees.clan.as_ref().map(|c| c.blason.clone()).unwrap_or_default()),
            };
            fiche.devise = fiche.donnees.clan.as_ref().map(|c| c.devise.clone()).unwrap_or_default();
            fiche.calque = 0;
            fiche.gestion = false;
            fiche.confirmation = None;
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
            let confirme = fiche.confirmation.as_ref().is_some_and(|(v, a)| *v == verbe && *a == arg);
            if danger && !confirme {
                fiche.confirmation = Some((verbe, arg));
            } else {
                let note = if matches!(verbe.as_str(), "fonder" | "renommer") { std::mem::take(&mut fiche.nom_clan) } else { String::new() };
                fiche.envois.push(DemandeFiche { cle: format!("clan:{verbe}:{arg}"), note });
                fiche.confirmation = None;
                fiche.focus = None;
                if verbe == "quitter" || verbe == "dissoudre" {
                    fiche.gestion = false;
                }
            }
        }
        Action::Fermer => A_FERMER.store(true, Ordering::Relaxed),
        Action::Rien => {
            fiche.focus = None;
            fiche.confirmation = None;
        }
    }
    Flow::Cancel
}

pub fn glisser(event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    if fiche.saisie {
        fiche.rotation = (fiche.rotation - event.delta[0] * 2.0).rem_euclid(360.0);
    }
    Flow::Cancel
}

pub fn relacher() -> Flow {
    FICHE.lock().unwrap().saisie = false;
    Flow::Cancel
}

pub fn molette(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    if fiche.onglet == 2 {
        drop(fiche);
        return crate::journal::molette(event);
    }
    let souris = event.screen.mouse;
    let haut = event.scroll[1] > 0.0;
    if fiche.onglet == 0 && dans(fiche.histoire, souris) {
        fiche.defilement_histoire = if haut { fiche.defilement_histoire.saturating_sub(1) } else { fiche.defilement_histoire + 1 };
    } else if fiche.onglet == 1 && dans(fiche.liste, souris) {
        fiche.defilement = if haut { fiche.defilement.saturating_sub(1) } else { fiche.defilement + 1 };
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let mut fiche = FICHE.lock().unwrap();
    match (event.key, fiche.focus) {
        ("key.keyboard.k", None) => {
            A_FERMER.store(true, Ordering::Relaxed);
            Flow::Cancel
        }
        ("key.keyboard.j", None) => {
            if fiche.onglet == 2 {
                A_FERMER.store(true, Ordering::Relaxed);
            } else {
                changer_onglet(&mut fiche, 2);
            }
            Flow::Cancel
        }
        ("key.keyboard.escape", Some(_)) => {
            sauver_note(&mut fiche);
            fiche.focus = None;
            Flow::Cancel
        }
        ("key.keyboard.enter" | "key.keyboard.keypad.enter", Some(_)) => {
            sauver_note(&mut fiche);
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

pub fn caractere(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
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
        Some(Champ::Devise) if fiche.devise.chars().count() < blason::LIMITE_DEVISE => fiche.devise.push(event.c),
        _ => {}
    }
    Flow::Cancel
}
