use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, VOILE};
use mod_api::{ClientHost, Flow, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, SettingKey, SettingValue};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

pub const COUP_D_OEIL: &str = "coup_d_oeil";
pub const RAMASSAGE: &str = "ramassage";
pub const TOUCHE: &str = "key.keyboard.v";

pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
enum Action {
    Basculer(&'static str),
    Fermer,
}

#[derive(Default)]
struct Etat {
    ouvert: bool,
    zones: Vec<([f32; 4], Action)>,
}

static ETAT: Mutex<Etat> = Mutex::new(Etat { ouvert: false, zones: Vec::new() });

const LIGNES: [(&str, &str, &str); 2] = [
    (COUP_D_OEIL, "Coup d'œil", "Ce que tu regardes, en haut de l'écran."),
    (RAMASSAGE, "Objets ramassés", "Ce que tu ramasses, en bas à droite."),
];

pub fn ouvert() -> bool {
    ETAT.lock().unwrap().ouvert
}

pub fn marquer(ouvert: bool) {
    ETAT.lock().unwrap().ouvert = ouvert;
}

static CLES: Mutex<Vec<(&'static str, SettingKey)>> = Mutex::new(Vec::new());
static A_BASCULER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

pub fn noter(nom: &'static str, cle: SettingKey) {
    CLES.lock().unwrap().push((nom, cle));
}

pub fn cle(nom: &str) -> Option<SettingKey> {
    CLES.lock().unwrap().iter().find(|(n, _)| *n == nom).map(|(_, c)| *c)
}

pub fn booleen(host: &dyn ClientHost, nom: &str) -> Option<bool> {
    host.setting_bool(cle(nom)?).ok()
}

pub fn actif(host: &dyn ClientHost, cle: &str) -> bool {
    booleen(host, cle).unwrap_or(true)
}

pub fn appliquer(host: &mut dyn ClientHost) {
    let noms = std::mem::take(&mut *A_BASCULER.lock().unwrap());
    for nom in noms {
        let valeur = !actif(&*host, nom);
        if let Some(c) = cle(nom) {
            let _ = host.set_setting(c, SettingValue::Toggle(valeur));
        }
    }
}

fn dans(zone: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= zone[0] && p[0] <= zone[0] + zone[2] && p[1] >= zone[1] && p[1] <= zone[1] + zone[3]
}

pub fn dessiner(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let [largeur, hauteur] = draw.size();
    let mut zones = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], VOILE);
    let texte_max = LIGNES.iter().map(|(_, nom, aide)| draw.text_width(nom).max(draw.text_width(aide))).fold(0.0_f32, f32::max);
    let l = (17.0 + texte_max + 12.0 + 64.0 + 18.0).max(250.0).round();
    let h = 34.0 + LIGNES.len() as f32 * 34.0 + 10.0;
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round();
    charte::feuille(draw, [x0, y0, l, h]);
    let fermer = [x0 + l - 21.0, y0 + 5.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    zones.push((fermer, Action::Fermer));
    draw.text("Réglages d'affichage", [x0 + 14.0, y0 + 12.0], ENCRE, false);
    draw.fill([x0 + 14.0, y0 + 24.0, l - 28.0, 1.0], BORD);
    let mut y = y0 + 32.0;
    for (cle, nom, aide) in LIGNES {
        let on = actif(host, cle);
        charte::encart(draw, [x0 + 10.0, y, l - 20.0, 30.0]);
        draw.fill([x0 + 12.0, y + 2.0, l - 24.0, 26.0], if on { 0x2E4F7A35 } else { 0x2E8E2F25 });
        draw.text(nom, [x0 + 17.0, y + 6.0], ENCRE, false);
        draw.text(aide, [x0 + 17.0, y + 17.0], ENCRE_DOUCE, false);
        let bouton = [x0 + l - 82.0, y + 7.0, 64.0, 16.0];
        charte::bouton(draw, bouton, if on { "Activé" } else { "Désactivé" }, on, dans(bouton, souris));
        zones.push((bouton, Action::Basculer(cle)));
        y += 34.0;
    }
    ETAT.lock().unwrap().zones = zones;
}

pub fn cliquer(host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let action = ETAT.lock().unwrap().zones.iter().rev().find(|(z, _)| dans(*z, souris)).map(|(_, a)| *a);
    match action {
        Some(Action::Fermer) => A_FERMER.store(true, Ordering::Relaxed),
        Some(Action::Basculer(cle)) => {
            let _ = host;
            A_BASCULER.lock().unwrap().push(cle);
        }
        None => {}
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if event.key == TOUCHE {
        A_FERMER.store(true, Ordering::Relaxed);
        return Flow::Cancel;
    }
    Flow::Continue
}
