use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE, SURVOL, VERT, VOILE};
use crate::{Pnj, couper, dans, logique};
use mod_api::{
    ClientHost, Flow, IPayloadContext, Identifier, PlayerRef, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ServerHost, Text, ToClient,
    ToServer, 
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
    if id.contains(':') { id.to_string() } else { format!("minecraft:{id}") }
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

pub fn recevoir_contenu(valeur: ContenuBoutique, _: &mut dyn IPayloadContext) -> Result<(), String> {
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
    let [largeur, hauteur] = draw.size();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], VOILE);
    let l = (largeur - 16.0).min(360.0).round();
    let h = (hauteur - 16.0).min(280.0).round();
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round();
    charte::feuille(draw, [x0, y0, l, h]);
    draw.text(&boutique.nom, [x0 + 10.0, y0 + 10.0], ENCRE, false);
    let decalage = draw.text_width(&boutique.nom) + 10.0;
    draw.text("Boutique", [x0 + 10.0 + decalage, y0 + 10.0], ENCRE_PALE, false);
    let fermer = [x0 + l - 22.0, y0 + 5.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    zones.push((fermer, Action::Fermer));
    let mut xo = x0 + 10.0 + decalage + draw.text_width("Boutique") + 14.0;
    for (rachat, nom) in [(false, "Acheter"), (true, "Vendre")] {
        let nombre = boutique.offres.iter().filter(|offre| offre.rachat == rachat).count();
        let texte = format!("{nom} · {nombre}");
        let zone = [xo, y0 + 6.0, draw.text_width(&texte) + 20.0, 16.0];
        charte::bouton(draw, zone, &texte, boutique.rachat == rachat, dans(zone, souris));
        zones.push((zone, Action::Onglet(rachat)));
        xo += zone[2] + 4.0;
    }
    draw.fill([x0 + 8.0, y0 + 27.0, l - 16.0, 1.0], BORD);

    let liste = [x0 + 6.0, y0 + 33.0, l - 12.0, h - 55.0];
    let rachat = boutique.rachat;
    let visibles: Vec<(usize, Offre)> = boutique
        .offres
        .iter()
        .enumerate()
        .filter(|(_, offre)| offre.rachat == rachat)
        .map(|(numero, offre)| (numero, offre.clone()))
        .collect();
    charte::encart(draw, liste);
    let pas = 24.0;
    let places = ((liste[3] - 6.0) / pas).max(1.0) as usize;
    boutique.defilement = boutique.defilement.min(visibles.len().saturating_sub(places));
    if visibles.is_empty() {
        let vide = if rachat { "Ce marchand n'achète rien." } else { "Rien à vendre pour le moment." };
        draw.text(vide, [liste[0] + 8.0, liste[1] + 8.0], ENCRE_PALE, false);
    }
    for (rang, (numero, offre)) in visibles.iter().skip(boutique.defilement).take(places).enumerate() {
        let numero = *numero;
        let y = liste[1] + 3.0 + rang as f32 * pas;
        let ligne = [liste[0] + 3.0, y, liste[2] - 6.0, pas - 2.0];
        if dans(ligne, souris) {
            draw.fill(ligne, SURVOL);
        }
        icone(host, draw, &offre.objet, [ligne[0] + 3.0, y + 3.0]);
        let libelle = if offre.libelle.trim().is_empty() { lisible(&complet(&offre.objet)) } else { offre.libelle.clone() };
        let texte = format!("{} × {libelle}", offre.nombre.max(1));
        let bouton = [ligne[0] + ligne[2] - 58.0, y + 3.0, 56.0, 16.0];
        let prix = format!("{}", offre.prix);
        let largeur_prix = draw.text_width(&prix);
        let x_prix = bouton[0] - 8.0 - 18.0 - largeur_prix;
        let place_texte = x_prix - (ligne[0] + 24.0) - 8.0;
        let texte = couper(&*draw, &texte, place_texte).into_iter().next().unwrap_or_default();
        let possede = boutique.possedes.get(numero).copied().unwrap_or(0);
        let assez = if offre.rachat { possede >= offre.nombre.max(1) } else { possede >= offre.prix };
        draw.text(&texte, [ligne[0] + 24.0, y + 7.0], if offre.rachat && !assez { ENCRE_PALE } else { ENCRE }, false);
        let couleur_prix = if offre.rachat { VERT } else if assez { ENCRE_DOUCE } else { ROUGE };
        draw.text(&prix, [x_prix, y + 7.0], couleur_prix, false);
        icone(host, draw, &offre.prix_objet, [x_prix + largeur_prix + 2.0, y + 3.0]);
        let verbe = if offre.rachat { "Vendre" } else { "Acheter" };
        if assez {
            charte::bouton(draw, bouton, verbe, false, dans(bouton, souris));
        } else {
            charte::bouton(draw, bouton, verbe, true, false);
        }
        zones.push((bouton, if assez { Action::Acheter(numero) } else { Action::Rien }));
    }
    let couleur = if boutique.message == "Marché conclu." { VERT } else { ROUGE };
    draw.text(&boutique.message, [x0 + 10.0, y0 + h - 16.0], couleur, false);
    let pied = "Échap pour fermer";
    let w = draw.text_width(pied);
    draw.text(pied, [x0 + l - 10.0 - w, y0 + h - 16.0], ENCRE_PALE, false);
    boutique.zones = zones;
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
            boutique.achats.push(AchatBoutique { pnj, numero: (numero as i32) });
        }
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
