use crate::coffre::{GAUCHE, HAUT, HAUTEUR_SAC, L, LARGEUR_BLOC, case_sac, fenetre, hauteur};
use crate::theme as t;
use mod_api::{ClientHost, DrawContext, ScreenView};
use sunrise_client::inventory_layout::{self, Layout};

const FOURS: [(&str, &str, &str); 3] = [
    ("minecraft:furnace", "Four", "Cuisson"),
    ("minecraft:blast_furnace", "Haut-fourneau", "Fonte"),
    ("minecraft:smoker", "Fumoir", "Fumage"),
];
const ETABLI: &str = "minecraft:crafting";
const CENTRE: f32 = GAUCHE + LARGEUR_BLOC / 2.0;
const FOUR_X: f32 = CENTRE - 38.0;
const FOUR_Y: f32 = HAUT + 38.0;
const GRILLE_X: f32 = CENTRE - 60.0;
const GRILLE_Y: f32 = HAUT + 30.0;
const RESULTAT_X: f32 = GRILLE_X + 3.0 * 19.0 + 44.0;

fn livre() -> [f32; 2] {
    [GAUCHE + 7.0, HAUT + HAUTEUR_SAC - 25.0]
}

fn sac() -> impl Iterator<Item = (usize, [f32; 2])> {
    (0..36).map(|i| (i, case_sac(i)))
}

fn poser(menu: &str, mut slots: Vec<(usize, [f32; 2])>) {
    slots.extend(sac());
    inventory_layout::set_station(
        menu,
        Some(Layout {
            width: L,
            height: hauteur(3),
            slots,
            preview: [-10000.0, -10000.0, -9990.0, -9990.0],
            preview_size: 1.0,
            book: livre(),
        }),
    );
}

pub fn disposer() {
    for (menu, ..) in FOURS {
        poser(
            menu,
            vec![
                (300, [FOUR_X, FOUR_Y]),
                (301, [FOUR_X, FOUR_Y + 36.0]),
                (302, [FOUR_X + 60.0, FOUR_Y + 18.0]),
            ],
        );
    }
    let mut grille: Vec<(usize, [f32; 2])> = (0..9)
        .map(|k| {
            (
                100 + k,
                [
                    GRILLE_X + (k % 3) as f32 * 19.0,
                    GRILLE_Y + (k / 3) as f32 * 19.0,
                ],
            )
        })
        .collect();
    grille.push((200, [RESULTAT_X, GRILLE_Y + 19.0]));
    poser(ETABLI, grille);
}

pub fn concerne(ecran: &ScreenView<'_>) -> bool {
    ecran.id == "inventory"
        && ecran
            .menu
            .is_some_and(|m| m == ETABLI || FOURS.iter().any(|(f, ..)| *f == m))
}

fn fleche(draw: &mut dyn DrawContext, [x, y]: [f32; 2], teinte: u32) {
    draw.sprite(
        "container/furnace/burn_progress",
        [0.0, 0.0, 24.0, 16.0],
        [x, y, 24.0, 16.0],
        Some(teinte),
    );
}

fn grande_case(draw: &mut dyn DrawContext, [x, y]: [f32; 2]) {
    t::relief(
        draw,
        [x - 5.0, y - 5.0, 26.0, 26.0],
        t::BARRE,
        t::OR_FONCE,
        t::NOIR,
    );
    t::case(draw, [x, y], false);
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext, ecran: &ScreenView<'_>) {
    let Some(menu) = ecran.menu else {
        return;
    };
    let [ox, oy, ..] = ecran.rect;
    let four = FOURS.iter().find(|(f, ..)| *f == menu);
    let (titre, bloc, icone) = match four {
        Some((_, titre, bloc)) => (*titre, *bloc, "eclair"),
        None => ("Établi", "Fabrication", "marteau"),
    };
    fenetre(host, draw, [ox, oy], hauteur(3), icone, titre);
    let gx = ox + GAUCHE;
    let y = oy + HAUT;
    t::encart(draw, [gx, y, LARGEUR_BLOC, HAUTEUR_SAC]);
    t::titre(draw, bloc, [gx + 7.0, y + 6.0, LARGEUR_BLOC - 14.0]);
    if four.is_some() {
        let [x, y] = [ox + FOUR_X, oy + FOUR_Y];
        t::case(draw, [x, y], false);
        t::case(draw, [x, y + 36.0], false);
        draw.sprite(
            "container/furnace/lit_progress",
            [0.0, 0.0, 14.0, 14.0],
            [x, y + 19.0, 14.0, 14.0],
            Some(0xFF3A2A1E),
        );
        fleche(draw, [x + 23.0, y + 17.0], 0xFF3A2A1E);
        grande_case(draw, [x + 60.0, y + 18.0]);
    } else {
        for k in 0..9 {
            t::case(
                draw,
                [
                    ox + GRILLE_X + (k % 3) as f32 * 19.0,
                    oy + GRILLE_Y + (k / 3) as f32 * 19.0,
                ],
                false,
            );
        }
        fleche(
            draw,
            [ox + GRILLE_X + 3.0 * 19.0 + 9.0, oy + GRILLE_Y + 19.0],
            t::OR_FONCE,
        );
        grande_case(draw, [ox + RESULTAT_X, oy + GRILLE_Y + 19.0]);
    }
}
