use crate::allure::{self, Allure};
use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE};
use crate::stockage::{ConfigPath, Fichiers};
use crate::{dans, logique, personnage};
use mod_api::{
    ClientHost, DrawContext, Flow, GuiEntity, GuiEntityLook, GuiEntityView, IPayloadContext,
    PlayerRef, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent,
    ServerHost, Text, ToClient, ToServer,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

const DISTANCE: f64 = 6.0;

#[derive(mod_api::Wire, Clone)]
pub struct OuvrirRencontre {
    pub entite: i32,
    pub nom: String,
    pub deja: bool,
    pub peut: bool,
}

#[derive(mod_api::Wire, Clone)]
pub struct ActionRencontre {
    pub entite: i32,
    pub action: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct Observation {
    pub entite: i32,
    pub nom: String,
    pub lignes: Vec<String>,
}

#[derive(mod_api::Wire, Clone)]
pub struct DemandeRencontre {
    pub entite: i32,
}

pub static DEMANDE_VERS_SERVEUR: OnceLock<ToServer<DemandeRencontre>> = OnceLock::new();
pub static VERS_CLIENT: OnceLock<ToClient<OuvrirRencontre>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<ActionRencontre>> = OnceLock::new();
pub static OBSERVATION_VERS_CLIENT: OnceLock<ToClient<Observation>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);













pub fn recevoir_demande(_: DemandeRencontre, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}


pub fn recevoir_action(_: ActionRencontre, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}



struct Radial {
    entite: u32,
    nom: String,
    deja: bool,
    peut: bool,
    debut: Instant,
    moi: Option<[f64; 3]>,
    cible: Option<[f64; 3]>,
    survol: Option<usize>,
    eclat: [f32; 4],
}

struct Regard {
    nom: String,
    entite: u32,
    lignes: Vec<String>,
    debut: Instant,
    fermer: [f32; 4],
    feuille: [f32; 4],
}

enum Vue {
    Radial(Radial),
    Regard(Regard),
}

static VUE: Mutex<Option<Vue>> = Mutex::new(None);
static ENVOIS: Mutex<Vec<ActionRencontre>> = Mutex::new(Vec::new());

pub fn ouvert() -> bool {
    VUE.lock().unwrap().is_some()
}

pub fn fermer() {
    *VUE.lock().unwrap() = None;
}

pub fn envois() -> Vec<ActionRencontre> {
    std::mem::take(&mut *ENVOIS.lock().unwrap())
}

pub fn recevoir_ouverture(
    valeur: OuvrirRencontre,
    _: &mut dyn IPayloadContext,
) -> Result<(), String> {
    *VUE.lock().unwrap() = Some(Vue::Radial(Radial {
        entite: valeur.entite.max(0) as u32,
        nom: valeur.nom,
        deja: valeur.deja,
        peut: valeur.peut,
        debut: Instant::now(),
        moi: None,
        cible: None,
        survol: None,
        eclat: [0.0; 4],
    }));
    A_OUVRIR.store(true, Ordering::Relaxed);
    Ok(())
}

pub fn recevoir_observation(
    valeur: Observation,
    _: &mut dyn IPayloadContext,
) -> Result<(), String> {
    *VUE.lock().unwrap() = Some(Vue::Regard(Regard {
        nom: valeur.nom,
        entite: valeur.entite.max(0) as u32,
        lignes: valeur.lignes,
        debut: Instant::now(),
        fermer: [0.0; 4],
        feuille: [0.0; 4],
    }));
    A_OUVRIR.store(true, Ordering::Relaxed);
    Ok(())
}

fn ecart(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

pub fn surveiller(host: &dyn ClientHost) {
    let mut vue = VUE.lock().unwrap();
    let Some(Vue::Radial(radial)) = vue.as_mut() else {
        return;
    };
    let moi = host.local_player().and_then(|j| j.entity().position(host));
    let cible = host.entity(radial.entite).and_then(|e| e.position(host));
    let (Some(moi), Some(cible)) = (moi, cible) else {
        A_FERMER.store(true, Ordering::Relaxed);
        return;
    };
    let depart_moi = *radial.moi.get_or_insert(moi);
    let depart_cible = *radial.cible.get_or_insert(cible);
    if ecart(moi, depart_moi) > 0.8
        || ecart(cible, depart_cible) > 3.0
        || ecart(moi, cible) > DISTANCE + 1.0
    {
        A_FERMER.store(true, Ordering::Relaxed);
    }
}

fn fondu(argb: u32, part: f32) -> u32 {
    let alpha = ((argb >> 24) as f32 * part.clamp(0.0, 1.0)) as u32;
    (alpha << 24) | (argb & 0x00FF_FFFF)
}

fn anneau(
    draw: &mut dyn DrawContext,
    [cx, cy]: [f32; 2],
    r1: f32,
    r2: f32,
    a0: f32,
    a1: f32,
    couleur: u32,
) {
    let pas = ((a1 - a0) / 0.09).ceil().max(1.0) as usize;
    for i in 0..pas {
        let t0 = a0 + (a1 - a0) * i as f32 / pas as f32;
        let t1 = a0 + (a1 - a0) * (i + 1) as f32 / pas as f32;
        let p = |r: f32, t: f32| [cx + r * t.cos(), cy + r * t.sin()];
        draw.quad([p(r1, t0), p(r1, t1), p(r2, t1), p(r2, t0)], couleur);
    }
}

fn libelle_centre(draw: &mut dyn DrawContext, texte: &str, [x, y]: [f32; 2], couleur: u32) {
    let w = draw.text_width(texte);
    draw.text(
        texte,
        [(x - w / 2.0).round(), (y - 4.0).round()],
        couleur,
        false,
    );
}

const PARTS: usize = 4;

fn choix(radial: &Radial) -> [(&'static str, &'static str, bool); PARTS] {
    let presenter = if radial.deja {
        "Déjà présenté"
    } else {
        "Se présenter"
    };
    [
        (presenter, "presenter", radial.peut && !radial.deja),
        ("Observer", "observer", true),
        ("Échanger", "echanger", false),
        ("Fermer", "fermer", true),
    ]
}

fn angle_de(i: usize) -> f32 {
    -PI / 2.0 + i as f32 * TAU / PARTS as f32
}

fn pointe(centre: [f32; 2], souris: [f32; 2], interieur: f32) -> Option<usize> {
    let (dx, dy) = (souris[0] - centre[0], souris[1] - centre[1]);
    if dx * dx + dy * dy < interieur * interieur {
        return None;
    }
    let a = dy.atan2(dx);
    (0..PARTS).min_by(|&i, &j| {
        let ei = (a - angle_de(i)).sin().atan2((a - angle_de(i)).cos()).abs();
        let ej = (a - angle_de(j)).sin().atan2((a - angle_de(j)).cos()).abs();
        ei.total_cmp(&ej)
    })
}

fn buste(draw: &mut dyn DrawContext, entite: u32, rect: [f32; 4], tourne: f32) -> bool {
    let Some(vu) = allure::vu(entite) else {
        return false;
    };
    let Some(apparence): Option<Allure> = vu.allure.clone() else {
        return false;
    };
    allure::montrer_apercu(Some((
        apparence,
        vu.taille,
        vu.largeur,
        vu.oreilles,
        vu.visage.clone(),
    )));
    let vue = GuiEntityView::new(
        rect,
        (rect[3] - rect[1]) * 0.8,
        0.42,
        GuiEntityLook::Turned {
            yaw: tourne,
            pitch: 0.0,
        },
    );
    let _ = draw.entity(&GuiEntity::kind(crate::habitants::TYPE_VIVANT), vue);
    allure::montrer_apercu(None);
    true
}

pub fn dessiner(event: &mut ScreenRenderPostEvent<'_>) {
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let mut vue = VUE.lock().unwrap();
    match vue.as_mut() {
        Some(Vue::Radial(radial)) => dessiner_radial(draw, radial, souris),
        Some(Vue::Regard(regard)) => dessiner_regard(draw, regard, souris),
        None => {}
    }
}

fn dessiner_radial(draw: &mut dyn DrawContext, radial: &mut Radial, souris: [f32; 2]) {
    let [largeur, hauteur] = draw.size();
    let centre = [(largeur / 2.0).round(), (hauteur / 2.0).round()];
    let t = (radial.debut.elapsed().as_secs_f32() / 0.16).min(1.0);
    let ouverture = 1.0 - (1.0 - t).powi(3);
    let echelle = 0.75 + 0.25 * ouverture;
    let interieur = 30.0 * echelle;
    let exterieur = 80.0 * echelle;
    let liste = choix(radial);
    radial.survol = pointe(centre, souris, interieur * 0.8).filter(|&i| liste[i].2);
    let ecart_angle = 0.045;
    for (i, (libelle, _, actif)) in liste.iter().enumerate() {
        let vise = if radial.survol == Some(i) { 1.0 } else { 0.0 };
        radial.eclat[i] += (vise - radial.eclat[i]) * 0.3;
        let e = radial.eclat[i];
        let a0 = angle_de(i) - TAU / (2.0 * PARTS as f32) + ecart_angle;
        let a1 = angle_de(i) + TAU / (2.0 * PARTS as f32) - ecart_angle;
        let r2 = exterieur + 7.0 * e;
        anneau(
            draw,
            centre,
            interieur - 1.5,
            r2 + 1.5,
            a0 - 0.012,
            a1 + 0.012,
            fondu(BORD, ouverture),
        );
        let fond = if !actif {
            0xD8CBC0A8
        } else if e > 0.5 {
            0xFFE3D0A4
        } else {
            0xF2EDE1C8
        };
        anneau(draw, centre, interieur, r2, a0, a1, fondu(fond, ouverture));
        if e > 0.05 {
            anneau(
                draw,
                centre,
                r2 - 3.0,
                r2,
                a0,
                a1,
                fondu(ROUGE, ouverture * e),
            );
        }
        let milieu = (interieur + r2) / 2.0 + 2.0;
        let position = [
            centre[0] + milieu * angle_de(i).cos(),
            centre[1] + milieu * angle_de(i).sin(),
        ];
        let couleur = if !actif {
            ENCRE_PALE
        } else if e > 0.5 {
            ENCRE
        } else {
            ENCRE_DOUCE
        };
        if *libelle == "Échanger" {
            libelle_centre(
                draw,
                libelle,
                [position[0], position[1] - 5.0],
                fondu(couleur, ouverture),
            );
            libelle_centre(
                draw,
                "bientôt",
                [position[0], position[1] + 6.0],
                fondu(ENCRE_PALE, ouverture),
            );
        } else {
            libelle_centre(draw, libelle, position, fondu(couleur, ouverture));
        }
    }
    anneau(
        draw,
        centre,
        0.0,
        interieur - 3.0,
        0.0,
        TAU,
        fondu(BORD, ouverture),
    );
    anneau(
        draw,
        centre,
        0.0,
        interieur - 4.5,
        0.0,
        TAU,
        fondu(0xFFEFE5CF, ouverture),
    );
    let cote = (interieur - 6.0) * 1.4;
    let rect = [
        centre[0] - cote / 2.0,
        centre[1] - cote / 2.0,
        centre[0] + cote / 2.0,
        centre[1] + cote / 2.0,
    ];
    if ouverture > 0.6 && !buste(draw, radial.entite, rect, 0.0) {
        libelle_centre(draw, "?", centre, ENCRE_PALE);
    }
    let w = draw.text_width(&radial.nom) + 16.0;
    let etiquette = [
        (centre[0] - w / 2.0).round(),
        (centre[1] + exterieur + 14.0).round(),
        w.round(),
        18.0,
    ];
    charte::encart(draw, etiquette);
    libelle_centre(
        draw,
        &radial.nom,
        [centre[0], etiquette[1] + 9.0],
        fondu(ENCRE, ouverture),
    );
}

fn dessiner_regard(draw: &mut dyn DrawContext, regard: &mut Regard, souris: [f32; 2]) {
    let [largeur, hauteur] = draw.size();
    let t = (regard.debut.elapsed().as_secs_f32() / 0.14).min(1.0);
    let glisse = (1.0 - (1.0 - t).powi(3)) * 8.0 - 8.0;
    let l = 280.0;
    let lignes_nom = crate::couper(&*draw, &regard.nom, l - 96.0).len().max(1) as f32;
    let h = (32.0 + lignes_nom * 10.0 + 4.0 + regard.lignes.len() as f32 * 11.0 + 10.0).max(130.0);
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0 + glisse).round();
    regard.feuille = [x0, y0, l, h];
    charte::feuille(draw, [x0, y0, l, h]);
    draw.text("Observation", [x0 + 10.0, y0 + 9.0], ENCRE, false);
    let fermer = [x0 + l - 22.0, y0 + 5.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    regard.fermer = fermer;
    draw.fill([x0 + 8.0, y0 + 24.0, l - 16.0, 1.0], BORD);
    let portrait = [x0 + 8.0, y0 + 30.0, 70.0, h - 38.0];
    charte::encart(draw, portrait);
    let rect = [
        portrait[0] + 2.0,
        portrait[1] + 2.0,
        portrait[0] + portrait[2] - 2.0,
        portrait[1] + portrait[3] - 2.0,
    ];
    let instant = regard.debut.elapsed().as_secs_f32();
    buste(
        draw,
        regard.entite,
        rect,
        -18.0 + 4.0 * (instant * 0.5).sin(),
    );
    let xt = portrait[0] + portrait[2] + 8.0;
    let mut y = y0 + 32.0;
    for ligne in crate::couper(&*draw, &regard.nom, x0 + l - 10.0 - xt) {
        draw.text(&ligne, [xt, y], ENCRE, false);
        y += 10.0;
    }
    y += 4.0;
    for ligne in &regard.lignes {
        let (cle, valeur) = ligne.split_once(" : ").unwrap_or(("", ligne.as_str()));
        if cle.is_empty() {
            draw.text(valeur, [xt, y], ENCRE_DOUCE, false);
        } else {
            let etiquette = format!("{cle} :");
            draw.text(&etiquette, [xt, y], ENCRE_PALE, false);
            draw.text(
                valeur,
                [xt + draw.text_width(&etiquette) + 4.0, y],
                ENCRE_DOUCE,
                false,
            );
        }
        y += 11.0;
    }
}

fn choisir(vue: &mut Option<Vue>, rang: usize) {
    let Some(Vue::Radial(radial)) = vue.as_ref() else {
        return;
    };
    let Some(&(_, action, actif)) = choix(radial).get(rang) else {
        return;
    };
    if action == "fermer" {
        A_FERMER.store(true, Ordering::Relaxed);
    } else if actif {
        ENVOIS.lock().unwrap().push(ActionRencontre {
            entite: (radial.entite as i32),
            action: action.to_string(),
        });
        A_FERMER.store(true, Ordering::Relaxed);
    }
}

pub fn cliquer_ecran(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let mut vue = VUE.lock().unwrap();
    match vue.as_ref() {
        Some(Vue::Radial(radial)) => {
            if let Some(rang) = radial.survol {
                choisir(&mut vue, rang);
            } else {
                A_FERMER.store(true, Ordering::Relaxed);
            }
        }
        Some(Vue::Regard(regard))
            if dans(regard.fermer, souris) || !dans(regard.feuille, souris) =>
        {
            A_FERMER.store(true, Ordering::Relaxed);
        }
        _ => {}
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let mut vue = VUE.lock().unwrap();
    let cle = event.key.trim_start_matches("key.keyboard.");
    match cle {
        "1" | "2" | "3" | "4" => choisir(&mut vue, cle.parse::<usize>().unwrap_or(1) - 1),
        "escape" | "w" | "a" | "s" | "d" | "z" | "q" | "space" | "up" | "down" | "left"
        | "right" | "e" => {
            A_FERMER.store(true, Ordering::Relaxed);
        }
        _ => {}
    }
    Flow::Cancel
}

pub fn dessiner_liste(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Ok(Some(liste)) = host.client_session().client_tab_list() else {
        return;
    };
    let noms: HashMap<String, (String, bool)> = allure::VUS
        .lock()
        .unwrap()
        .values()
        .map(|vu| (vu.uuid.clone(), (vu.nom.clone(), vu.connu)))
        .collect();
    let moi = host.local_player().map(|j| j.uuid());
    let mut lignes: Vec<(String, bool, i32)> = Vec::new();
    let _ = liste.visit_entries(&mut |entree| {
        let cle = format!("{:032x}", entree.uuid());
        let (nom, connu) = noms
            .get(&cle)
            .cloned()
            .unwrap_or_else(|| ("Inconnu".to_string(), false));
        lignes.push((nom, connu || Some(entree.uuid()) == moi, entree.latency()));
        std::ops::ControlFlow::Continue(())
    });
    lignes.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
    });
    let [largeur, _] = draw.size();
    let par_colonne = 18usize;
    let colonnes = lignes.len().div_ceil(par_colonne).max(1);
    let large = lignes
        .iter()
        .map(|l| draw.text_width(&l.0))
        .fold(90.0_f32, f32::max)
        + 26.0;
    let l = (large * colonnes as f32 + 16.0).min(largeur - 20.0);
    let rangs = lignes.len().min(par_colonne);
    let h = 34.0 + rangs as f32 * 11.0 + 6.0;
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = 10.0;
    charte::feuille(draw, [x0, y0, l, h]);
    let titre = format!("Personnes présentes · {}", lignes.len());
    libelle_centre(draw, &titre, [x0 + l / 2.0, y0 + 13.0], ENCRE);
    draw.fill([x0 + 8.0, y0 + 24.0, l - 16.0, 1.0], BORD);
    for (rang, (nom, connu, latence)) in lignes.iter().enumerate() {
        let colonne = rang / par_colonne;
        let x = x0 + 8.0 + colonne as f32 * large;
        let y = y0 + 30.0 + (rang % par_colonne) as f32 * 11.0;
        draw.text(nom, [x, y], if *connu { ENCRE } else { ENCRE_PALE }, false);
        let barres = match *latence {
            l if l < 0 => 0,
            l if l < 150 => 4,
            l if l < 300 => 3,
            l if l < 600 => 2,
            _ => 1,
        };
        for b in 0..4 {
            let hb = 2.0 + b as f32 * 2.0;
            let couleur = if b < barres { charte::VERT } else { 0x40000000 };
            draw.fill(
                [x + large - 22.0 + b as f32 * 3.0, y + 8.0 - hb, 2.0, hb],
                couleur,
            );
        }
    }
}
