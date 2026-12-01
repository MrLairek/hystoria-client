use crate::theme as t;
use crate::{Pnj, dans, logique};
use mod_api::{
    ClientHost, Flow, IPayloadContext, Identifier, PlayerRef, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    ServerHost, Text, ToClient, ToServer,
};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Offre {
    pub objet: String,
    pub nombre: u32,
    pub prix_objet: String,
    pub prix: u32,
    pub libelle: String,
    pub rachat: bool,
}

impl Default for Offre {
    fn default() -> Self {
        Offre {
            objet: "minecraft:bread".to_string(),
            nombre: 1,
            prix_objet: "minecraft:emerald".to_string(),
            prix: 1,
            libelle: String::new(),
            rachat: false,
        }
    }
}

#[derive(mod_api::Wire, Clone)]
pub struct ContenuBoutique {
    pub pnj: String,
    pub nom: String,
    pub offres: Vec<String>,
    pub possedes: Vec<i32>,
    pub message: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct AchatBoutique {
    pub pnj: String,
    pub numero: i32,
}

pub static VERS_CLIENT: OnceLock<ToClient<ContenuBoutique>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<AchatBoutique>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

pub fn complet(id: &str) -> String {
    let id = id.trim();
    if id.contains(':') {
        id.to_string()
    } else {
        format!("minecraft:{id}")
    }
}


pub fn recevoir_achat(_: AchatBoutique, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

pub fn lisible(id: &str) -> String {
    let nom = id.rsplit(':').next().unwrap_or(id).replace('_', " ");
    let mut lettres = nom.chars();
    match lettres.next() {
        Some(premiere) => premiere.to_uppercase().collect::<String>() + lettres.as_str(),
        None => String::new(),
    }
}

#[derive(Clone, Debug)]
enum Action {
    Onglet(bool),
    Acheter(usize),
    Choisir(usize),
    Fermer,
    Rien,
}

#[derive(Default)]
struct Boutique {
    ouvert: bool,
    pnj: String,
    nom: String,
    offres: Vec<Offre>,
    possedes: Vec<u32>,
    message: String,
    zones: Vec<([f32; 4], Action)>,
    defilement: usize,
    achats: Vec<AchatBoutique>,
    rachat: bool,
    choisi: usize,
}

static BOUTIQUE: LazyLock<Mutex<Boutique>> = LazyLock::new(|| Mutex::new(Boutique::default()));

pub fn ouvert() -> bool {
    BOUTIQUE.lock().unwrap().ouvert
}

pub fn marquer(ouvert: bool) {
    BOUTIQUE.lock().unwrap().ouvert = ouvert;
}

pub fn achats() -> Vec<AchatBoutique> {
    std::mem::take(&mut BOUTIQUE.lock().unwrap().achats)
}

pub fn recevoir_contenu(
    valeur: ContenuBoutique,
    _: &mut dyn IPayloadContext,
) -> Result<(), String> {
    let mut boutique = BOUTIQUE.lock().unwrap();
    if boutique.pnj != valeur.pnj {
        boutique.defilement = 0;
        boutique.rachat = false;
    }
    boutique.pnj = valeur.pnj;
    boutique.nom = valeur.nom;
    boutique.offres = serde_json::from_str(&crate::recoller(&valeur.offres)).unwrap_or_default();
    boutique.possedes = valeur.possedes.iter().map(|v| (*v).max(0) as u32).collect();
    boutique.message = valeur.message;
    if !boutique.ouvert {
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn icone(host: &dyn ClientHost, draw: &mut dyn mod_api::DrawContext, id: &str, position: [f32; 2]) {
    if let Ok(identifiant) = Identifier::parse(&complet(id))
        && let Some(cle) = host.item_key(&identifiant)
    {
        draw.item(cle, position, 16.0);
    }
}

pub fn dessiner(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let mut boutique = BOUTIQUE.lock().unwrap();
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    t::echelle(host, &*draw);
    let [largeur, hauteur] = draw.size();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], 0x8C060A0D);
    let l = 300.0;
    let h = 200.0;
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round().max(8.0);
    t::panneau(draw, [x0, y0, l, h]);
    draw.fill([x0 + 1.0, y0 + 1.0, l - 2.0, 21.0], t::BARRE);
    draw.fill([x0, y0 + 22.0, l, 1.0], t::NOIR);
    t::icone(draw, "emeraude", [x0 + 7.0, y0 + 6.0], 11.0, 255);
    let nom = t::court(&*draw, &boutique.nom, 10, true, 110.0);
    let wn = t::texte(draw, &nom, [x0 + 22.0, y0 + 7.0], 10, true, t::OR);
    let mut xo = x0 + 22.0 + wn + 8.0;
    for (rachat, libelle) in [(false, "Acheter"), (true, "Vendre")] {
        let r = [
            xo,
            y0 + 5.0,
            t::largeur(&*draw, libelle, 7, false) + 12.0,
            13.0,
        ];
        let actif = boutique.rachat == rachat;
        if actif {
            t::relief(draw, r, t::OR, t::OR_CLAIR, t::OR_FONCE);
        } else {
            t::cadre(
                draw,
                r,
                if t::dans(r, souris) {
                    t::ACTIF
                } else {
                    t::FOND
                },
                t::LIGNE,
            );
        }
        t::texte_centre(
            draw,
            libelle,
            r,
            7,
            actif,
            if actif { t::FOND } else { t::CLAIR },
        );
        zones.push((r, Action::Onglet(rachat)));
        xo += r[2] + 3.0;
    }
    let bourse = boutique
        .offres
        .iter()
        .enumerate()
        .filter(|(_, o)| !o.rachat && complet(&o.prix_objet) == "minecraft:emerald")
        .filter_map(|(i, _)| boutique.possedes.get(i).copied())
        .max();
    let fermer = [x0 + l - 18.0, y0 + 4.0, 14.0, 14.0];
    t::bouton(draw, fermer, "x", t::Style::Brun, t::dans(fermer, souris));
    zones.push((fermer, Action::Fermer));
    if let Some(b) = bourse {
        let s = b.to_string();
        let w = t::largeur(&*draw, &s, 8, false);
        t::texte(
            draw,
            &s,
            [fermer[0] - 6.0 - w, y0 + 7.0],
            8,
            false,
            t::EMERAUDE,
        );
        t::icone(draw, "emeraude", [fermer[0] - 17.0 - w, y0 + 6.0], 9.0, 255);
        t::texte_droite(
            draw,
            "Ta bourse",
            [fermer[0] - 20.0 - w, y0 + 8.0],
            6,
            false,
            t::DOUX,
        );
    }

    let rachat = boutique.rachat;
    let visibles: Vec<(usize, Offre)> = boutique
        .offres
        .iter()
        .enumerate()
        .filter(|(_, o)| o.rachat == rachat)
        .map(|(n, o)| (n, o.clone()))
        .collect();
    if !visibles.iter().any(|(n, _)| *n == boutique.choisi) {
        boutique.choisi = visibles.first().map_or(usize::MAX, |(n, _)| *n);
    }
    let liste = [x0 + 6.0, y0 + 28.0, 166.0, h - 46.0];
    let pas = 26.0;
    let places = ((liste[3] + 2.0) / pas).max(1.0) as usize;
    boutique.defilement = boutique
        .defilement
        .min(visibles.len().saturating_sub(places));
    if visibles.is_empty() {
        let vide = if rachat {
            "Ce marchand n'achète rien."
        } else {
            "Rien à vendre pour le moment."
        };
        t::texte(
            draw,
            vide,
            [liste[0] + 4.0, liste[1] + 6.0],
            7,
            false,
            t::DOUX,
        );
    }
    for (rang, (numero, offre)) in visibles
        .iter()
        .skip(boutique.defilement)
        .take(places)
        .enumerate()
    {
        let r = [liste[0], liste[1] + rang as f32 * pas, liste[2], pas - 2.0];
        let choisi = *numero == boutique.choisi;
        t::cadre(
            draw,
            r,
            if choisi { t::ACTIF } else { t::FOND },
            if choisi { t::OR } else { t::LIGNE },
        );
        t::case(draw, [r[0] + 4.0, r[1] + 4.0], false);
        icone(host, draw, &offre.objet, [r[0] + 4.0, r[1] + 4.0]);
        let prix = offre.prix.to_string();
        let wp = t::largeur(&*draw, &prix, 8, false);
        t::texte(
            draw,
            &prix,
            [r[0] + r[2] - 6.0 - wp, r[1] + 8.0],
            8,
            false,
            t::EMERAUDE,
        );
        icone(
            host,
            draw,
            &offre.prix_objet,
            [r[0] + r[2] - 24.0 - wp, r[1] + 4.0],
        );
        let texte = format!("{} × {}", offre.nombre.max(1), libelle(offre));
        t::texte_court(
            draw,
            &texte,
            [r[0] + 26.0, r[1] + 8.0],
            7,
            false,
            if choisi { t::OR_CLAIR } else { t::TEXTE },
            r[2] - 56.0 - wp,
        );
        zones.push((r, Action::Choisir(*numero)));
    }

    let d = [x0 + 178.0, y0 + 28.0, 116.0, h - 46.0];
    t::encart(draw, d);
    if let Some((numero, offre)) = visibles.iter().find(|(n, _)| *n == boutique.choisi) {
        let fond = [d[0] + 34.0, d[1] + 8.0, 48.0, 48.0];
        draw.fill(fond, 0xFF1D1713);
        draw.fill([fond[0] + 8.0, fond[1] + 8.0, 32.0, 32.0], 0xFF2A2018);
        if let Ok(id) = Identifier::parse(&complet(&offre.objet))
            && let Some(cle) = host.item_key(&id)
        {
            draw.item(cle, [fond[0] + 8.0, fond[1] + 8.0], 32.0);
        }
        let mut y = d[1] + 62.0;
        for l2 in t::couper(&*draw, &libelle(offre), 10, true, d[2] - 10.0)
            .iter()
            .take(2)
        {
            t::texte_centre(draw, l2, [d[0], y, d[2], 10.0], 10, true, t::TEXTE);
            y += 12.0;
        }
        t::texte_centre(
            draw,
            &format!("Quantité : {}", offre.nombre.max(1)),
            [d[0], y + 2.0, d[2], 7.0],
            7,
            false,
            t::DOUX,
        );
        let possede = boutique.possedes.get(*numero).copied().unwrap_or(0);
        let assez = if offre.rachat {
            possede >= offre.nombre.max(1)
        } else {
            possede >= offre.prix
        };
        let info = if offre.rachat {
            format!("Tu en as {possede}")
        } else {
            format!("Prix : {}", offre.prix)
        };
        t::texte_centre(
            draw,
            &info,
            [d[0], y + 12.0, d[2], 7.0],
            7,
            false,
            if assez { t::DOUX } else { t::BRAISE },
        );
        let b = [d[0] + 6.0, d[1] + d[3] - 22.0, d[2] - 12.0, 16.0];
        let verbe = if offre.rachat { "Vendre" } else { "Acheter" };
        if assez {
            t::bouton(draw, b, verbe, t::Style::Or, t::dans(b, souris));
            zones.push((b, Action::Acheter(*numero)));
        } else {
            t::relief(draw, b, 0xFF3A2F26, 0xFF4A3A2E, 0xFF241B15);
            t::texte_centre(draw, verbe, b, 7, false, t::SOMBRE);
        }
    }
    let couleur = if boutique.message == "Marché conclu." {
        t::VERT
    } else {
        t::BRAISE
    };
    t::texte_court(
        draw,
        &boutique.message,
        [x0 + 8.0, y0 + h - 13.0],
        7,
        false,
        couleur,
        200.0,
    );
    t::texte_droite(
        draw,
        "Échap pour fermer",
        [x0 + l - 8.0, y0 + h - 12.0],
        6,
        false,
        t::PALE,
    );
    boutique.zones = zones;
}

fn libelle(offre: &Offre) -> String {
    if offre.libelle.trim().is_empty() {
        lisible(&complet(&offre.objet))
    } else {
        offre.libelle.clone()
    }
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let mut boutique = BOUTIQUE.lock().unwrap();
    let souris = event.screen.mouse;
    let action = boutique
        .zones
        .iter()
        .rev()
        .find(|(zone, _)| dans(*zone, souris))
        .map_or(Action::Rien, |(_, action)| action.clone());
    match action {
        Action::Acheter(numero) => {
            let pnj = boutique.pnj.clone();
            boutique.achats.push(AchatBoutique {
                pnj,
                numero: (numero as i32),
            });
        }
        Action::Choisir(numero) => boutique.choisi = numero,
        Action::Onglet(rachat) => {
            boutique.rachat = rachat;
            boutique.defilement = 0;
        }
        Action::Fermer => A_FERMER.store(true, Ordering::Relaxed),
        Action::Rien => {}
    }
    Flow::Cancel
}

pub fn molette(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let mut boutique = BOUTIQUE.lock().unwrap();
    if event.scroll[1] > 0.0 {
        boutique.defilement = boutique.defilement.saturating_sub(1);
    } else if event.scroll[1] < 0.0 {
        boutique.defilement += 1;
    }
    Flow::Cancel
}

pub fn touche(_: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    Flow::Continue
}
