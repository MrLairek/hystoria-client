use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE};
use crate::dans;
use mod_api::{
    ClientHost, DrawContext, Flow, IPayloadContext, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ToClient, ToServer,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(mod_api::Wire, Clone)]
pub struct Piece {
    pub forme: i32,
    pub nom: String,
    pub objet: String,
    pub besoin: i32,
}

#[derive(mod_api::Wire, Clone)]
pub struct OuvrirChoix {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub metal: String,
    pub mesures: i32,
    pub actuelle: i32,
    pub pieces: Vec<Piece>,
}

#[derive(mod_api::Wire, Clone)]
pub struct ChoixPiece {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub forme: i32,
}

pub static VERS_CLIENT: OnceLock<ToClient<OuvrirChoix>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<ChoixPiece>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

struct Vue {
    choix: OuvrirChoix,
    debut: Instant,
    zones: Vec<([f32; 4], i32)>,
    fermer: [f32; 4],
    feuille: [f32; 4],
}

static VUE: Mutex<Option<Vue>> = Mutex::new(None);
static ENVOIS: Mutex<Vec<ChoixPiece>> = Mutex::new(Vec::new());

pub fn ouvert() -> bool {
    VUE.lock().unwrap().is_some()
}

pub fn fermer() {
    *VUE.lock().unwrap() = None;
}

pub fn envois() -> Vec<ChoixPiece> {
    std::mem::take(&mut *ENVOIS.lock().unwrap())
}

pub fn recevoir(valeur: OuvrirChoix, _: &mut dyn IPayloadContext) -> Result<(), String> {
    *VUE.lock().unwrap() = Some(Vue {
        choix: valeur,
        debut: Instant::now(),
        zones: Vec::new(),
        fermer: [0.0; 4],
        feuille: [0.0; 4],
    });
    A_OUVRIR.store(true, Ordering::Relaxed);
    Ok(())
}


pub fn recevoir_choix(_: ChoixPiece, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext, souris: [f32; 2]) {
    let mut vue = VUE.lock().unwrap();
    let Some(vue) = vue.as_mut() else {
        return;
    };
    let [largeur, hauteur] = draw.size();
    let colonnes = 4usize;
    let lignes = vue.choix.pieces.len().div_ceil(colonnes).max(1);
    let case = [74.0, 54.0];
    let l = 16.0 + colonnes as f32 * (case[0] + 4.0) - 4.0;
    let h = 54.0 + lignes as f32 * (case[1] + 4.0);
    let t = (vue.debut.elapsed().as_secs_f32() / 0.14).min(1.0);
    let glisse = (1.0 - (1.0 - t).powi(3)) * 8.0 - 8.0;
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0 + glisse).round();
    vue.feuille = [x0, y0, l, h];
    charte::feuille(draw, vue.feuille);
    draw.text("Quelle pièce forger ?", [x0 + 10.0, y0 + 9.0], ENCRE, false);
    let fermer = [x0 + l - 22.0, y0 + 5.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    vue.fermer = fermer;
    let sous = format!(
        "{} · {} mesure{} sur l'enclume",
        vue.choix.metal,
        vue.choix.mesures,
        if vue.choix.mesures > 1 { "s" } else { "" }
    );
    draw.text(&sous, [x0 + 10.0, y0 + 22.0], ENCRE_PALE, false);
    draw.fill([x0 + 8.0, y0 + 34.0, l - 16.0, 1.0], BORD);
    vue.zones.clear();
    for (i, p) in vue.choix.pieces.iter().enumerate() {
        let (c, r) = (i % colonnes, i / colonnes);
        let zone = [
            x0 + 8.0 + c as f32 * (case[0] + 4.0),
            y0 + 42.0 + r as f32 * (case[1] + 4.0),
            case[0],
            case[1],
        ];
        let survol = dans(zone, souris);
        let choisie = p.forme == vue.choix.actuelle;
        charte::encart(draw, zone);
        if survol || choisie {
            draw.fill(
                [zone[0] + 2.0, zone[1] + 2.0, zone[2] - 4.0, zone[3] - 4.0],
                if choisie { 0x40E2552C } else { 0x26FFFFFF },
            );
        }
        if let Some(cle) = mod_api::Identifier::parse(&p.objet)
            .ok()
            .and_then(|id| host.item_key(&id))
        {
            draw.item(cle, [zone[0] + (zone[2] - 16.0) / 2.0, zone[1] + 5.0], 16.0);
        }
        let nom = crate::couper(&*draw, &p.nom, zone[2] - 6.0)
            .into_iter()
            .next()
            .unwrap_or_default();
        let w = draw.text_width(&nom);
        draw.text(
            &nom,
            [(zone[0] + (zone[2] - w) / 2.0).round(), zone[1] + 25.0],
            if survol { ENCRE } else { ENCRE_DOUCE },
            false,
        );
        let besoin = format!("{} mesure{}", p.besoin, if p.besoin > 1 { "s" } else { "" });
        let w = draw.text_width(&besoin);
        let couleur = if p.besoin > vue.choix.mesures {
            ROUGE
        } else {
            ENCRE_PALE
        };
        draw.text(
            &besoin,
            [(zone[0] + (zone[2] - w) / 2.0).round(), zone[1] + 37.0],
            couleur,
            false,
        );
        vue.zones.push((zone, p.forme));
    }
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let vue = VUE.lock().unwrap();
    let Some(vue) = vue.as_ref() else {
        return Flow::Continue;
    };
    if dans(vue.fermer, souris) || !dans(vue.feuille, souris) {
        A_FERMER.store(true, Ordering::Relaxed);
    } else if let Some((_, forme)) = vue.zones.iter().find(|(z, _)| dans(*z, souris)) {
        ENVOIS.lock().unwrap().push(ChoixPiece {
            x: vue.choix.x,
            y: vue.choix.y,
            z: vue.choix.z,
            forme: *forme,
        });
        A_FERMER.store(true, Ordering::Relaxed);
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if matches!(
        event.key.trim_start_matches("key.keyboard."),
        "escape" | "e"
    ) {
        A_FERMER.store(true, Ordering::Relaxed);
    }
    Flow::Cancel
}
