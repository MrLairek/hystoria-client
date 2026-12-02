use crate::charte::BORD;
use crate::charte::{self, Morceau};
use mod_api::DrawContext;

pub const MAX_CALQUES: usize = 6;
pub const GRIS: u32 = 0xFF9D9D97;
pub const LIMITE_DEVISE: usize = 40;

pub const MOTIFS: &[(&str, &str)] = &[
    ("half_horizontal", "Coupé haut"),
    ("half_horizontal_bottom", "Coupé bas"),
    ("half_vertical", "Parti gauche"),
    ("half_vertical_right", "Parti droit"),
    ("diagonal_left", "Tranché haut"),
    ("diagonal_right", "Taillé haut"),
    ("diagonal_up_left", "Taillé bas"),
    ("diagonal_up_right", "Tranché bas"),
    ("square_top_left", "Canton haut gauche"),
    ("square_top_right", "Canton haut droit"),
    ("square_bottom_left", "Canton bas gauche"),
    ("square_bottom_right", "Canton bas droit"),
    ("stripe_top", "Chef"),
    ("stripe_bottom", "Champagne"),
    ("stripe_left", "Pal gauche"),
    ("stripe_right", "Pal droit"),
    ("stripe_center", "Pal"),
    ("stripe_middle", "Fasce"),
    ("stripe_downright", "Bande"),
    ("stripe_downleft", "Barre"),
    ("small_stripes", "Palé"),
    ("cross", "Sautoir"),
    ("straight_cross", "Croix"),
    ("triangle_bottom", "Pointe"),
    ("triangle_top", "Pointe renversée"),
    ("triangles_bottom", "Champagne denchée"),
    ("triangles_top", "Chef denché"),
    ("rhombus", "Losange"),
    ("circle", "Besant"),
    ("border", "Bordure"),
    ("curly_border", "Bordure engrêlée"),
    ("bricks", "Maçonné"),
    ("flower", "Fleur"),
    ("lion", "Lion"),
    ("dragon", "Dragon"),
    ("aigle", "Aigle"),
    ("loup", "Loup"),
    ("chene", "Chêne"),
    ("croissant", "Croissant"),
    ("etoile", "Étoile"),
    ("flocon", "Flocon"),
    ("pic", "Pic de givre"),
    ("epees", "Épées croisées"),
    ("couronne", "Couronne"),
    ("tour", "Tour"),
];

const MEUBLES: [&str; 12] = [
    "lion",
    "dragon",
    "aigle",
    "loup",
    "chene",
    "croissant",
    "etoile",
    "flocon",
    "pic",
    "epees",
    "couronne",
    "tour",
];

pub const COULEURS: [(&str, u32); 16] = [
    ("Blanc", 0xFFF9FFFE),
    ("Orange", 0xFFF9801D),
    ("Magenta", 0xFFC74EBD),
    ("Bleu clair", 0xFF3AB3DA),
    ("Jaune", 0xFFFED83D),
    ("Vert clair", 0xFF80C71F),
    ("Rose", 0xFFF38BAA),
    ("Gris", 0xFF474F52),
    ("Gris clair", 0xFF9D9D97),
    ("Cyan", 0xFF169C9C),
    ("Violet", 0xFF8932B8),
    ("Bleu", 0xFF3C44AA),
    ("Marron", 0xFF835432),
    ("Vert", 0xFF5E7C16),
    ("Rouge", 0xFFB02E26),
    ("Noir", 0xFF1D1D21),
];

pub fn motif_valide(id: &str) -> bool {
    MOTIFS.iter().any(|m| m.0 == id)
}

pub fn nom_motif(id: &str) -> &'static str {
    MOTIFS.iter().find(|m| m.0 == id).map_or("?", |m| m.1)
}

pub fn couleur(teinte: u8) -> u32 {
    COULEURS.get(teinte as usize).map_or(0xFF000000, |c| c.1)
}

pub fn encoder(calques: &[(String, u8)]) -> String {
    calques
        .iter()
        .map(|(m, t)| format!("{m}.{t}"))
        .collect::<Vec<_>>()
        .join(";")
}









fn texture_motif(motif: &str) -> String {
    let espace = if MEUBLES.contains(&motif) {
        "hystoria"
    } else {
        "minecraft"
    };
    format!("{espace}:entity/banner/{motif}")
}

fn couche(motif: &str, x: i32, y: i32, k: i32, teinte: u32) -> Morceau {
    Morceau {
        texture: texture_motif(motif),
        zone: [x as f32, y as f32, (12 * k) as f32, (22 * k) as f32],
        uv: [1.0, 1.0],
        src: [20, 40],
        tex: [64, 64],
        teinte,
    }
}

pub fn dessiner(
    draw: &mut dyn DrawContext,
    fond: u32,
    calques: &[(String, u8)],
    [x, y]: [f32; 2],
    k: i32,
) {
    let (x, y) = (x.round() as i32, y.round() as i32);
    let fond = if fond == 0 { GRIS } else { fond };
    draw.fill(
        [
            (x - 1) as f32,
            (y - 1) as f32,
            (12 * k + 2) as f32,
            (22 * k + 2) as f32,
        ],
        BORD,
    );
    let mut ordres = vec![couche("base", x, y, k, fond)];
    ordres.extend(
        calques
            .iter()
            .filter(|(m, _)| motif_valide(m))
            .map(|(m, t)| couche(m, x, y, k, couleur(*t))),
    );
    charte::peindre(draw, &ordres);
}

fn lire_code(code: &str) -> Vec<(String, u32)> {
    let mut calques = Vec::new();
    for (i, part) in code.split('|').enumerate() {
        let (motif, hex) = if i == 0 {
            ("base", part)
        } else {
            match part.split_once('.') {
                Some(p) => p,
                None => continue,
            }
        };
        if motif.is_empty()
            || motif.len() > 24
            || !motif.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        {
            continue;
        }
        if let Ok(couleur) = u32::from_str_radix(hex, 16) {
            calques.push((motif.to_string(), couleur & 0xFFFFFF));
        }
        if calques.len() >= 7 {
            break;
        }
    }
    calques
}

pub fn ecu_au_pseudo(
    draw: &mut dyn mod_api::BlockEntityDrawContext,
    code: &str,
    attache: [f64; 3],
    largeur: f32,
) {
    let calques = lire_code(code);
    if calques.is_empty() {
        return;
    }
    let (haut, gauche, avant) = {
        let vue = draw.view();
        (vue.camera_up(), vue.camera_left(), vue.camera_forward())
    };
    let o = [
        attache[0] as f32,
        attache[1] as f32 + 0.5,
        attache[2] as f32,
    ];
    let k = 0.025;
    let rect = |x: f32, y: f32, w: f32, h: f32, n: f32| {
        let point = |gx: f32, gy: f32| {
            [0, 1, 2].map(|i| o[i] - gauche[i] * gx * k - haut[i] * gy * k - avant[i] * n * 0.002)
        };
        [
            point(x, y),
            point(x, y + h),
            point(x + w, y + h),
            point(x + w, y),
        ]
    };
    let (x, y) = (-largeur / 2.0 - 9.0, -1.5);
    let lumiere = draw.light();
    draw.set_light(0xF0F0);
    let uv = [0.25, 0.25, 5.25, 10.25];
    draw.quad(
        "minecraft:entity/banner/base",
        rect(x - 0.5, y - 0.5, 7.0, 12.0, 0.0),
        uv,
        0x5A4630,
    );
    for (n, (motif, couleur)) in calques.iter().enumerate() {
        draw.quad(
            &texture_motif(motif),
            rect(x, y, 6.0, 11.0, n as f32 + 1.0),
            uv,
            *couleur,
        );
    }
    draw.set_light(lumiere);
}
