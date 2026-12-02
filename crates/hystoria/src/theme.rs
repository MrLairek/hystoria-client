use mod_api::{ClientHost, DrawContext, Identifier, Text};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

pub const FOND: u32 = 0xFF1B1512;
pub const BARRE: u32 = 0xFF140F0C;
pub const NOIR: u32 = 0xFF070504;
pub const RELIEF: u32 = 0xFF3B2F26;
pub const OMBRE: u32 = 0xFF0F0B09;
pub const ENCART: u32 = 0xFF120E0B;
pub const BORD: u32 = 0xFF2E241D;
pub const CASE: u32 = 0xFF0F0B09;
pub const LIGNE: u32 = 0xFF241C17;
pub const ACTIF: u32 = 0xFF2E241D;
pub const TEXTE: u32 = 0xFFF3ECE3;
pub const CLAIR: u32 = 0xFFD8CCBD;
pub const DOUX: u32 = 0xFFA59A8E;
pub const PALE: u32 = 0xFF8A7D70;
pub const SOMBRE: u32 = 0xFF6B5D50;
pub const ETEINT: u32 = 0xFF5A4636;
pub const OR: u32 = 0xFFE8B44C;
pub const OR_CLAIR: u32 = 0xFFF5D45A;
pub const OR_FONCE: u32 = 0xFFA8741C;
pub const VERT: u32 = 0xFF6FCF6A;
pub const VERT_FONCE: u32 = 0xFF1F8A44;
pub const EMERAUDE: u32 = 0xFF6FE08A;
pub const ROUGE: u32 = 0xFFC63D22;
pub const ROUGE_FONCE: u32 = 0xFF8E2F25;
pub const BRAISE: u32 = 0xFFE2552C;
pub const BLEU: u32 = 0xFF4B8FD6;
pub const ENCRE_PARCHEMIN: u32 = 0xFF3A2618;

static ECHELLE: AtomicU32 = AtomicU32::new(3);

pub fn echelle(host: &dyn ClientHost, draw: &dyn DrawContext) {
    if let Some([largeur, _]) = host.window_size() {
        let e = (largeur as f32 / draw.size()[0].max(1.0)).round() as u32;
        ECHELLE.store(e.clamp(1, 6), Ordering::Relaxed);
    }
}

const TAILLES: [u8; 12] = [6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 20];

static POLICES: OnceLock<Vec<Option<Identifier>>> = OnceLock::new();

fn style(s: &str, gras: bool) -> usize {
    if gras && s.chars().any(char::is_alphabetic) && !s.chars().any(char::is_lowercase) {
        2
    } else {
        gras as usize
    }
}

fn police(taille: u8, style: usize) -> Option<&'static Identifier> {
    let polices = POLICES.get_or_init(|| {
        let mut v = Vec::new();
        for t in TAILLES {
            for g in ["", "g", "c"] {
                for s in 1..=6 {
                    v.push(Identifier::parse(&format!("hystoria:p{t}{g}_{s}")).ok());
                }
            }
        }
        v
    });
    let rang = TAILLES
        .iter()
        .enumerate()
        .min_by_key(|(_, t)| (**t as i32 - taille as i32).abs())
        .map_or(2, |(i, _)| i);
    let s = ECHELLE.load(Ordering::Relaxed).clamp(1, 6) as usize;
    polices[(rang * 3 + style) * 6 + s - 1].as_ref()
}

pub fn texte(
    draw: &mut dyn DrawContext,
    s: &str,
    at: [f32; 2],
    taille: u8,
    gras: bool,
    couleur: u32,
) -> f32 {
    let Some(id) = police(taille, style(s, gras)) else {
        return 0.0;
    };
    draw.text_with_font(
        id,
        &Text::literal(s),
        [at[0].round(), at[1].round()],
        couleur,
        false,
    )
    .unwrap_or(0.0)
}

pub fn texte_riche(
    draw: &mut dyn DrawContext,
    s: &Text,
    at: [f32; 2],
    taille: u8,
    gras: bool,
    couleur: u32,
) -> f32 {
    let Some(id) = police(taille, gras as usize) else {
        return 0.0;
    };
    draw.text_with_font(id, s, [at[0].round(), at[1].round()], couleur, false)
        .unwrap_or(0.0)
}

pub fn texte_ombre(
    draw: &mut dyn DrawContext,
    s: &str,
    at: [f32; 2],
    taille: u8,
    gras: bool,
    couleur: u32,
) -> f32 {
    let d = (taille as f32 / 8.0).max(1.0).round();
    texte(draw, s, [at[0] + d, at[1] + d], taille, gras, 0xFF120C08);
    texte(draw, s, at, taille, gras, couleur)
}

pub fn largeur(draw: &dyn DrawContext, s: &str, taille: u8, gras: bool) -> f32 {
    let Some(id) = police(taille, style(s, gras)) else {
        return draw.text_width(s);
    };
    draw.with_tooltip_font(id, |f| f.width(&Text::literal(s)).unwrap_or(0) as f32)
}

pub fn texte_centre(
    draw: &mut dyn DrawContext,
    s: &str,
    [x, y, l, h]: [f32; 4],
    taille: u8,
    gras: bool,
    couleur: u32,
) {
    let w = largeur(&*draw, s, taille, gras);
    texte(
        draw,
        s,
        [x + (l - w) / 2.0, y + (h - taille as f32) / 2.0],
        taille,
        gras,
        couleur,
    );
}

pub fn texte_court(
    draw: &mut dyn DrawContext,
    s: &str,
    at: [f32; 2],
    taille: u8,
    gras: bool,
    couleur: u32,
    max: f32,
) -> f32 {
    let c = court(&*draw, s, taille, gras, max);
    texte(draw, &c, at, taille, gras, couleur)
}

pub fn texte_droite_court(
    draw: &mut dyn DrawContext,
    s: &str,
    at: [f32; 2],
    taille: u8,
    gras: bool,
    couleur: u32,
    max: f32,
) {
    let c = court(&*draw, s, taille, gras, max);
    texte_droite(draw, &c, at, taille, gras, couleur);
}

pub fn texte_droite(
    draw: &mut dyn DrawContext,
    s: &str,
    [x, y]: [f32; 2],
    taille: u8,
    gras: bool,
    couleur: u32,
) {
    let w = largeur(&*draw, s, taille, gras);
    texte(draw, s, [x - w, y], taille, gras, couleur);
}

pub fn court(draw: &dyn DrawContext, s: &str, taille: u8, gras: bool, max: f32) -> String {
    if largeur(draw, s, taille, gras) <= max {
        return s.to_string();
    }
    let fins: Vec<usize> = s.char_indices().map(|(i, c)| i + c.len_utf8()).collect();
    let prefixe = |k: usize| if k == 0 { "" } else { &s[..fins[k - 1]] };
    let (mut bas, mut haut) = (0usize, fins.len());
    while bas < haut {
        let milieu = (bas + haut).div_ceil(2);
        if largeur(draw, &format!("{}…", prefixe(milieu)), taille, gras) <= max {
            bas = milieu;
        } else {
            haut = milieu - 1;
        }
    }
    format!("{}…", prefixe(bas))
}

static DECOUPES: LazyLock<Mutex<HashMap<u64, Arc<Vec<String>>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn couper(
    draw: &dyn DrawContext,
    s: &str,
    taille: u8,
    gras: bool,
    max: f32,
) -> Arc<Vec<String>> {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    taille.hash(&mut h);
    gras.hash(&mut h);
    max.to_bits().hash(&mut h);
    ECHELLE.load(Ordering::Relaxed).hash(&mut h);
    let cle = h.finish();
    if let Some(v) = DECOUPES.lock().unwrap().get(&cle) {
        return v.clone();
    }
    let v = Arc::new(decouper(draw, s, taille, gras, max));
    let mut cache = DECOUPES.lock().unwrap();
    if cache.len() > 512 {
        cache.clear();
    }
    cache.insert(cle, v.clone());
    v
}

fn decouper(draw: &dyn DrawContext, s: &str, taille: u8, gras: bool, max: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    for paragraphe in s.split('\n') {
        let mut courante = String::new();
        for mot in paragraphe.split_whitespace() {
            let essai = if courante.is_empty() {
                mot.to_string()
            } else {
                format!("{courante} {mot}")
            };
            if largeur(draw, &essai, taille, gras) > max && !courante.is_empty() {
                lignes.push(std::mem::replace(&mut courante, mot.to_string()));
            } else {
                courante = essai;
            }
        }
        lignes.push(courante);
    }
    while lignes.last().is_some_and(|l| l.is_empty()) {
        lignes.pop();
    }
    lignes
}

pub fn dans([x, y, l, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && py >= y && px < x + l && py < y + h
}

pub fn relief(draw: &mut dyn DrawContext, [x, y, l, h]: [f32; 4], fond: u32, haut: u32, bas: u32) {
    draw.fill([x, y, l, h], NOIR);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, h - 2.0], fond);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, 1.0], haut);
    draw.fill([x + 1.0, y + 1.0, 1.0, h - 2.0], haut);
    draw.fill([x + 1.0, y + h - 2.0, l - 2.0, 1.0], bas);
    draw.fill([x + l - 2.0, y + 1.0, 1.0, h - 2.0], bas);
}

pub fn panneau(draw: &mut dyn DrawContext, r: [f32; 4]) {
    relief(draw, r, FOND, RELIEF, OMBRE);
}

pub fn encart(draw: &mut dyn DrawContext, [x, y, l, h]: [f32; 4]) {
    draw.fill([x, y, l, h], BORD);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, h - 2.0], ENCART);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, 1.0], NOIR);
    draw.fill([x + 1.0, y + 1.0, 1.0, h - 2.0], NOIR);
}

pub fn cadre(draw: &mut dyn DrawContext, [x, y, l, h]: [f32; 4], fond: u32, bord: u32) {
    draw.fill([x, y, l, h], bord);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, h - 2.0], fond);
}

pub fn case(draw: &mut dyn DrawContext, [x, y]: [f32; 2], choisie: bool) {
    case_taille(draw, [x, y], 18.0, choisie, BORD);
}

pub fn case_taille(draw: &mut dyn DrawContext, [x, y]: [f32; 2], t: f32, choisie: bool, bord: u32) {
    let d = (t - 16.0) / 2.0;
    let r = [x - d, y - d, t, t];
    draw.fill(r, if choisie { OR } else { bord });
    draw.fill([r[0] + 1.0, r[1] + 1.0, t - 2.0, t - 2.0], CASE);
    draw.fill([r[0] + 1.0, r[1] + 1.0, t - 2.0, 1.0], NOIR);
    draw.fill([r[0] + 1.0, r[1] + 1.0, 1.0, t - 2.0], NOIR);
    draw.fill([r[0] + 1.0, r[1] + t - 2.0, t - 2.0, 1.0], RELIEF);
    draw.fill([r[0] + t - 2.0, r[1] + 1.0, 1.0, t - 2.0], RELIEF);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Brun,
    Or,
    Rouge,
}

pub fn bouton(draw: &mut dyn DrawContext, r: [f32; 4], s: &str, style: Style, survol: bool) {
    let (fond, haut, bas, encre) = match (style, survol) {
        (Style::Brun, false) => (RELIEF, 0xFF5A4636, 0xFF241B15, TEXTE),
        (Style::Brun, true) => (0xFF4A3A2E, 0xFF6B5442, 0xFF2E231B, OR_CLAIR),
        (Style::Or, false) => (OR, OR_CLAIR, OR_FONCE, FOND),
        (Style::Or, true) => (OR_CLAIR, 0xFFFFF0A0, OR, FOND),
        (Style::Rouge, false) => (ROUGE_FONCE, ROUGE, 0xFF5A1D17, TEXTE),
        (Style::Rouge, true) => (ROUGE, BRAISE, ROUGE_FONCE, TEXTE),
    };
    relief(draw, r, fond, haut, bas);
    let gras = style == Style::Or;
    texte_centre(draw, s, r, 7, gras, encre);
}

pub fn puce(draw: &mut dyn DrawContext, [x, y]: [f32; 2], couleur: u32, contour: u32) {
    draw.fill([x, y, 4.0, 4.0], contour);
    draw.fill([x + 1.0, y + 1.0, 2.0, 2.0], couleur);
}

pub fn titre(draw: &mut dyn DrawContext, s: &str, [x, y, l]: [f32; 3]) {
    draw.fill([x + 1.0, y + 3.0, 3.0, 3.0], OR_FONCE);
    draw.fill([x, y + 2.0, 3.0, 3.0], OR);
    let w = texte(draw, &s.to_uppercase(), [x + 7.0, y], 7, true, OR);
    let debut = x + 7.0 + w + 4.0;
    if debut < x + l {
        draw.fill([debut, y + 3.0, x + l - debut, 1.0], BORD);
    }
}

pub fn touche(draw: &mut dyn DrawContext, [x, y]: [f32; 2], s: &str) -> f32 {
    let w = (largeur(&*draw, s, 6, false) + 4.0).max(11.0);
    draw.fill([x, y, w, 11.0], NOIR);
    draw.fill([x + 1.0, y + 1.0, w - 2.0, 9.0], BORD);
    draw.fill([x + 1.0, y + 9.0, w - 2.0, 1.0], ENCART);
    texte_centre(draw, s, [x, y, w, 10.0], 6, false, TEXTE);
    w
}

pub fn barre(draw: &mut dyn DrawContext, [x, y, l, h]: [f32; 4], part: f32, couleur: u32) {
    draw.fill([x, y, l, h], NOIR);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, h - 2.0], CASE);
    let w = ((l - 2.0) * part.clamp(0.0, 1.0)).round();
    if w > 0.0 {
        draw.fill([x + 1.0, y + 1.0, w, h - 2.0], couleur);
        draw.fill([x + 1.0, y + 1.0, w, 1.0], 0x40FFFFFF);
    }
}

pub fn parchemin(draw: &mut dyn DrawContext, [x, y, l, h]: [f32; 4]) {
    relief(draw, [x, y, l, h], 0xFFD9C49A, 0xFFEFE0BD, 0xFFA8875A);
}

pub fn carre_couleur(draw: &mut dyn DrawContext, [x, y, t]: [f32; 3], couleur: u32, choisi: bool) {
    if choisi {
        draw.fill([x - 1.0, y - 1.0, t + 2.0, t + 2.0], OR);
    }
    draw.fill([x, y, t, t], if choisi { TEXTE } else { NOIR });
    draw.fill([x + 1.0, y + 1.0, t - 2.0, t - 2.0], couleur);
}

const PALETTE: [(u8, u32); 20] = [
    (b'k', 0xFF120C08),
    (b'g', 0xFFE8B44C),
    (b'G', 0xFFA8741C),
    (b'w', 0xFFF3ECE3),
    (b's', 0xFFC8D0D8),
    (b'S', 0xFF6B7480),
    (b'b', 0xFF8A5A3C),
    (b'B', 0xFF5A3A26),
    (b'r', 0xFFC63D22),
    (b'R', 0xFF8E2F25),
    (b'e', 0xFF3FD16B),
    (b'E', 0xFF1F8A44),
    (b'y', 0xFFF5D45A),
    (b'o', 0xFFE2552C),
    (b'p', 0xFFE9D8B4),
    (b'P', 0xFFB89A6A),
    (b'l', 0xFF6FAE4F),
    (b'u', 0xFF4B8FD6),
    (b'U', 0xFF2C5A94),
    (b'v', 0xFF9B6BE0),
];

fn dessin(nom: &str) -> Option<[&'static str; 8]> {
    Some(match nom {
        "pilon" => [
            "....kkk.", "...kbbbk", "..kbBbbk", ".kbbbbk.", ".kBbbk..", "kwkkk...", "kwk.....",
            ".k......",
        ],
        "bulle" => [
            "..kkkk..", ".kuuuuk.", "kuwwuuuk", "kuwuuuuk", "kuuuuuuk", "kuuuuuUk", ".kuuuUk.",
            "..kkkk..",
        ],
        "sac" => [
            "..kkkk..", ".kbBBbk.", "..kbbk..", ".kbbbbk.", "kbbggbbk", "kbbbbbbk", "kBbbbbBk",
            ".kkkkkk.",
        ],
        "tete" => [
            ".kkkkkk.", "kbbbbbbk", "kppppppk", "kpkppkpk", "kppppppk", "kpprrppk", ".kppppk.",
            "..kkkk..",
        ],
        "marteau" => [
            ".kkkkk..", "kSsssSk.", "kSsssSk.", ".kkbkk..", "...kbk..", "...kbk..", "...kbk..",
            "...kkk..",
        ],
        "bouclier" => [
            "kkkkkkkk", "krrggrrk", "krrggrrk", "kggggggk", "krrggrrk", ".krggrk.", "..krrk..",
            "...kk...",
        ],
        "couronne" => [
            "........", "k.k..k.k", "kgkkgkgk", "kggggggk", "kgrggrgk", "kggggggk", "kkkkkkkk",
            "........",
        ],
        "parchemin" => [
            ".kkkkkk.", "kpPppppk", ".kppppk.", ".kpPPpk.", ".kppppk.", ".kpPPpk.", "kppppPpk",
            ".kkkkkk.",
        ],
        "carte" => [
            "kkkkkkkk", "kplppEpk", "kllpprpk", "kplpprrk", "kpppplpk", "kprppllk", "kpppplpk",
            "kkkkkkkk",
        ],
        "epee" => [
            "......kk", ".....ksk", "....ksk.", "k..ksk..", ".kksk...", "..bkk...", ".bk.k...",
            "kk......",
        ],
        "lingot" => [
            "........", "........", "..kkkkk.", ".kgyyyGk", "kgyyyGGk", "kGGGGGk.", "kkkkkk..",
            "........",
        ],
        "emeraude" => [
            "...kk...", "..kEek..", ".kEeeek.", "kEeewEek", "kEeeeeEk", ".kEeeEk.", "..kEEk..",
            "...kk...",
        ],
        "plastron" => [
            "kk....kk", "ksk..ksk", "kssssssk", ".kssssk.", ".ksSSsk.", ".kssssk.", ".kssssk.",
            ".kkkkkk.",
        ],
        "cadenas" => [
            "..kkkk..", ".k....k.", ".k....k.", "kkkkkkkk", "kggggggk", "kgggkggk", "kggggggk",
            "kkkkkkkk",
        ],
        "loupe" => [
            "..kkk...", ".kwwwk..", "kw...wk.", "kw...wk.", "kw...wk.", ".kwwwkk.", "..kkk.kk",
            ".....kkk",
        ],
        "eclair" => [
            "....kk..", "...kyk..", "..kyk...", ".kyyyyk.", "..kkyk..", "...kyk..", "...kk...",
            "..k.....",
        ],
        "coeur" => [
            ".kk..kk.", "krrkkrrk", "krrrrrwk", "krrrrrrk", ".krrrrk.", "..krrk..", "...kk...",
            "........",
        ],
        "livre" => [
            ".kkkkkk.", "kRRRRRgk", "kRgggRgk", "kRRRRRgk", "kRgRgRgk", "kRRRRRgk", "kwwwwwwk",
            ".kkkkkk.",
        ],
        "coche" => [
            "........", ".......k", "......kk", "k....kk.", "kk..kk..", ".kkkk...", "..kk....",
            "........",
        ],
        _ => return None,
    })
}

pub fn icone(draw: &mut dyn DrawContext, nom: &str, [x, y]: [f32; 2], taille: f32, opacite: u8) {
    let Some(lignes) = dessin(nom) else {
        return;
    };
    let p = taille / 8.0;
    for (j, ligne) in lignes.iter().enumerate() {
        let octets = ligne.as_bytes();
        let mut i = 0;
        while i < 8 {
            let c = octets[i];
            if c == b'.' {
                i += 1;
                continue;
            }
            let mut fin = i;
            while fin < 8 && octets[fin] == c {
                fin += 1;
            }
            if let Some((_, couleur)) = PALETTE.iter().find(|(k, _)| *k == c) {
                let couleur = (couleur & 0x00FF_FFFF) | ((opacite as u32) << 24);
                draw.fill(
                    [x + i as f32 * p, y + j as f32 * p, (fin - i) as f32 * p, p],
                    couleur,
                );
            }
            i = fin;
        }
    }
}
