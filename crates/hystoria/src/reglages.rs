use mod_api::{
    ClientHost, Flow, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenRenderPostEvent, SettingKey, SettingValue,
};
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

static ETAT: Mutex<Etat> = Mutex::new(Etat {
    ouvert: false,
    zones: Vec::new(),
});

const LIGNES: [(&str, &str, &str); 2] = [
    (
        COUP_D_OEIL,
        "Coup d'œil",
        "Ce que tu regardes, en haut de l'écran.",
    ),
    (
        RAMASSAGE,
        "Objets ramassés",
        "Ce que tu ramasses, en bas à droite.",
    ),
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
    CLES.lock()
        .unwrap()
        .iter()
        .find(|(n, _)| *n == nom)
        .map(|(_, c)| *c)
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
    use crate::theme::{self as t, Style};
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    t::echelle(host, draw);
    let [largeur, hauteur] = draw.size();
    let mut zones = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], 0x90000000);
    let l = 300.0;
    let h = 24.0 + 10.0 + LIGNES.len() as f32 * 40.0 + 4.0 + 18.0;
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round();
    t::panneau(draw, [x0, y0, l, h]);
    draw.fill([x0 + 1.0, y0 + 1.0, l - 2.0, 23.0], t::BARRE);
    draw.fill([x0, y0 + 24.0, l, 1.0], t::NOIR);
    t::relief(
        draw,
        [x0 + 8.0, y0 + 5.0, 14.0, 14.0],
        t::ROUGE_FONCE,
        t::ROUGE,
        0xFF5A1D17,
    );
    t::icone(draw, "loupe", [x0 + 11.0, y0 + 8.0], 8.0, 255);
    let w = t::texte(draw, "HYSTORIA", [x0 + 28.0, y0 + 7.0], 10, true, t::OR);
    let x = x0 + 28.0 + w + 6.0;
    draw.fill([x + 1.0, y0 + 10.0, 2.0, 4.0], t::ETEINT);
    draw.fill([x, y0 + 11.0, 4.0, 2.0], t::ETEINT);
    t::texte(draw, "Réglages", [x + 10.0, y0 + 8.0], 9, false, t::TEXTE);
    let fermer = [x0 + l - 22.0, y0 + 4.0, 16.0, 16.0];
    let survol = dans(fermer, souris);
    t::relief(
        draw,
        fermer,
        if survol { 0xFF4A3A2E } else { t::RELIEF },
        0xFF5A4636,
        0xFF241B15,
    );
    for i in 0..6 {
        let i = i as f32;
        draw.fill(
            [fermer[0] + 5.0 + i, fermer[1] + 5.0 + i, 1.0, 1.0],
            t::TEXTE,
        );
        draw.fill(
            [fermer[0] + 10.0 - i, fermer[1] + 5.0 + i, 1.0, 1.0],
            t::TEXTE,
        );
    }
    zones.push((fermer, Action::Fermer));
    let mut y = y0 + 34.0;
    for (cle, nom, aide) in LIGNES {
        let on = actif(host, cle);
        t::encart(draw, [x0 + 8.0, y, l - 16.0, 34.0]);
        draw.fill(
            [x0 + 9.0, y + 1.0, 2.0, 32.0],
            if on { t::VERT } else { t::ETEINT },
        );
        t::texte(draw, nom, [x0 + 17.0, y + 7.0], 8, true, t::OR_CLAIR);
        t::texte(draw, aide, [x0 + 17.0, y + 20.0], 7, false, t::DOUX);
        let bouton = [x0 + l - 86.0, y + 8.0, 70.0, 18.0];
        t::bouton(
            draw,
            bouton,
            if on { "Activé" } else { "Désactivé" },
            if on { Style::Or } else { Style::Brun },
            dans(bouton, souris),
        );
        zones.push((bouton, Action::Basculer(cle)));
        y += 40.0;
    }
    let by = y0 + h - 18.0;
    draw.fill([x0 + 1.0, by, l - 2.0, 17.0], t::BARRE);
    draw.fill([x0, by - 1.0, l, 1.0], t::NOIR);
    let mut bx = x0 + 8.0;
    for (k, texte) in [("N", "Fermer"), ("Échap", "Fermer")] {
        bx += t::touche(draw, [bx, by + 3.0], k) + 5.0;
        bx += t::texte(draw, texte, [bx, by + 5.0], 6, false, t::DOUX) + 12.0;
    }
    ETAT.lock().unwrap().zones = zones;
}

pub fn cliquer(host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let action = ETAT
        .lock()
        .unwrap()
        .zones
        .iter()
        .rev()
        .find(|(z, _)| dans(*z, souris))
        .map(|(_, a)| *a);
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
