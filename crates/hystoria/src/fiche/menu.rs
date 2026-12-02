use super::*;
use crate::theme::{self as t, Style};
use std::sync::atomic::AtomicBool;

pub static CARTE: AtomicBool = AtomicBool::new(false);
static FERMER: AtomicBool = AtomicBool::new(false);
static VU: Mutex<Option<Instant>> = Mutex::new(None);
static BULLE: Mutex<Option<(&'static str, [f32; 2])>> = Mutex::new(None);
static DEFILEMENTS: Mutex<Vec<([f32; 4], u8)>> = Mutex::new(Vec::new());

pub(crate) const L: f32 = 430.0;
pub(crate) const H: f32 = 264.0;
const CX: f32 = 34.0;
pub(crate) const CY: f32 = 29.0;
const IX: f32 = 25.0;
const ONGLETS: [(&str, &str); 7] = [
    ("sac", "Inventaire"),
    ("tete", "Personnage"),
    ("marteau", "Métier"),
    ("bouclier", "Clan"),
    ("couronne", "Royaume"),
    ("parchemin", "Quêtes"),
    ("carte", "Carte"),
];

pub(crate) fn armure(i: usize) -> [f32; 2] {
    [CX + IX + 8.0, CY + 62.0 + i as f32 * 19.0]
}

pub(crate) fn artisanat(g: usize) -> [f32; 2] {
    [
        CX + IX + 162.0 + (g % 2) as f32 * 19.0,
        CY + 16.0 + (g / 2) as f32 * 19.0,
    ]
}

pub(crate) fn sac(i: usize) -> [f32; 2] {
    if i < 9 {
        [CX + IX + 162.0 + i as f32 * 19.0, CY + 151.0]
    } else {
        let r = (i - 9) / 9;
        let c = (i - 9) % 9;
        [
            CX + IX + 162.0 + c as f32 * 19.0,
            CY + 78.0 + r as f32 * 19.0,
        ]
    }
}

pub(crate) const BOUCLIER: [f32; 2] = [CX + IX + 122.0, CY + 136.0];
pub(crate) const RESULTAT: [f32; 2] = [CX + IX + 231.0, CY + 21.0];
const LIVRE: [f32; 2] = [CX + IX + 267.0, CY + 18.0];
pub(crate) const PERSO: [f32; 4] = [CX + IX + 39.0, CY + 44.0, CX + IX + 107.0, CY + 154.0];
const PORTRAIT: [f32; 4] = [CX + 8.0, CY + 8.0, CX + 68.0, CY + 104.0];

pub fn disposer(_: bool) {
    disposer_onglet(0);
}

pub fn disposer_onglet(onglet: u8) {
    let loin = [-10000.0, -10000.0];
    let mut slots: Vec<(usize, [f32; 2])> = Vec::new();
    let visible = onglet == 0;
    for i in 0..36 {
        slots.push((i, if visible { sac(i) } else { loin }));
    }
    for i in 0..4 {
        slots.push((500 + i, if visible { armure(i) } else { loin }));
    }
    slots.push((504, if visible { BOUCLIER } else { loin }));
    for g in 0..4 {
        slots.push((100 + g, if visible { artisanat(g) } else { loin }));
    }
    slots.push((200, if visible { RESULTAT } else { loin }));
    let (preview, taille) = match onglet {
        0 => (PERSO, 36.0),
        1 => (PORTRAIT, 31.0),
        _ => ([-10000.0, -10000.0, -9990.0, -9990.0], 1.0),
    };
    sunrise_client::inventory_layout::set(Some(sunrise_client::inventory_layout::Layout {
        width: L,
        height: H,
        slots,
        preview,
        preview_size: taille,
        book: if visible { LIVRE } else { loin },
    }));
}

fn zone(zones: &mut Vec<([f32; 4], Action)>, r: [f32; 4], a: Action) {
    zones.push((r, a));
}

fn defilable(r: [f32; 4], genre: u8) {
    DEFILEMENTS.lock().unwrap().push((r, genre));
}

pub fn dessiner_inventaire(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    rect: [f32; 4],
    souris: [f32; 2],
) {
    t::echelle(host, draw);
    let mut fiche = FICHE.lock().unwrap();
    {
        let mut vu = VU.lock().unwrap();
        if vu.is_none_or(|i| i.elapsed().as_millis() > 500) {
            fiche.envois.push(DemandeFiche {
                cle: String::new(),
                note: String::new(),
            });
            if fiche.focus == Some(Champ::Note) {
                sauver_note(&mut fiche);
            }
            fiche.focus = None;
            fiche.confirmation = None;
            fiche.invitation = false;
            if fiche.onglet != 0 {
                changer_onglet(&mut fiche, 0);
            }
        }
        *vu = Some(Instant::now());
    }
    DEFILEMENTS.lock().unwrap().clear();
    fiche.image = fiche.image.wrapping_add(1);
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    let [ox, oy, ..] = rect;
    let bulle = cadre_menu(host, &fiche, draw, &mut zones, [ox, oy], souris);
    let c = [ox + CX, oy + CY];
    if fiche.recu {
        match fiche.onglet {
            0 => inventaire(host, &fiche, draw, [c[0] + IX, c[1]]),
            1 => personnage(&mut fiche, draw, &mut zones, c, souris),
            2 => metier(&fiche, draw, c),
            3 => clan(&mut fiche, draw, &mut zones, c, souris),
            4 => royaume(&mut fiche, draw, &mut zones, c, souris),
            5 => quetes(&mut fiche, draw, &mut zones, c, souris),
            _ => {}
        }
    } else {
        t::texte(
            draw,
            "Ouverture de la fiche…",
            [c[0] + 8.0, c[1] + 8.0],
            8,
            false,
            t::DOUX,
        );
    }
    *BULLE.lock().unwrap() = bulle;
    fiche.zones = zones;
}

pub fn dessiner_bulle(draw: &mut dyn DrawContext) {
    if let Some((nom, [x, y])) = BULLE.lock().unwrap().take() {
        let w = t::largeur(&*draw, nom, 7, false) + 10.0;
        t::cadre(draw, [x, y, w, 14.0], t::FOND, t::OR_FONCE);
        t::texte(draw, nom, [x + 5.0, y + 4.0], 7, false, t::OR_CLAIR);
    }
}

fn cadre_menu(
    host: &dyn ClientHost,
    fiche: &Fiche,
    draw: &mut dyn DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [ox, oy]: [f32; 2],
    souris: [f32; 2],
) -> Option<(&'static str, [f32; 2])> {
    t::panneau(draw, [ox, oy, L, H]);
    draw.fill([ox + 1.0, oy + 1.0, L - 2.0, 19.0], t::BARRE);
    draw.fill([ox, oy + 20.0, L, 1.0], t::NOIR);
    t::relief(
        draw,
        [ox + 6.0, oy + 3.0, 14.0, 14.0],
        t::ROUGE_FONCE,
        t::ROUGE,
        0xFF5A1D17,
    );
    t::icone(draw, "bouclier", [ox + 9.0, oy + 6.0], 8.0, 255);
    let w = t::texte(draw, "HYSTORIA", [ox + 25.0, oy + 6.0], 9, true, t::OR);
    let x = ox + 25.0 + w + 6.0;
    draw.fill([x + 1.0, oy + 8.0, 2.0, 4.0], t::ETEINT);
    draw.fill([x, oy + 9.0, 4.0, 2.0], t::ETEINT);
    let titre = ONGLETS[fiche.onglet.min(6) as usize].1;
    t::texte(draw, titre, [x + 10.0, oy + 7.0], 8, false, t::TEXTE);
    let fermer = [ox + L - 18.0, oy + 3.0, 14.0, 14.0];
    let survol = t::dans(fermer, souris);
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
            [fermer[0] + 4.0 + i, fermer[1] + 4.0 + i, 1.0, 1.0],
            t::TEXTE,
        );
        draw.fill(
            [fermer[0] + 9.0 - i, fermer[1] + 4.0 + i, 1.0, 1.0],
            t::TEXTE,
        );
    }
    zone(zones, fermer, Action::Fermer);
    if fiche.recu {
        let nom = format!("{} {}", fiche.donnees.prenom, fiche.donnees.nom);
        t::texte_droite(draw, &nom, [fermer[0] - 8.0, oy + 7.0], 7, false, t::DOUX);
    }

    draw.fill([ox + 1.0, oy + 21.0, 25.0, H - 36.0], t::BARRE);
    draw.fill([ox + 26.0, oy + 21.0, 1.0, H - 36.0], t::NOIR);
    let mut bulle = None;
    for (i, (icone, nom)) in ONGLETS.iter().enumerate() {
        let r = [ox + 1.0, oy + 24.0 + i as f32 * 24.0, 25.0, 22.0];
        let actif = fiche.onglet as usize == i;
        let survol = t::dans(r, souris);
        if actif {
            draw.fill(r, t::ACTIF);
            draw.fill([r[0], r[1], 2.0, r[3]], t::OR);
        } else if survol {
            draw.fill(r, 0xFF1F1813);
        }
        t::icone(
            draw,
            icone,
            [r[0] + 7.5, r[1] + 6.0],
            10.0,
            if actif || survol { 255 } else { 204 },
        );
        if survol {
            bulle = Some((*nom, [r[0] + r[2] + 3.0, r[1] + 4.0]));
        }
        let action = if i == 6 {
            Action::Carte
        } else {
            Action::Onglet(i as u8)
        };
        zone(zones, r, action);
    }

    let yb = oy + H - 14.0;
    draw.fill([ox + 1.0, yb, L - 2.0, 13.0], t::BARRE);
    draw.fill([ox, yb - 1.0, L, 1.0], t::NOIR);
    let mut x = ox + 6.0;
    for (k, texte) in [
        ("E", "Fermer"),
        ("Tab", "Onglet suivant"),
        ("Échap", "Fermer"),
    ] {
        x += t::touche(draw, [x, yb + 1.0], k) + 3.0;
        x += t::texte(draw, texte, [x, yb + 3.0], 6, false, t::PALE) + 8.0;
    }
    t::texte_droite(
        draw,
        "Hystoria · royaume médiéval",
        [ox + L - 6.0, yb + 3.0],
        6,
        false,
        t::PALE,
    );
    let _ = host;
    bulle
}

fn inventaire(
    host: &dyn ClientHost,
    fiche: &Fiche,
    draw: &mut dyn DrawContext,
    [cx, cy]: [f32; 2],
) {
    let d = &fiche.donnees;
    let ox = cx - CX - IX;
    let oy = cy - CY;
    t::encart(draw, [cx, cy, 146.0, 212.0]);
    t::cadre(draw, [cx + 7.0, cy + 7.0, 24.0, 24.0], t::FOND, t::OR_FONCE);
    t::texte_centre(
        draw,
        "NIV.",
        [cx + 7.0, cy + 9.0, 24.0, 6.0],
        6,
        false,
        t::DOUX,
    );
    let niveau = d
        .metier
        .as_ref()
        .map_or("–".to_string(), |m| m.niveau.to_string());
    t::texte_centre(
        draw,
        &niveau,
        [cx + 7.0, cy + 16.0, 24.0, 12.0],
        11,
        true,
        t::OR,
    );
    let nom = format!("{} {}", d.prenom, d.nom);
    let nom = t::court(&*draw, &nom, 12, true, 104.0);
    t::texte(draw, &nom, [cx + 37.0, cy + 8.0], 12, true, t::TEXTE);
    let sous = match &d.metier {
        Some(m) => format!(
            "{} · {} {}",
            d.peuple,
            m.nom,
            metiers::RANGS[m.rang as usize].to_lowercase()
        ),
        None => d.peuple.clone(),
    };
    let sous = t::court(&*draw, &sous, 7, false, 104.0);
    t::texte(draw, &sous, [cx + 37.0, cy + 23.0], 7, false, t::DOUX);
    draw.fill([cx + 7.0, cy + 40.0, 132.0, 1.0], t::LIGNE);
    draw.fill([cx + 7.0, cy + 158.0, 132.0, 1.0], t::LIGNE);
    for i in 0..4 {
        let [x, y] = armure(i);
        t::case(draw, [ox + x, oy + y], false);
    }
    let [x0, y0, x1, y1] = PERSO;
    let [x0, y0, x1, y1] = [ox + x0, oy + y0, ox + x1, oy + y1];
    draw.fill([x0, y0, x1 - x0, y1 - y0], 0xFF161210);
    draw.fill(
        [x0 + 8.0, y0 + 16.0, x1 - x0 - 16.0, y1 - y0 - 24.0],
        0xFF1D1713,
    );
    draw.fill(
        [x0 + 16.0, y0 + 32.0, x1 - x0 - 32.0, y1 - y0 - 44.0],
        0xFF241C16,
    );
    t::case(draw, [ox + BOUCLIER[0], oy + BOUCLIER[1]], false);

    let vivant = host
        .local_player()
        .map(|j| mod_api::LivingRef::new(j.entity()));
    let attribut = |nom: &str| {
        vivant
            .and_then(|v| v.attribute_value(host, nom))
            .unwrap_or(0.0)
    };
    let armure = attribut("minecraft:armor");
    let vitesse = attribut("minecraft:movement_speed") / 0.1 * 100.0;
    let leger = crate::energie::leger();
    let lignes = [
        (
            "plastron",
            "Armure",
            format!("{}", (armure * 10.0).round() / 10.0),
            t::TEXTE,
        ),
        (
            "epee",
            "Vitesse de marche",
            format!("{} %", vitesse.round() as i32),
            if vitesse < 99.5 { t::BRAISE } else { t::TEXTE },
        ),
        (
            "eclair",
            "Course et saut",
            if leger { "possibles" } else { "impossibles" }.to_string(),
            if leger { t::VERT } else { t::BRAISE },
        ),
    ];
    for (i, (icone, nom, valeur, couleur)) in lignes.iter().enumerate() {
        let y = cy + 166.0 + i as f32 * 14.0;
        t::icone(draw, icone, [cx + 7.0, y], 8.0, 255);
        t::texte(draw, nom, [cx + 19.0, y + 1.0], 7, false, t::DOUX);
        t::texte_droite(draw, valeur, [cx + 139.0, y + 1.0], 7, true, *couleur);
        if i < 2 {
            draw.fill([cx + 7.0, y + 11.0, 132.0, 1.0], t::LIGNE);
        }
    }

    let bx = cx + 154.0;
    t::encart(draw, [bx, cy, 184.0, 53.0]);
    t::texte(draw, "ARTISANAT", [bx + 7.0, cy + 5.0], 7, true, t::OR);
    for g in 0..4 {
        let [x, y] = artisanat(g);
        t::case(draw, [ox + x, oy + y], false);
    }
    let fx = cx + 204.0;
    let fy = cy + 29.0;
    draw.fill([fx, fy + 2.0, 11.0, 2.0], t::DOUX);
    draw.fill([fx + 10.0, fy, 2.0, 6.0], t::DOUX);
    draw.fill([fx + 12.0, fy + 1.0, 2.0, 4.0], t::DOUX);
    draw.fill([fx + 14.0, fy + 2.0, 2.0, 2.0], t::DOUX);
    t::case_taille(
        draw,
        [ox + RESULTAT[0], oy + RESULTAT[1]],
        26.0,
        false,
        t::OR_FONCE,
    );
    let livre = [cx + 264.0, cy + 15.0, 68.0, 24.0];
    t::relief(draw, livre, t::RELIEF, 0xFF5A4636, 0xFF241B15);
    t::texte(
        draw,
        "Recettes",
        [livre[0] + 26.0, livre[1] + 8.0],
        7,
        false,
        t::TEXTE,
    );

    t::encart(draw, [bx, cy + 60.0, 184.0, 116.0]);
    t::texte(draw, "INVENTAIRE", [bx + 7.0, cy + 66.0], 7, true, t::OR);
    let choisie = host
        .local_player()
        .and_then(|j| j.selected_slot(host))
        .unwrap_or(99);
    for i in 0..36 {
        let [x, y] = sac(i);
        t::case(draw, [ox + x, oy + y], i == choisie);
    }
    t::texte(draw, "CEINTURE", [bx + 7.0, cy + 139.0], 7, true, t::OR);
    t::texte_droite(
        draw,
        "1 à 9 pour choisir",
        [bx + 177.0, cy + 140.0],
        6,
        false,
        t::SOMBRE,
    );

    let ey = cy + 183.0;
    t::encart(draw, [bx, ey, 184.0, 29.0]);
    t::texte(draw, "EFFETS", [bx + 7.0, ey + 5.0], 7, true, t::OR);
    let mut effets = Vec::new();
    if let Some(v) = vivant {
        let _ = v.visit_effects(host, &mut |e| {
            effets.push(e);
            std::ops::ControlFlow::Continue(())
        });
    }
    if effets.is_empty() {
        t::texte(
            draw,
            "Aucun effet",
            [bx + 7.0, ey + 16.0],
            6,
            false,
            t::DOUX,
        );
    }
    for (i, e) in effets.iter().take(2).enumerate() {
        let x = bx + 7.0 + i as f32 * 86.0;
        let chemin = nom_effet(host, e.id);
        let duree = if e.duration < 0 {
            "∞".to_string()
        } else {
            let s = e.duration / 20;
            format!("{}:{:02}", s / 60, s % 60)
        };
        let nom = mod_api::Text::translate(format!("effect.minecraft.{chemin}"), Vec::new());
        t::texte_riche(draw, &nom, [x, ey + 16.0], 6, false, t::TEXTE);
        t::texte_droite(draw, &duree, [x + 82.0, ey + 16.0], 6, false, t::DOUX);
    }
}

const EFFETS: [&str; 39] = [
    "speed",
    "slowness",
    "haste",
    "mining_fatigue",
    "strength",
    "instant_health",
    "instant_damage",
    "jump_boost",
    "nausea",
    "regeneration",
    "resistance",
    "fire_resistance",
    "water_breathing",
    "invisibility",
    "blindness",
    "night_vision",
    "hunger",
    "weakness",
    "poison",
    "wither",
    "health_boost",
    "absorption",
    "saturation",
    "glowing",
    "levitation",
    "luck",
    "unluck",
    "slow_falling",
    "conduit_power",
    "dolphins_grace",
    "bad_omen",
    "hero_of_the_village",
    "darkness",
    "trial_omen",
    "raid_omen",
    "wind_charged",
    "weaving",
    "oozing",
    "infested",
];

static NOMS_EFFETS: Mutex<Vec<(mod_api::EffectKey, &'static str)>> = Mutex::new(Vec::new());

fn nom_effet(host: &dyn ClientHost, cle: mod_api::EffectKey) -> &'static str {
    let mut noms = NOMS_EFFETS.lock().unwrap();
    if noms.is_empty() {
        for n in EFFETS {
            if let Some(k) = host.effect_key(&format!("minecraft:{n}")) {
                noms.push((k, n));
            }
        }
    }
    noms.iter()
        .find(|(k, _)| *k == cle)
        .map_or("luck", |(_, n)| *n)
}

fn petite_ligne(draw: &mut dyn DrawContext, a: &str, b: &str, [x, y, l]: [f32; 3], couleur: u32) {
    let wb = t::largeur(&*draw, b, 7, true).min(l * 0.6);
    t::texte_court(draw, a, [x, y + 2.0], 7, false, t::DOUX, l - wb - 4.0);
    t::texte_droite_court(draw, b, [x + l, y + 2.0], 7, true, couleur, l * 0.6);
    draw.fill([x, y + 11.0, l, 1.0], t::LIGNE);
}

fn part_metier(m: &InfoMetier) -> f32 {
    if m.fin > m.debut {
        m.xp.saturating_sub(m.debut) as f32 / (m.fin - m.debut) as f32
    } else {
        1.0
    }
}

include!("menu_onglets.rs");

pub fn cliquer_inventaire(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let touche = {
        let fiche = FICHE.lock().unwrap();
        fiche.zones.iter().any(|(r, _)| t::dans(*r, souris))
    };
    if !touche {
        let mut fiche = FICHE.lock().unwrap();
        if fiche.focus == Some(Champ::Note) {
            sauver_note(&mut fiche);
        }
        fiche.focus = None;
        fiche.confirmation = None;
        return if fiche.onglet == 0 {
            Flow::Continue
        } else if t::dans(event.screen.rect, souris) {
            Flow::Cancel
        } else {
            Flow::Continue
        };
    }
    let fermer = {
        let fiche = FICHE.lock().unwrap();
        fiche
            .zones
            .iter()
            .rev()
            .find(|(r, _)| t::dans(*r, souris))
            .is_some_and(|(_, a)| matches!(a, Action::Fermer))
    };
    if fermer {
        let mut fiche = FICHE.lock().unwrap();
        if !quitter_blason(&mut fiche, 7) {
            return Flow::Cancel;
        }
        if fiche.focus == Some(Champ::Note) {
            sauver_note(&mut fiche);
        }
        fiche.focus = None;
        FERMER.store(true, Ordering::Relaxed);
        return Flow::Cancel;
    }
    cliquer(event)
}

pub fn cliquer_parure(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let action = {
        let fiche = FICHE.lock().unwrap();
        fiche
            .zones
            .iter()
            .rev()
            .find(|(r, _)| t::dans(*r, souris))
            .map(|(_, a)| a.clone())
    };
    match action {
        Some(Action::Onglet(o)) => {
            let mut fiche = FICHE.lock().unwrap();
            if o != 0 && quitter_blason(&mut fiche, o) {
                changer_onglet(&mut fiche, o);
            }
            mod_curios::back();
            Flow::Cancel
        }
        Some(Action::Fermer) => {
            FERMER.store(true, Ordering::Relaxed);
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

pub fn molette_inventaire(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let haut = event.scroll[1] > 0.0;
    let genre = DEFILEMENTS
        .lock()
        .unwrap()
        .iter()
        .find(|(r, _)| t::dans(*r, souris))
        .map(|(_, g)| *g);
    let Some(genre) = genre else {
        return Flow::Continue;
    };
    let mut fiche = FICHE.lock().unwrap();
    let champ: &mut usize = match genre {
        0 => &mut fiche.defilement,
        1 => &mut fiche.defilement_histoire,
        2 => &mut fiche.defile_motifs,
        3 => &mut fiche.page,
        _ => &mut fiche.defile_quetes,
    };
    *champ = if haut {
        champ.saturating_sub(1)
    } else {
        *champ + 1
    };
    Flow::Cancel
}

pub fn touche_inventaire(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let focus = FICHE.lock().unwrap().focus.is_some();
    if focus {
        return touche(event);
    }
    if event.key == "key.keyboard.tab" {
        let mut fiche = FICHE.lock().unwrap();
        let suivant = (fiche.onglet + 1) % 6;
        changer_onglet(&mut fiche, suivant);
        return Flow::Cancel;
    }
    Flow::Continue
}

pub fn caractere_inventaire(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    if FICHE.lock().unwrap().focus.is_none() {
        return Flow::Continue;
    }
    caractere(event)
}

pub fn tick_inventaire(host: &mut dyn ClientHost) {
    if FERMER.swap(false, Ordering::Relaxed) {
        host.close_screen();
    }
    if CARTE.swap(false, Ordering::Relaxed) {
        host.close_screen();
        crate::carte::ouvrir(&*host);
    }
}

static DERNIERE_DEMANDE: Mutex<Option<Instant>> = Mutex::new(None);

pub fn dessiner_suivi(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if host.mod_screen().is_some() || host.observed_screen_id().is_some_and(|e| e.id != "playing") {
        return;
    }
    {
        let mut d = DERNIERE_DEMANDE.lock().unwrap();
        if d.is_none_or(|i| i.elapsed().as_secs() >= 10) {
            crate::journal::demander();
            *d = Some(Instant::now());
        }
    }
    let suivie = FICHE.lock().unwrap().suivie.clone();
    let entrees = crate::journal::entrees();
    let Some(e) = entrees
        .iter()
        .find(|e| e.id == suivie && !e.finie)
        .or_else(|| entrees.iter().find(|e| !e.finie && suivie.is_empty()))
    else {
        return;
    };
    t::echelle(host, &*draw);
    let [largeur, _] = draw.size();
    let l = 130.0;
    let x = largeur - l - 10.0;
    let y = 10.0;
    let titre = t::couper(&*draw, &e.titre, 7, true, l - 24.0);
    let objectifs: Vec<_> = e.objectifs.iter().take(4).collect();
    let h = 10.0 + titre.len().min(2) as f32 * 9.0 + objectifs.len() as f32 * 10.0 + 6.0;
    draw.fill([x, y, l, h], t::NOIR);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, h - 2.0], 0xB8120C08);
    t::icone(draw, "parchemin", [x + 6.0, y + 6.0], 9.0, 255);
    let mut yy = y + 6.0;
    for ligne in titre.iter().take(2) {
        t::texte(draw, ligne, [x + 19.0, yy + 1.0], 7, true, t::OR);
        yy += 9.0;
    }
    yy += 3.0;
    for (objectif, fait, total) in objectifs {
        let fini = fait >= total;
        let compte = format!("{fait}/{total}");
        let wc = t::largeur(&*draw, &compte, 6, false);
        let texte = if fini {
            format!("✓ {objectif}")
        } else {
            objectif.clone()
        };
        t::texte_court(
            draw,
            &texte,
            [x + 6.0, yy],
            6,
            false,
            if fini { t::DOUX } else { t::TEXTE },
            l - 18.0 - wc,
        );
        t::texte_droite(
            draw,
            &compte,
            [x + l - 6.0, yy],
            6,
            false,
            if fini { t::VERT } else { t::OR },
        );
        yy += 10.0;
    }
}
