use super::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SITE: &str = "https://hystoria.fr";
const DISCORD: &str = "https://hystoria.fr/discord";
const SUNRISE: &str = "https://github.com/sunrise-org/sunrise";
const BASE: &str = "Basé sur Sunrise";
const PHRASES: &[&str] = &[
    "Le royaume t'attend, voyageur !",
    "Prête serment !",
    "Que ta lame reste affûtée !",
    "Les tavernes ne ferment jamais !",
    "Quatre bannières, un seul trône !",
    "Forgé à la main !",
    "Gloire à ta maison !",
    "Ton histoire reste à écrire !",
    "Les marchands baissent leurs prix !",
    "Méfie-toi des inconnus !",
    "Le Codex sait tout !",
    "Des quêtes à chaque coin de rue !",
    "Allume le feu de la forge !",
    "Ici, chaque nom se mérite !",
    "Les bardes chantent ton retour !",
    "Une chope pour la route ?",
    "Le marteau ne dort jamais !",
    "Écris ta légende !",
];

pub(super) fn phrase(index: usize) -> String {
    PHRASES[index % PHRASES.len()].to_owned()
}

#[derive(Default)]
struct Etat {
    serveur: Option<Result<(i64, i64, u128), ()>>,
    actualite: Option<(String, String, String)>,
    sonde: Option<Instant>,
    actualite_demandee: bool,
}

#[derive(Default)]
pub(super) struct Accueil {
    etat: Arc<Mutex<Etat>>,
    carte: Cell<[f32; 4]>,
    credit: Cell<[f32; 4]>,
}

struct Plan {
    panneau: f32,
    logo: [f32; 4],
    haut: f32,
}

fn plan(w: f32, h: f32) -> Plan {
    let panneau = (w * 0.34).clamp(150.0, 210.0).floor();
    let lw = panneau - 24.0;
    let lh = (lw / 4.0).floor();
    let ly = (h * 0.09).floor().max(10.0);
    let haut = (ly + lh + 30.0).max(((h - 124.0) / 2.0).floor());
    Plan { panneau, logo: [12.0, ly, lw, lh], haut }
}

fn dedans(r: [f32; 4], (x, y): (f32, f32)) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

pub(super) fn boutons(w: f32, h: f32, multijoueur: bool) -> Vec<Button> {
    let (w, h) = (w.ceil(), h.ceil());
    let p = plan(w, h);
    let x = 12.0;
    let large = p.panneau - 24.0;
    let b = |x: f32, y: f32, w: f32, label: &str, enabled: bool, id: u8| Button {
        x,
        y,
        w,
        label: label.into(),
        enabled,
        id,
        icon: None,
        trailing: None,
        action: None,
    };
    let y = p.haut;
    let demi = ((large - 4.0) / 2.0).floor();
    let mut liste = vec![
        b(x, y, large, &lang::get_or("hystoria.rejoindre", "Rejoindre le royaume"), multijoueur, 4),
        b(x, y + 38.0, large, &lang::get_or("menu.options", "Options..."), true, 3).does(crate::widgets::Action::Options),
        b(x, y + 60.0, large, &lang::get_or("options.language", "Language..."), true, 6),
        b(x, y + 82.0, large, &lang::get_or("options.accessibility", "Accessibility Settings..."), true, 7),
        b(x, y + 104.0, large, &lang::get_or("menu.quit", "Quit Game"), true, 2).does(crate::widgets::Action::Exit),
        b(x, h - 50.0, demi, "Site", true, 20),
        b(x + demi + 4.0, h - 50.0, large - demi - 4.0, "Discord", true, 21),
    ];
    if MODE_DEV && super::solo() {
        liste.push(b(w - 88.0, 8.0, 80.0, "Solo (dév)", true, 1));
    }
    liste
}

pub(super) fn lien(id: u8) -> Option<String> {
    match id {
        20 => Some(SITE.to_owned()),
        21 => Some(DISCORD.to_owned()),
        _ => None,
    }
}

impl Accueil {
    fn rafraichir(&self) {
        let Ok(mut e) = self.etat.lock() else { return };
        if e.sonde.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            e.sonde = Some(Instant::now());
            let etat = self.etat.clone();
            let _ = std::thread::Builder::new().name("hystoria-statut".into()).spawn(move || {
                let adresse = std::env::var("HYSTORIA_SERVEUR").unwrap_or_else(|_| HYSTORIA_SERVEUR.to_owned());
                let r = crate::net::ping(&adresse, Duration::from_secs(5))
                    .map(|(j, ms)| {
                        (
                            j["players"]["online"].as_i64().unwrap_or(0),
                            j["players"]["max"].as_i64().unwrap_or(0),
                            ms,
                        )
                    })
                    .map_err(|_| ());
                if let Ok(mut e) = etat.lock() {
                    e.serveur = Some(r);
                }
            });
        }
        if !e.actualite_demandee {
            e.actualite_demandee = true;
            let etat = self.etat.clone();
            let _ = std::thread::Builder::new().name("hystoria-actualite".into()).spawn(move || {
                let json = ureq::get(&format!("{SITE}/api/actualites"))
                    .timeout(Duration::from_secs(8))
                    .call()
                    .ok()
                    .and_then(|r| r.into_string().ok())
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
                let Some(a) = json.as_ref().and_then(|v| v.get(0)) else { return };
                let texte = |k: &str| a[k].as_str().unwrap_or_default().to_owned();
                let (titre, url) = (texte("titre"), texte("url"));
                if titre.is_empty() || url.is_empty() {
                    return;
                }
                let rubrique = match a["numero"].as_i64() {
                    Some(n) => format!("Devblog #{n}"),
                    None => texte("categorie_nom"),
                };
                if let Ok(mut e) = etat.lock() {
                    e.actualite = Some((titre, url, rubrique));
                }
            });
        }
    }

    pub(super) fn clic(&self, x: f32, y: f32) -> Option<String> {
        let credit = self.credit.get();
        if credit[2] > 0.0 && dedans(credit, (x, y)) {
            return Some(SUNRISE.to_owned());
        }
        let carte = self.carte.get();
        if carte[2] <= 0.0 || !dedans(carte, (x, y)) {
            return None;
        }
        self.etat.lock().ok()?.actualite.as_ref().map(|a| a.1.clone())
    }

    pub(super) fn dessiner(
        &self,
        atlas: &HudAtlas,
        batch: &mut HudBatch,
        (w, h): (f32, f32),
        cursor: (f32, f32),
        splash: Option<&str>,
        temps: f32,
    ) {
        self.rafraichir();
        let p = plan(w, h);
        batch.fill(atlas, 0.0, 0.0, p.panneau, h, rgba(15, 13, 12, 238));
        for i in 0..10u8 {
            batch.fill(atlas, p.panneau + f32::from(i) * 2.0, 0.0, 2.0, h, rgba(15, 13, 12, 150 - i * 15));
        }
        batch.fill(atlas, p.panneau - 1.0, 0.0, 1.0, h, rgba(44, 38, 34, 255));
        batch.fill(atlas, 0.0, 0.0, p.panneau, 2.0, BRAISE);

        let [lx, ly, lw, lh] = p.logo;
        batch.sprite_region(atlas, LOGO, [lx, ly, lw, lh], lw, lh);
        if let Some(splash) = splash {
            let tw = HudBatch::text_width(atlas, splash);
            let x = (lx + (lw - tw) / 2.0).max(lx).floor();
            let a = (200.0 + 55.0 * (temps * 2.0).sin()) as u8;
            batch.text(atlas, splash, x, ly + lh + 4.0, rgba(232, 180, 76, a), true);
        }

        let etat = self.etat.lock().ok();
        let serveur = etat.as_ref().and_then(|e| e.serveur.clone());
        let actualite = etat.as_ref().and_then(|e| e.actualite.clone());
        drop(etat);

        let (texte, [r, g, b]) = match serveur {
            None => ("Recherche du royaume...".to_owned(), [165, 154, 142]),
            Some(Ok((n, max, ms))) => (format!("{n}/{max} en ligne · {ms} ms"), [91, 214, 122]),
            Some(Err(())) => ("Royaume injoignable".to_owned(), [255, 110, 90]),
        };
        let sy = p.haut + 24.0;
        let a = ((0.55 + 0.45 * (temps * 3.0).sin().abs()) * 255.0) as u8;
        batch.fill(atlas, 15.0, sy + 1.0, 3.0, 5.0, rgba(r, g, b, a));
        batch.fill(atlas, 14.0, sy + 2.0, 5.0, 3.0, rgba(r, g, b, a));
        batch.text(atlas, &texte, 23.0, sy, DOUX, false);

        let bw = HudBatch::text_width(atlas, BASE);
        let credit = [12.0, h - 24.0, bw, 10.0];
        self.credit.set(credit);
        let survol_credit = dedans(credit, cursor);
        crate::widgets::widget_cursor(survol_credit, true);
        batch.text(atlas, BASE, credit[0], credit[1], if survol_credit { OR } else { DOUX }, false);

        self.carte.set([0.0; 4]);
        let Some((titre, _, rubrique)) = actualite else { return };
        let cw = (w - p.panneau - 40.0).min(210.0).floor();
        if cw < 120.0 {
            return;
        }
        let lignes: Vec<Text> = atlas
            .font
            .split_lines(&Text::literal(titre), cw - 20.0)
            .into_iter()
            .map(|(t, _)| t)
            .take(2)
            .collect();
        let ch = 26.0 + lignes.len() as f32 * 10.0 + 16.0;
        let (cx, cy) = (w - cw - 12.0, h - 18.0 - ch);
        let rect = [cx, cy, cw, ch];
        self.carte.set(rect);
        let survol = dedans(rect, cursor);
        crate::widgets::widget_cursor(survol, true);
        let bord = if survol { OR } else { BORD };
        arrondi(batch, atlas, [cx, cy, cw, ch], 5.0, bord);
        arrondi(batch, atlas, [cx + 1.0, cy + 1.0, cw - 2.0, ch - 2.0], 4.0, CARTE);
        let etiquette = rubrique.to_uppercase();
        let ew = HudBatch::text_width(atlas, &etiquette) + 10.0;
        arrondi(batch, atlas, [cx + 9.0, cy + 8.0, ew, 11.0], 5.0, BRAISE);
        batch.text(atlas, &etiquette, cx + 14.0, cy + 10.0, u32::MAX, false);
        for (i, ligne) in lignes.iter().enumerate() {
            batch.text_styled(atlas, ligne, cx + 10.0, cy + 25.0 + i as f32 * 10.0, TEXTE, false);
        }
        let fleche = if survol { "Lire l'article  →" } else { "Lire l'article →" };
        batch.text(atlas, fleche, cx + 10.0, cy + ch - 13.0, OR, false);
    }
}

const MODE_DEV: bool = cfg!(debug_assertions) || option_env!("HYSTORIA_DEV").is_some();
const LOGO: &str = "hystoria:gui/logo";
const BRAISE: u32 = rgba(226, 85, 44, 255);
const BRAISE_VIVE: u32 = rgba(242, 112, 64, 255);
const OR: u32 = rgba(232, 180, 76, 255);
const BORD: u32 = rgba(58, 50, 44, 255);
const CARTE: u32 = rgba(27, 23, 21, 245);
const CARTE_VIVE: u32 = rgba(38, 31, 27, 250);
const TEXTE: u32 = rgba(243, 236, 227, 255);
const DOUX: u32 = rgba(165, 154, 142, 255);

fn arrondi(batch: &mut HudBatch, atlas: &HudAtlas, [x, y, w, h]: [f32; 4], rayon: f32, couleur: u32) {
    let r = rayon.min(h / 2.0).min(w / 2.0).floor();
    for i in 0..r as usize {
        let d = r - i as f32 - 0.5;
        let retrait = (r - (r * r - d * d).max(0.0).sqrt()).round();
        batch.fill(atlas, x + retrait, y + i as f32, w - 2.0 * retrait, 1.0, couleur);
        batch.fill(atlas, x + retrait, y + h - 1.0 - i as f32, w - 2.0 * retrait, 1.0, couleur);
    }
    batch.fill(atlas, x, y + r, w, h - 2.0 * r, couleur);
}

pub(super) fn bouton(batch: &mut HudBatch, atlas: &HudAtlas, b: &Button, survol: bool) {
    let [x, y, w, h] = [b.x, b.y, b.w, 20.0];
    if b.id == 4 {
        let fond = if !b.enabled { rgba(90, 62, 52, 255) } else if survol { BRAISE_VIVE } else { BRAISE };
        if survol && b.enabled {
            arrondi(batch, atlas, [x - 1.0, y - 1.0, w + 2.0, h + 2.0], 11.0, rgba(232, 180, 76, 120));
        }
        arrondi(batch, atlas, [x, y, w, h], 10.0, fond);
        b.draw_label(batch, atlas, if b.enabled { u32::MAX } else { rgba(200, 180, 170, 255) });
        if b.enabled {
            let dx = if survol { 2.0 } else { 0.0 };
            batch.text(atlas, "→", x + w - 16.0 + dx, y + 6.0, u32::MAX, true);
        }
        return;
    }
    if b.id == 1 {
        let violet = if survol { rgba(176, 150, 255, 255) } else { rgba(139, 108, 240, 255) };
        arrondi(batch, atlas, [x, y, w, h], 10.0, violet);
        arrondi(batch, atlas, [x + 1.0, y + 1.0, w - 2.0, h - 2.0], 9.0, rgba(30, 24, 40, 245));
        b.draw_label(batch, atlas, rgba(205, 192, 255, 255));
        return;
    }
    let bord = if !b.enabled { BORD } else if survol { OR } else { BORD };
    arrondi(batch, atlas, [x, y, w, h], 10.0, bord);
    arrondi(batch, atlas, [x + 1.0, y + 1.0, w - 2.0, h - 2.0], 9.0, if survol { CARTE_VIVE } else { CARTE });
    let couleur = if !b.enabled {
        rgba(110, 100, 92, 255)
    } else if b.id == 2 && !survol {
        DOUX
    } else {
        TEXTE
    };
    b.draw_label(batch, atlas, couleur);
}
