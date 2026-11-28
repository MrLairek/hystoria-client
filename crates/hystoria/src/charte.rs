use mod_api::client::hud_layout::PoseOp;
use mod_api::{DrawContext, GuiBlitRegion, Identifier, Text};

pub const VOILE: u32 = 0x90000000;
pub const SELECTION: u32 = 0xFFC7B283;
pub const SURVOL: u32 = 0xFFDBC9A0;
pub const BORD: u32 = 0xFF8C7653;
pub const ENCRE: u32 = 0xFF3B2F22;
pub const ENCRE_DOUCE: u32 = 0xFF6E5E46;
pub const ENCRE_PALE: u32 = 0xFF9A8868;
pub const ROUGE: u32 = 0xFF8E2F25;
pub const VERT: u32 = 0xFF4F7A35;
pub const PISTE: u32 = 0xFFA89068;

pub struct Morceau {
    pub texture: String,
    pub zone: [f32; 4],
    pub uv: [f32; 2],
    pub src: [i32; 2],
    pub tex: [i32; 2],
    pub teinte: u32,
}

pub fn peindre(draw: &mut dyn DrawContext, morceaux: &[Morceau]) {
    let mut ids = Vec::with_capacity(morceaux.len());
    for m in morceaux {
        let chemin = match m.texture.split_once(':') {
            Some((ns, nom)) => format!("{ns}:textures/{nom}.png"),
            None => format!("minecraft:textures/{}.png", m.texture),
        };
        let Ok(id) = Identifier::parse(&chemin) else { return };
        ids.push(id);
    }
    let _ = draw.draw_gui(&mut |toile| {
        for (m, id) in morceaux.iter().zip(&ids) {
            let _ = toile.texture(id, m.zone, GuiBlitRegion::new(m.uv, m.src, m.tex), m.teinte);
        }
        Ok(())
    });
}

pub fn ecrire_texte(draw: &mut dyn DrawContext, texte: &Text, [x, y]: [f32; 2], k: f32, couleur: u32, ombre: bool) {
    let _ = draw.draw_gui(&mut |toile| {
        toile.scope(&[PoseOp::Translate(x, y), PoseOp::Scale(k, k)], None, &mut |t| t.text(texte, [0.0, 0.0], couleur, ombre))
    });
}

pub fn ecrire(draw: &mut dyn DrawContext, texte: &str, at: [f32; 2], couleur: u32, k: f32) {
    ecrire_texte(draw, &Text::literal(texte), at, k, couleur, false);
}

fn morceau(nom: &str, a: [i32; 4], c: [i32; 4], tex: [i32; 2]) -> Morceau {
    morceau_teinte(nom, a, c, tex, 0xFFFFFFFF)
}

fn morceau_teinte(nom: &str, [x, y, w, h]: [i32; 4], [u, v, su, sv]: [i32; 4], tex: [i32; 2], teinte: u32) -> Morceau {
    Morceau {
        texture: format!("hystoria:gui/journal/{nom}"),
        zone: [x as f32, y as f32, w as f32, h as f32],
        uv: [u as f32, v as f32],
        src: [su, sv],
        tex,
        teinte,
    }
}

fn tranches(debut: i32, longueur: i32, motif: i32) -> Vec<(i32, i32)> {
    let mut tranches = Vec::new();
    let mut position = 0;
    while position < longueur {
        let taille = motif.min(longueur - position);
        tranches.push((debut + position, taille));
        position += taille;
    }
    tranches
}

pub fn neuf(draw: &mut dyn DrawContext, nom: &str, zone: [f32; 4], tex: [i32; 2], b: i32) {
    neuf_teinte(draw, nom, zone, tex, b, 0xFFFFFFFF);
}

pub fn neuf_teinte(draw: &mut dyn DrawContext, nom: &str, zone: [f32; 4], [tl, th]: [i32; 2], b: i32, teinte: u32) {
    let morceau = |nom: &str, a: [i32; 4], c: [i32; 4], t: [i32; 2]| morceau_teinte(nom, a, c, t, teinte);
    let [x, y, l, h] = zone.map(|v| v.round() as i32);
    if l < b * 2 || h < b * 2 {
        return;
    }
    let tex = [tl, th];
    let (ml, mh) = (tl - b * 2, th - b * 2);
    let (cl, ch) = (l - b * 2, h - b * 2);
    let mut ordres = Vec::new();
    for (cx, cu, cw) in [(x, 0, b), (x + l - b, tl - b, b)] {
        for (cy, cv, chh) in [(y, 0, b), (y + h - b, th - b, b)] {
            ordres.push(morceau(nom, [cx, cy, cw, chh], [cu, cv, cw, chh], tex));
        }
    }
    for (px, pw) in tranches(x + b, cl, ml) {
        ordres.push(morceau(nom, [px, y, pw, b], [b, 0, pw, b], tex));
        ordres.push(morceau(nom, [px, y + h - b, pw, b], [b, th - b, pw, b], tex));
    }
    for (py, ph) in tranches(y + b, ch, mh) {
        ordres.push(morceau(nom, [x, py, b, ph], [0, b, b, ph], tex));
        ordres.push(morceau(nom, [x + l - b, py, b, ph], [tl - b, b, b, ph], tex));
        for (px, pw) in tranches(x + b, cl, ml) {
            ordres.push(morceau(nom, [px, py, pw, ph], [b, b, pw, ph], tex));
        }
    }
    peindre(draw, &ordres);
}

pub fn image(draw: &mut dyn DrawContext, nom: &str, [x, y]: [f32; 2], taille: i32, tex: i32) {
    let ordre = morceau(nom, [x.round() as i32, y.round() as i32, taille, taille], [0, 0, tex, tex], [tex, tex]);
    peindre(draw, &[ordre]);
}

pub fn feuille(draw: &mut dyn DrawContext, zone: [f32; 4]) {
    neuf(draw, "feuille", zone, [24, 24], 3);
}

pub fn encart(draw: &mut dyn DrawContext, zone: [f32; 4]) {
    neuf(draw, "encart", zone, [24, 24], 2);
}

pub fn bouton(draw: &mut dyn DrawContext, zone: [f32; 4], texte: &str, actif: bool, survol: bool) {
    let nom = if actif { "bouton_actif" } else if survol { "bouton_survol" } else { "bouton" };
    neuf(draw, nom, zone, [24, 16], 2);
    let l = draw.text_width(texte);
    let decalage = if actif { 1.0 } else { 0.0 };
    let couleur = if actif { ENCRE } else { ENCRE_DOUCE };
    let position = [(zone[0] + (zone[2] - l) / 2.0).round() + decalage, zone[1] + ((zone[3] - 8.0) / 2.0).round() + decalage];
    draw.text(texte, position, couleur, false);
}

pub fn bouton_rouge(draw: &mut dyn DrawContext, zone: [f32; 4], texte: &str, survol: bool) {
    neuf(draw, if survol { "bouton_rouge_survol" } else { "bouton_rouge" }, zone, [24, 16], 2);
    let l = draw.text_width(texte);
    let position = [(zone[0] + (zone[2] - l) / 2.0).round(), zone[1] + ((zone[3] - 8.0) / 2.0).round()];
    draw.text(texte, position, 0xFFF0E3C4, false);
}

pub fn sceau(draw: &mut dyn DrawContext, position: [f32; 2], survol: bool) {
    image(draw, if survol { "ecu_survol" } else { "ecu" }, position, 16, 48);
}

pub fn icone(draw: &mut dyn DrawContext, nom: &str, position: [f32; 2]) {
    image(draw, nom, position, 12, 16);
}

pub fn puce(draw: &mut dyn DrawContext, [x, y]: [f32; 2], couleur: u32) {
    draw.fill([x, y + 3.0, 2.0, 2.0], couleur);
}

pub fn barre(draw: &mut dyn DrawContext, [x, y, l]: [f32; 3], part: f32, couleur: u32) {
    draw.fill([x, y, l, 2.0], PISTE);
    draw.fill([x, y, (l * part.clamp(0.0, 1.0)).round(), 2.0], couleur);
}

pub fn contour_or(draw: &mut dyn DrawContext, [x, y, l, h]: [f32; 4]) {
    let or = 0xFFB8892E;
    draw.fill([x, y, l, 1.0], or);
    draw.fill([x, y + h - 1.0, l, 1.0], or);
    draw.fill([x, y, 1.0, h], or);
    draw.fill([x + l - 1.0, y, 1.0, h], or);
}
