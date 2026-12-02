use crate::fiche::{BOUCLIER, CY, H, L, PERSO, RESULTAT, armure, artisanat, sac};
use crate::theme as t;
use mod_api::{ClientHost, DrawContext, GuiEntity, GuiEntityLook, GuiEntityView};
use mod_curios::{Skin, SkinCell};

const RANGS: usize = 5;
const PAS: f32 = 19.0;
const LARGEUR: f32 = 14.0 + 2.0 * PAS + 4.0;
const X: f32 = -LARGEUR - 4.0;
const Y: f32 = CY;
const BOUTON: [f32; 2] = [PERSO[2] - 13.0, PERSO[1] + 2.0];

struct Parure;

pub fn installer() {
    mod_curios::set_skin(Box::new(Parure));
}

fn ecran(host: &dyn ClientHost, draw: &mut dyn DrawContext, souris: [f32; 2], [ox, oy]: [f32; 2]) {
    crate::fiche::dessiner_inventaire(host, draw, [ox, oy, L, H], souris);
    if host.local_player().is_some() {
        let [x0, y0, x1, y1] = PERSO;
        sunrise_client::player_preview::set_drawing(true);
        let _ = draw.entity(
            &GuiEntity::kind(crate::habitants::TYPE_VIVANT),
            GuiEntityView::new(
                [ox + x0, oy + y0, ox + x1, oy + y1],
                36.0,
                0.0625,
                GuiEntityLook::At(souris),
            ),
        );
        sunrise_client::player_preview::set_drawing(false);
    }
}

impl Skin for Parure {
    fn size(&self) -> [f32; 2] {
        [L, H]
    }
    fn inventory(&self, i: usize) -> [f32; 2] {
        sac(i)
    }
    fn armour(&self, k: usize) -> [f32; 2] {
        armure(3 - k.min(3))
    }
    fn off_hand(&self) -> [f32; 2] {
        BOUCLIER
    }
    fn grid(&self, g: usize) -> [f32; 2] {
        artisanat(g)
    }
    fn result(&self) -> [f32; 2] {
        RESULTAT
    }
    fn cell(&self, k: usize) -> [f32; 2] {
        [
            X + 9.0 + (k / RANGS) as f32 * PAS,
            Y + 25.0 + (k % RANGS) as f32 * PAS,
        ]
    }
    fn open_shown(&self) -> bool {
        crate::fiche::onglet() == 0
    }
    fn open_button(&self) -> [f32; 2] {
        BOUTON
    }
    fn back_button(&self) -> [f32; 2] {
        BOUTON
    }
    fn draw(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        origine: [f32; 2],
        souris: [f32; 2],
        cases: &[SkinCell],
    ) {
        ecran(host, draw, souris, origine);
        let [ox, oy] = origine;
        let rangs = cases.len().clamp(1, RANGS);
        let h = 24.0 + rangs as f32 * PAS + 8.0;
        let x = ox + X;
        let y = oy + Y;
        t::panneau(draw, [x, y, LARGEUR, h]);
        draw.fill([x + 1.0, y + 1.0, LARGEUR - 2.0, 17.0], t::BARRE);
        draw.fill([x, y + 18.0, LARGEUR, 1.0], t::NOIR);
        t::texte_centre(draw, "PARURE", [x, y + 5.0, LARGEUR, 8.0], 7, true, t::OR);
        for case in cases {
            let [cx, cy] = case.position;
            let p = [ox + cx, oy + cy];
            t::case(draw, p, false);
            if let Some(icone) = &case.icon {
                draw.sprite(
                    icone,
                    [0.0, 0.0, 16.0, 16.0],
                    [p[0], p[1], 16.0, 16.0],
                    Some(0x90C8B490),
                );
            }
        }
    }
    fn draw_button(&self, draw: &mut dyn DrawContext, r: [f32; 4], survol: bool, retour: bool) {
        let [x, y, l, h] = r;
        t::relief(
            draw,
            [x - 1.0, y - 1.0, l + 2.0, h + 2.0],
            if survol || retour {
                t::OR_FONCE
            } else {
                t::BARRE
            },
            t::OR,
            t::NOIR,
        );
        let encre = if survol || retour { t::NOIR } else { t::OR };
        draw.fill([x + 3.0, y + 2.0, 4.0, 1.0], encre);
        draw.fill([x + 2.0, y + 3.0, 1.0, 4.0], encre);
        draw.fill([x + 7.0, y + 3.0, 1.0, 4.0], encre);
        draw.fill([x + 3.0, y + 7.0, 4.0, 1.0], encre);
        draw.fill([x + 4.0, y + 1.0, 2.0, 1.0], t::OR_CLAIR);
    }
}
