use crate::charte::{self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE};
use crate::dans;
use mod_api::{
    ClientHost, DrawContext, Flow, GuiBlitRegion, HostBlockStates, IPayloadContext, Identifier,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, Text, ToClient, ToServer,
};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

pub const OBJET: &str = "hystoria:carte_royaume";
const COTE: usize = 8;
const OCTETS: usize = COTE * COTE * 2;
const REGION: i32 = 16;
const PIXELS_REGION: usize = REGION as usize * COTE;
const PAPIER: [i32; 3] = [222, 203, 160];
pub const GENRES: [(&str, &str); 11] = [
    ("capitale", "Capitale"),
    ("ville", "Ville"),
    ("village", "Village"),
    ("auberge", "Auberge"),
    ("port", "Port"),
    ("autel", "Autel"),
    ("ruine", "Ruine"),
    ("mine", "Mine"),
    ("merveille", "Merveille"),
    ("danger", "Danger"),
    ("quete", "Lieu de quête"),
];

#[derive(mod_api::Wire, Clone)]
pub struct Tuile {
    pub cx: i32,
    pub cz: i32,
    pub pixels: Vec<u8>,
}

#[derive(mod_api::Wire, Clone)]
pub struct Tuiles {
    pub remise: bool,
    pub tuiles: Vec<Tuile>,
}

#[derive(mod_api::Wire, Clone, Default)]
pub struct LieuVu {
    pub id: String,
    pub nom: String,
    pub genre: String,
    pub x: i32,
    pub z: i32,
    pub description: String,
    pub royaume: String,
    pub rayon: i32,
    pub connu: bool,
}

#[derive(mod_api::Wire, Clone)]
pub struct RoyaumeVu {
    pub id: String,
    pub nom: String,
    pub couleur: String,
}

#[derive(mod_api::Wire, Clone)]
#[cfg_attr(feature = "serveur", derive(Serialize, Deserialize))]
pub struct Epingle {
    pub x: i32,
    pub z: i32,
    pub note: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct Lieux {
    pub lieux: Vec<LieuVu>,
    pub epingles: Vec<Epingle>,
    pub royaumes: Vec<RoyaumeVu>,
    pub mj: bool,
}

#[derive(mod_api::Wire, Clone)]
pub struct Repere {
    pub nom: String,
    pub x: i32,
    pub z: i32,
}

#[derive(mod_api::Wire, Clone)]
pub struct Reperes {
    pub clan: Vec<Repere>,
}

#[derive(mod_api::Wire, Clone)]
pub struct ActionCarte {
    pub genre: u8,
    pub x: i32,
    pub z: i32,
    pub note: String,
}

pub static VERS_CLIENT_TUILES: OnceLock<ToClient<Tuiles>> = OnceLock::new();
pub static VERS_CLIENT_LIEUX: OnceLock<ToClient<Lieux>> = OnceLock::new();
pub static VERS_CLIENT_REPERES: OnceLock<ToClient<Reperes>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<ActionCarte>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Client {
    tuiles: HashMap<(i32, i32), Vec<u8>>,
    regions_sales: HashSet<(i32, i32)>,
    regions: HashSet<(i32, i32)>,
    lieux: Vec<LieuVu>,
    epingles: Vec<Epingle>,
    royaumes: Vec<RoyaumeVu>,
    clan: Vec<Repere>,
    mj: bool,
}

struct Vue {
    centre: [f64; 2],
    zoom: f64,
    zone: [f32; 4],
    feuille: [f32; 4],
    fermer: [f32; 4],
    saisie: Option<(i32, i32, String)>,
    souris_monde: [f64; 2],
}

static CLIENT: LazyLock<Mutex<Client>> = LazyLock::new(|| Mutex::new(Client::default()));
static VUE: Mutex<Option<Vue>> = Mutex::new(None);
static ENVOIS: Mutex<Vec<ActionCarte>> = Mutex::new(Vec::new());
static MOI: Mutex<[f64; 3]> = Mutex::new([0.0; 3]);

pub fn ouvert() -> bool {
    VUE.lock().unwrap().is_some()
}

pub fn fermer() {
    *VUE.lock().unwrap() = None;
}

pub fn envois() -> Vec<ActionCarte> {
    std::mem::take(&mut *ENVOIS.lock().unwrap())
}

pub fn recevoir_tuiles(valeur: Tuiles, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut c = CLIENT.lock().unwrap();
    if valeur.remise {
        c.tuiles.clear();
        let toutes: Vec<_> = c.regions.iter().copied().collect();
        c.regions_sales.extend(toutes);
    }
    for t in valeur.tuiles {
        if t.pixels.len() != OCTETS {
            continue;
        }
        let r = (t.cx.div_euclid(REGION), t.cz.div_euclid(REGION));
        c.regions_sales.insert(r);
        if t.cx.rem_euclid(REGION) == 0 {
            c.regions_sales.insert((r.0 - 1, r.1));
        }
        if t.cz.rem_euclid(REGION) == 0 {
            c.regions_sales.insert((r.0, r.1 - 1));
        }
        if t.cx.rem_euclid(REGION) == REGION - 1 {
            c.regions_sales.insert((r.0 + 1, r.1));
        }
        if t.cz.rem_euclid(REGION) == REGION - 1 {
            c.regions_sales.insert((r.0, r.1 + 1));
        }
        c.tuiles.insert((t.cx, t.cz), t.pixels);
    }
    Ok(())
}

pub fn recevoir_lieux(valeur: Lieux, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut c = CLIENT.lock().unwrap();
    c.lieux = valeur.lieux;
    c.epingles = valeur.epingles;
    c.royaumes = valeur.royaumes;
    c.mj = valeur.mj;
    Ok(())
}

pub fn recevoir_reperes(valeur: Reperes, _: &mut dyn IPayloadContext) -> Result<(), String> {
    CLIENT.lock().unwrap().clan = valeur.clan;
    Ok(())
}

pub fn tient_carte(host: &dyn ClientHost) -> bool {
    host.local_player().is_some_and(|j| {
        mod_api::LivingRef::new(j.entity())
            .with_equipment(host, mod_api::EquipmentSlot::MainHand, |p| {
                p.item().id(host).is_some_and(|id| id == OBJET)
            })
            .unwrap_or(false)
    })
}

pub fn ouvrir(host: &dyn ClientHost) {
    let centre = host
        .local_player()
        .and_then(|j| j.entity().position(host))
        .map_or([0.0, 0.0], |p| [p[0], p[2]]);
    *VUE.lock().unwrap() = Some(Vue {
        centre,
        zoom: 1.0,
        zone: [0.0; 4],
        feuille: [0.0; 4],
        fermer: [0.0; 4],
        saisie: None,
        souris_monde: [0.0; 2],
    });
    A_OUVRIR.store(true, Ordering::Relaxed);
}

fn pixel(c: &Client, x: i32, z: i32) -> Option<(u8, u8)> {
    let (cx, cz) = (x.div_euclid(COTE as i32), z.div_euclid(COTE as i32));
    let t = c.tuiles.get(&(cx, cz))?;
    let i = z.rem_euclid(COTE as i32) as usize * COTE + x.rem_euclid(COTE as i32) as usize;
    Some((t[i], t[COTE * COTE + i]))
}

fn melange(a: [i32; 3], b: [i32; 3], k: f32) -> [i32; 3] {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] - a[i]) as f32 * k) as i32)
}

fn bruit(x: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

fn styliser(host: &dyn ClientHost, c: &Client, x: i32, z: i32) -> [u8; 4] {
    let Some((couleur, hauteur)) = pixel(c, x, z) else {
        return [0; 4];
    };
    let voisins = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)].map(|(a, b)| pixel(c, a, b));
    let eau = couleur == 12;
    let encre = [92, 72, 52];
    let mut rgb = if eau {
        if voisins.iter().any(|v| v.is_some_and(|(cc, _)| cc != 12)) {
            encre
        } else if (x + z).rem_euclid(7) == 0 && bruit(x, z).is_multiple_of(3) {
            [140, 166, 164]
        } else {
            [166, 189, 184]
        }
    } else {
        let base = match couleur {
            7 => {
                if x.rem_euclid(3) == 0 && z.rem_euclid(3) == 0 {
                    [70, 92, 54]
                } else {
                    [128, 146, 92]
                }
            }
            1 => [202, 198, 146],
            2 | 30 => {
                if bruit(x, z).is_multiple_of(9) {
                    [196, 172, 120]
                } else {
                    [232, 216, 170]
                }
            }
            5 | 8 => [240, 238, 230],
            11 | 59 => [186, 172, 146],
            10 | 34 => [206, 186, 146],
            13 | 15..=29 | 35..=51 | 6 => [150, 112, 78],
            _ => host
                .block_states()
                .map_color_rgba((couleur << 2) | 1)
                .map_or(PAPIER, |c| {
                    melange(PAPIER, [c[0] as i32, c[1] as i32, c[2] as i32], 0.45)
                }),
        };
        let h = |v: Option<(u8, u8)>| v.map_or(hauteur as i32, |(_, hh)| hh as i32);
        let pente = (hauteur as i32 - h(voisins[0])) + (hauteur as i32 - h(voisins[2]));
        let ombre = (pente * 10).clamp(-46, 46);
        let mut rgb = [base[0] + ombre, base[1] + ombre, base[2] + ombre];
        let courbe =
            |v: Option<(u8, u8)>| v.is_some_and(|(cc, hh)| cc != 12 && hh / 8 != hauteur / 8);
        if courbe(voisins[0]) || courbe(voisins[2]) {
            rgb = melange(rgb, encre, 0.22);
        }
        rgb
    };
    let grain = (bruit(x * 7, z * 13) % 9) as i32 - 4;
    rgb = rgb.map(|v| (v + grain).clamp(0, 255));
    let mut alpha = 255u8;
    if voisins.iter().any(|v| v.is_none()) {
        alpha = 150 + (bruit(x, z) % 80) as u8;
    }
    [rgb[0] as u8, rgb[1] as u8, rgb[2] as u8, alpha]
}

fn id_region(r: (i32, i32)) -> Option<Identifier> {
    Identifier::parse(&format!("hystoria:carte/r{}_{}", r.0, r.1).replace('-', "m")).ok()
}

pub fn tick_client(host: &mut dyn ClientHost) {
    if let Some(j) = host.local_player()
        && let (Some(p), Some(r)) = (j.entity().position(&*host), j.entity().rotation(&*host))
    {
        *MOI.lock().unwrap() = [p[0], p[2], r[0] as f64];
    }
    let mut c = CLIENT.lock().unwrap();
    let sales: Vec<(i32, i32)> = c.regions_sales.iter().next().copied().into_iter().collect();
    for r in &sales {
        c.regions_sales.remove(r);
    }
    for r in sales {
        let Some(id) = id_region(r) else {
            continue;
        };
        let mut rgba = vec![0u8; PIXELS_REGION * PIXELS_REGION * 4];
        let (x0, z0) = (r.0 * PIXELS_REGION as i32, r.1 * PIXELS_REGION as i32);
        for dz in 0..PIXELS_REGION {
            for dx in 0..PIXELS_REGION {
                let p = styliser(&*host, &c, x0 + dx as i32, z0 + dz as i32);
                let i = (dz * PIXELS_REGION + dx) * 4;
                rgba[i..i + 4].copy_from_slice(&p);
            }
        }
        let n = PIXELS_REGION as u32;
        let ok = if c.regions.contains(&r) {
            host.update_dynamic_texture(&id, n, n, &rgba).is_ok()
        } else {
            host.create_dynamic_texture(&id, n, n, 1, &rgba).is_ok()
        };
        if ok {
            c.regions.insert(r);
        }
    }
}

fn couleur_hex(t: &str) -> u32 {
    u32::from_str_radix(t.trim_start_matches('#'), 16).unwrap_or(0x8E2F25)
}

fn icone(genre: &str) -> Option<Identifier> {
    let g = if GENRES.iter().any(|(id, _)| *id == genre) {
        genre
    } else {
        "village"
    };
    Identifier::parse(&format!("hystoria:textures/gui/carte/{g}.png")).ok()
}

fn nom_genre(genre: &str) -> &'static str {
    GENRES
        .iter()
        .find(|(id, _)| *id == genre)
        .map_or("Lieu", |(_, nom)| nom)
}

pub fn dessiner(_: &dyn ClientHost, draw: &mut dyn DrawContext, souris: [f32; 2]) {
    let mut vue = VUE.lock().unwrap();
    let Some(vue) = vue.as_mut() else {
        return;
    };
    let c = CLIENT.lock().unwrap();
    let moi = *MOI.lock().unwrap();
    let [largeur, hauteur] = draw.size();
    let feuille = [16.0, 12.0, largeur - 32.0, hauteur - 24.0];
    vue.feuille = feuille;
    charte::feuille(draw, feuille);
    draw.text(
        "Carte du royaume",
        [feuille[0] + 10.0, feuille[1] + 8.0],
        ENCRE,
        false,
    );
    let fermer = [feuille[0] + feuille[2] - 22.0, feuille[1] + 4.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    vue.fermer = fermer;
    let zone = [
        feuille[0] + 8.0,
        feuille[1] + 22.0,
        feuille[2] - 16.0,
        feuille[3] - 44.0,
    ];
    vue.zone = zone;
    draw.fill(
        [zone[0] - 1.0, zone[1] - 1.0, zone[2] + 2.0, zone[3] + 2.0],
        BORD,
    );
    draw.fill(zone, 0xFFE2CFA4);
    let zoom = vue.zoom;
    let centre = vue.centre;
    let ecran = |x: f64, z: f64| -> [f32; 2] {
        [
            (zone[0] as f64 + zone[2] as f64 / 2.0 + (x - centre[0]) * zoom) as f32,
            (zone[1] as f64 + zone[3] as f64 / 2.0 + (z - centre[1]) * zoom) as f32,
        ]
    };
    vue.souris_monde = [
        centre[0] + (souris[0] as f64 - zone[0] as f64 - zone[2] as f64 / 2.0) / zoom,
        centre[1] + (souris[1] as f64 - zone[1] as f64 - zone[3] as f64 / 2.0) / zoom,
    ];
    let bloc_region = (REGION * 16) as f64;
    let (min_x, max_x) = (
        centre[0] - zone[2] as f64 / 2.0 / zoom,
        centre[0] + zone[2] as f64 / 2.0 / zoom,
    );
    let (min_z, max_z) = (
        centre[1] - zone[3] as f64 / 2.0 / zoom,
        centre[1] + zone[3] as f64 / 2.0 / zoom,
    );
    let regions: Vec<(i32, i32)> = c
        .regions
        .iter()
        .copied()
        .filter(|r| {
            let (x0, z0) = (r.0 as f64 * bloc_region, r.1 as f64 * bloc_region);
            x0 + bloc_region >= min_x && x0 <= max_x && z0 + bloc_region >= min_z && z0 <= max_z
        })
        .collect();
    let mut survol: Option<(String, Vec<String>)> = None;
    let _ = draw.draw_gui(&mut |canvas| {
        canvas.scope(&[], Some(zone), &mut |canvas| {
            for r in &regions {
                let Some(id) = id_region(*r) else {
                    continue;
                };
                let a = ecran(r.0 as f64 * bloc_region, r.1 as f64 * bloc_region);
                let n = PIXELS_REGION as i32;
                let taille = (bloc_region * zoom) as f32;
                let _ = canvas.texture(
                    &id,
                    [a[0], a[1], taille, taille],
                    GuiBlitRegion::new([0.0, 0.0], [n, n], [n, n]),
                    0xFFFF_FFFF,
                );
            }
            for l in c
                .lieux
                .iter()
                .filter(|l| l.rayon > 0 && !l.royaume.is_empty())
            {
                let couleur = c
                    .royaumes
                    .iter()
                    .find(|r| r.id == l.royaume)
                    .map_or(0x8E2F25, |r| couleur_hex(&r.couleur));
                let pas = (l.rayon as f64 * zoom * 0.35).clamp(24.0, 160.0) as usize;
                for i in 0..pas {
                    if i % 2 == 1 {
                        continue;
                    }
                    let t = i as f64 / pas as f64 * std::f64::consts::TAU;
                    let p = ecran(
                        l.x as f64 + t.cos() * l.rayon as f64,
                        l.z as f64 + t.sin() * l.rayon as f64,
                    );
                    let _ = canvas.fill([p[0] - 1.0, p[1] - 1.0, 2.0, 2.0], 0xC000_0000 | couleur);
                }
            }
            for l in &c.lieux {
                let p = ecran(l.x as f64, l.z as f64);
                let taille = if zoom >= 1.0 { 14.0 } else { 11.0 };
                let teinte = if l.connu { 0xFFFF_FFFF } else { 0x88FF_FFFF };
                if let Some(id) = icone(&l.genre) {
                    let _ = canvas.texture(
                        &id,
                        [p[0] - taille / 2.0, p[1] - taille / 2.0, taille, taille],
                        GuiBlitRegion::new([0.0, 0.0], [16, 16], [16, 16]),
                        teinte,
                    );
                }
                if zoom >= 0.75 || l.genre == "capitale" {
                    let nom = Text::literal(l.nom.clone());
                    let w = l.nom.chars().count() as f32 * 5.5;
                    let _ = canvas.text(
                        &nom,
                        [p[0] - w / 2.0, p[1] + taille / 2.0 + 1.0],
                        ENCRE,
                        false,
                    );
                }
                if dans([p[0] - 8.0, p[1] - 8.0, 16.0, 16.0], souris) {
                    let mut lignes = vec![nom_genre(&l.genre).to_string()];
                    if !l.connu {
                        lignes.push("(non découvert)".to_string());
                    }
                    if !l.description.is_empty() {
                        lignes.push(l.description.clone());
                    }
                    survol = Some((l.nom.clone(), lignes));
                }
            }
            for e in &c.epingles {
                let p = ecran(e.x as f64 + 0.5, e.z as f64 + 0.5);
                let _ = canvas.fill([p[0] - 0.5, p[1] - 6.0, 1.0, 6.0], 0xFF3B2F22);
                let _ = canvas.fill([p[0] - 2.5, p[1] - 9.0, 5.0, 4.0], 0xFFB0302A);
                let _ = canvas.fill([p[0] - 1.5, p[1] - 8.0, 1.0, 1.0], 0xFFF0B0A0);
                if dans([p[0] - 4.0, p[1] - 10.0, 8.0, 11.0], souris) {
                    survol = Some((
                        "Note".to_string(),
                        vec![e.note.clone(), "Clic droit : retirer".to_string()],
                    ));
                }
            }
            for m in &c.clan {
                let p = ecran(m.x as f64, m.z as f64);
                let _ = canvas.fill([p[0] - 2.5, p[1] - 2.5, 5.0, 5.0], 0xFF22324E);
                let _ = canvas.fill([p[0] - 1.5, p[1] - 1.5, 3.0, 3.0], 0xFF6F8FC9);
                if dans([p[0] - 4.0, p[1] - 4.0, 8.0, 8.0], souris) {
                    survol = Some((m.nom.clone(), vec!["Membre de votre clan".to_string()]));
                }
            }
            let p = ecran(moi[0], moi[1]);
            let (s, co) = moi[2].to_radians().sin_cos();
            for k in 0..6 {
                let d = k as f64;
                let q = [p[0] - (s * d) as f32, p[1] + (co * d) as f32];
                let e = (6 - k) as f32 * 0.6;
                let _ = canvas.fill(
                    [q[0] - e / 2.0, q[1] - e / 2.0, e.max(1.0), e.max(1.0)],
                    0xFF8E2F25,
                );
            }
            let _ = canvas.fill([p[0] - 2.5, p[1] - 2.5, 5.0, 5.0], 0xFF3B2F22);
            let _ = canvas.fill([p[0] - 1.5, p[1] - 1.5, 3.0, 3.0], 0xFFE2552C);
            Ok(())
        })
    });
    let aide = if c.mj {
        "Glisser : déplacer · Molette : zoom · Clic droit : épingle · Vous voyez tous les lieux (MJ)"
    } else {
        "Glisser : déplacer · Molette : zoom · Clic droit : poser ou retirer une épingle"
    };
    draw.text(aide, [zone[0], zone[1] + zone[3] + 6.0], ENCRE_PALE, false);
    if let Some((x, z, texte)) = &vue.saisie {
        let p = ecran(*x as f64 + 0.5, *z as f64 + 0.5);
        let boite = [p[0] - 70.0, p[1] + 6.0, 140.0, 30.0];
        charte::encart(draw, boite);
        draw.text(
            "Note de l'épingle :",
            [boite[0] + 5.0, boite[1] + 4.0],
            ENCRE_DOUCE,
            false,
        );
        let curseur = if std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
            % 1000
            < 500
        {
            "_"
        } else {
            ""
        };
        draw.text(
            &format!("{texte}{curseur}"),
            [boite[0] + 5.0, boite[1] + 16.0],
            ENCRE,
            false,
        );
    } else if let Some((titre, lignes)) = survol {
        let mut texte: Vec<String> = Vec::new();
        for l in &lignes {
            texte.extend(crate::couper(&*draw, l, 180.0));
        }
        let w = texte
            .iter()
            .map(|l| draw.text_width(l))
            .fold(draw.text_width(&titre), f32::max)
            + 10.0;
        let h = 16.0 + texte.len() as f32 * 10.0;
        let x = (souris[0] + 10.0).min(largeur - w - 4.0);
        let y = (souris[1] + 10.0).min(hauteur - h - 4.0);
        charte::encart(draw, [x, y, w, h]);
        draw.text(&titre, [x + 5.0, y + 4.0], ROUGE, false);
        for (i, l) in texte.iter().enumerate() {
            draw.text(l, [x + 5.0, y + 15.0 + i as f32 * 10.0], ENCRE_DOUCE, false);
        }
    }
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let souris = event.screen.mouse;
    let mut vue = VUE.lock().unwrap();
    let Some(vue) = vue.as_mut() else {
        return Flow::Continue;
    };
    if dans(vue.fermer, souris) {
        A_FERMER.store(true, Ordering::Relaxed);
        return Flow::Cancel;
    }
    if vue.saisie.is_some() {
        return Flow::Cancel;
    }
    if event.button == 1 && dans(vue.zone, souris) {
        let (x, z) = (
            vue.souris_monde[0].floor() as i32,
            vue.souris_monde[1].floor() as i32,
        );
        let c = CLIENT.lock().unwrap();
        let seuil = (6.0 / vue.zoom).max(2.0);
        if let Some(e) = c
            .epingles
            .iter()
            .find(|e| ((e.x - x) as f64).hypot((e.z - z) as f64) <= seuil)
        {
            ENVOIS.lock().unwrap().push(ActionCarte {
                genre: 1,
                x: e.x,
                z: e.z,
                note: String::new(),
            });
        } else {
            vue.saisie = Some((x, z, String::new()));
        }
    }
    Flow::Cancel
}

pub fn glisser(event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>) -> Flow {
    if let Some(vue) = VUE.lock().unwrap().as_mut() {
        vue.centre[0] -= event.delta[0] as f64 / vue.zoom;
        vue.centre[1] -= event.delta[1] as f64 / vue.zoom;
    }
    Flow::Cancel
}

pub fn molette(event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>) -> Flow {
    if let Some(vue) = VUE.lock().unwrap().as_mut() {
        let avant = vue.souris_monde;
        let k = if event.scroll[1] > 0.0 { 1.25 } else { 0.8 };
        vue.zoom = (vue.zoom * k).clamp(0.125, 6.0);
        vue.centre[0] = avant[0] - (avant[0] - vue.centre[0]) / k;
        vue.centre[1] = avant[1] - (avant[1] - vue.centre[1]) / k;
    }
    Flow::Cancel
}

pub fn caractere(event: &mut mod_api::ScreenCharTypedPreEvent<'_>) -> Flow {
    if let Some(vue) = VUE.lock().unwrap().as_mut()
        && let Some((_, _, texte)) = vue.saisie.as_mut()
        && !event.c.is_control()
        && texte.chars().count() < 40
    {
        texte.push(event.c);
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let cle = event.key.trim_start_matches("key.keyboard.");
    let mut vue = VUE.lock().unwrap();
    let Some(vue) = vue.as_mut() else {
        return Flow::Cancel;
    };
    if let Some((x, z, texte)) = vue.saisie.as_mut() {
        match cle {
            "escape" => vue.saisie = None,
            "enter" | "keypad.enter" => {
                if !texte.trim().is_empty() {
                    ENVOIS.lock().unwrap().push(ActionCarte {
                        genre: 0,
                        x: *x,
                        z: *z,
                        note: texte.trim().to_string(),
                    });
                }
                vue.saisie = None;
            }
            "backspace" => {
                texte.pop();
            }
            _ => {}
        }
        return Flow::Cancel;
    }
    if matches!(cle, "escape" | "e") {
        A_FERMER.store(true, Ordering::Relaxed);
    }
    Flow::Cancel
}























pub fn recevoir_action(_: ActionCarte, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}






