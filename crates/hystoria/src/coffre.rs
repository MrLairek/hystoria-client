use crate::theme as t;
use mod_api::{ClientHost, DrawContext, ScreenView};
use sunrise_client::inventory_layout::{self, Layout};

pub const L: f32 = 394.0;
const BARRE: f32 = 24.0;
const BAS: f32 = 18.0;
pub const HAUT: f32 = 33.0;
pub const LARGEUR_BLOC: f32 = 185.0;
pub const GAUCHE: f32 = 8.0;
const DROITE: f32 = GAUCHE + LARGEUR_BLOC + 8.0;

fn hauteur_conteneur(rangs: usize) -> f32 {
    24.0 + rangs as f32 * 19.0 + 6.0
}

pub const HAUTEUR_SAC: f32 = 24.0 + 3.0 * 19.0 + 16.0 + 19.0 + 6.0;

pub fn hauteur(rangs: usize) -> f32 {
    HAUT + hauteur_conteneur(rangs).max(HAUTEUR_SAC) + 8.0 + BAS
}

fn case_conteneur(k: usize) -> [f32; 2] {
    [
        GAUCHE + 8.0 + (k % 9) as f32 * 19.0,
        HAUT + 19.0 + (k / 9) as f32 * 19.0,
    ]
}

pub fn case_sac(i: usize) -> [f32; 2] {
    if i < 9 {
        [
            DROITE + 8.0 + i as f32 * 19.0,
            HAUT + 19.0 + 3.0 * 19.0 + 16.0,
        ]
    } else {
        let r = (i - 9) / 9;
        let c = (i - 9) % 9;
        [
            DROITE + 8.0 + c as f32 * 19.0,
            HAUT + 19.0 + r as f32 * 19.0,
        ]
    }
}

pub fn disposer() {
    for rangs in 1..=6 {
        let mut slots: Vec<(usize, [f32; 2])> = (0..rangs * 9)
            .map(|k| (300 + k, case_conteneur(k)))
            .collect();
        slots.extend((0..36).map(|i| (i, case_sac(i))));
        inventory_layout::set_chest(
            rangs,
            Some(Layout {
                width: L,
                height: hauteur(rangs),
                slots,
                preview: [-10000.0, -10000.0, -9990.0, -9990.0],
                preview_size: 1.0,
                book: [-10000.0, -10000.0],
            }),
        );
    }
}

pub fn concerne(ecran: &ScreenView<'_>) -> bool {
    let conteneur = ecran.slots.saturating_sub(36);
    ecran.id == "inventory" && conteneur.is_multiple_of(9) && (2..=6).contains(&(conteneur / 9))
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext, ecran: &ScreenView<'_>) {
    let rangs = (ecran.slots - 36) / 9;
    let [ox, oy, ..] = ecran.rect;
    let titre = match rangs {
        6 => "Grand coffre",
        3 => "Coffre",
        _ => "Rangement",
    };
    fenetre(host, draw, [ox, oy], hauteur(rangs), "sac", titre);
    let gx = ox + GAUCHE;
    let y = oy + HAUT;
    t::encart(draw, [gx, y, LARGEUR_BLOC, hauteur_conteneur(rangs)]);
    t::titre(draw, "Contenu", [gx + 7.0, y + 6.0, LARGEUR_BLOC - 14.0]);
    for k in 0..rangs * 9 {
        let [cx, cy] = case_conteneur(k);
        t::case(draw, [ox + cx, oy + cy], false);
    }
}

pub fn fenetre(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    [ox, oy]: [f32; 2],
    h: f32,
    icone: &str,
    titre: &str,
) {
    t::echelle(host, draw);
    t::panneau(draw, [ox, oy, L, h]);
    draw.fill([ox + 1.0, oy + 1.0, L - 2.0, BARRE - 1.0], t::BARRE);
    draw.fill([ox, oy + BARRE, L, 1.0], t::NOIR);
    t::relief(
        draw,
        [ox + 8.0, oy + 5.0, 14.0, 14.0],
        t::ROUGE_FONCE,
        t::ROUGE,
        0xFF5A1D17,
    );
    t::icone(draw, icone, [ox + 11.0, oy + 8.0], 8.0, 255);
    let w = t::texte(draw, "HYSTORIA", [ox + 28.0, oy + 7.0], 10, true, t::OR);
    let x = ox + 28.0 + w + 6.0;
    draw.fill([x + 1.0, oy + 10.0, 2.0, 4.0], t::ETEINT);
    draw.fill([x, oy + 11.0, 4.0, 2.0], t::ETEINT);
    t::texte(draw, titre, [x + 10.0, oy + 8.0], 9, false, t::TEXTE);

    let y = oy + HAUT;
    let dx = ox + DROITE;
    t::encart(draw, [dx, y, LARGEUR_BLOC, HAUTEUR_SAC]);
    t::titre(draw, "Inventaire", [dx + 7.0, y + 6.0, LARGEUR_BLOC - 14.0]);
    let choisie = host
        .local_player()
        .and_then(|j| j.selected_slot(host))
        .unwrap_or(99);
    for i in 0..36 {
        let [cx, cy] = case_sac(i);
        t::case(draw, [ox + cx, oy + cy], i == choisie);
    }
    t::texte(
        draw,
        "CEINTURE",
        [dx + 7.0, y + 19.0 + 3.0 * 19.0 + 5.0],
        7,
        true,
        t::OR,
    );

    let by = oy + h - BAS;
    draw.fill([ox + 1.0, by, L - 2.0, BAS - 1.0], t::BARRE);
    draw.fill([ox, by - 1.0, L, 1.0], t::NOIR);
    let mut bx = ox + 8.0;
    for (touche, texte) in [("E", "Fermer"), ("Maj", "Transférer"), ("Échap", "Fermer")] {
        bx += t::touche(draw, [bx, by + 3.0], touche) + 5.0;
        bx += t::texte(draw, texte, [bx, by + 5.0], 6, false, t::DOUX) + 12.0;
    }
}
