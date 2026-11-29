use crate::stockage::{ConfigPath, Fichiers};
use crate::charte::{BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE, VERT};
use crate::metiers;
use mod_api::{
    HostSide,
    BlockState, BlockUpdateFlags, ClientHost, HostTransaction, Identifier, ItemStack, LevelRef, ParticleKey,
    ParticleOptions, PlayerRef, ServerHost, SoundSource,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

const SURCHAUFFE: f32 = 985.0;

pub struct Metal {
    pub id: &'static str,
    pub nom: &'static str,
    pub point: f32,
    pub rang: u8,
    pub lingot: &'static str,
}

pub const METAUX: [Metal; 7] = [
    Metal { id: "mythril_argent", nom: "Mythril-argent", point: 880.0, rang: 2, lingot: "hystoria:lingot_mythril_argent" },
    Metal { id: "mythril", nom: "Mythril", point: 900.0, rang: 2, lingot: "hystoria:lingot_mythril" },
    Metal { id: "acier_trempe", nom: "Acier trempé", point: 900.0, rang: 1, lingot: "hystoria:lingot_acier_trempe" },
    Metal { id: "electrum", nom: "Électrum", point: 640.0, rang: 1, lingot: "hystoria:lingot_electrum" },
    Metal { id: "argent", nom: "Argent", point: 600.0, rang: 0, lingot: "hystoria:lingot_argent" },
    Metal { id: "or", nom: "Or", point: 665.0, rang: 0, lingot: "minecraft:gold_ingot" },
    Metal { id: "fer", nom: "Fer", point: 880.0, rang: 0, lingot: "minecraft:iron_ingot" },
];

const ENTREES: [(&str, &str); 11] = [
    ("hystoria:argent_brut", "argent"),
    ("hystoria:lingot_argent", "argent"),
    ("hystoria:mythril", "mythril"),
    ("hystoria:lingot_mythril", "mythril"),
    ("minecraft:raw_gold", "or"),
    ("minecraft:gold_ingot", "or"),
    ("minecraft:raw_iron", "fer"),
    ("minecraft:iron_ingot", "fer"),
    ("hystoria:lingot_electrum", "electrum"),
    ("hystoria:lingot_acier_trempe", "acier_trempe"),
    ("hystoria:lingot_mythril_argent", "mythril_argent"),
];

const COMBUSTIBLES: [(&str, u32); 3] = [("minecraft:coal", 1600), ("minecraft:charcoal", 1600), ("minecraft:coal_block", 16000)];

pub fn metal(id: &str) -> Option<&'static Metal> {
    METAUX.iter().find(|m| m.id == id)
}

fn coulable(m: &Metal) -> bool {
    m.lingot.starts_with("hystoria:")
}

fn ustensile(forme: usize) -> bool {
    matches!(FORMES.get(forme).map(|f| f.0), Some("poele" | "marmite"))
}

fn coulable_avec(m: &Metal, forme: Option<usize>) -> bool {
    match forme {
        Some(f) if ustensile(f) => m.id == "fer",
        _ => coulable(m),
    }
}

fn entree(id: &str) -> Option<&'static Metal> {
    ENTREES.iter().find(|(e, _)| *e == id).and_then(|(_, m)| metal(m))
}

fn combustible(id: &str) -> Option<u32> {
    COMBUSTIBLES.iter().find(|(e, _)| *e == id).map(|(_, v)| *v)
}



pub const FORMES: [(&str, u32); 12] = [
    ("lame_epee", 2),
    ("tete_pioche", 3),
    ("tete_hache", 3),
    ("tete_pelle", 1),
    ("tete_houe", 2),
    ("plaque_casque", 5),
    ("plaque_plastron", 8),
    ("plaque_jambieres", 7),
    ("plaque_bottes", 4),
    ("lame_couteau", 1),
    ("poele", 3),
    ("marmite", 6),
];

fn forme_de(id: Option<&str>) -> Option<(usize, &'static str, u32)> {
    let f = id?.strip_prefix("hystoria:moule_")?;
    FORMES.iter().enumerate().find(|(_, (n, _))| *n == f).map(|(i, (n, m))| (i, *n, *m))
}


pub static PARTICULES: OnceLock<[ParticleKey; 4]> = OnceLock::new();
const DECALAGES: [(&str, f32, f32); 10] = [
    ("lame_epee", -1.0, 2.0),
    ("tete_pioche", -2.0, 1.0),
    ("tete_hache", -2.0, 3.0),
    ("tete_pelle", -4.0, 2.0),
    ("tete_houe", -2.0, 4.0),
    ("plaque_casque", 0.0, 1.0),
    ("plaque_plastron", 0.0, 0.0),
    ("plaque_jambieres", 0.0, 0.0),
    ("plaque_bottes", 0.0, 0.0),
    ("lame_couteau", 0.0, 0.0),
];



fn vecteur(f: &str) -> [i32; 3] {
    match f {
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "east" => [1, 0, 0],
        _ => [-1, 0, 0],
    }
}







fn id_de(etat: &str) -> &str {
    etat.split('[').next().unwrap_or_default()
}

fn propriete<'a>(etat: &'a str, nom: &str) -> Option<&'a str> {
    let props = etat.split_once('[')?.1.trim_end_matches(']');
    props.split(',').find_map(|kv| kv.split_once('=').filter(|(k, _)| *k == nom).map(|(_, v)| v))
}





















fn vue_client(nbt: &mod_api::Compound) -> mod_api::Compound {
    let mut c = mod_api::Compound::new();
    c.insert("Vue".into(), nbt.get(&"Vue".into()).cloned().unwrap_or(mod_api::Tag::List(Vec::new())));
    if let Some(v) = nbt.get(&"Cheminee".into()) {
        c.insert("Cheminee".into(), v.clone());
    }
    c
}

fn objets_vus(host: &dyn ClientHost, nbt: &mod_api::Compound) -> Vec<(i32, ItemStack)> {
    let Some(mod_api::Tag::List(liste)) = nbt.get(&"Vue".into()) else {
        return Vec::new();
    };
    liste
        .iter()
        .filter_map(|t| {
            let mod_api::Tag::Compound(c) = t else {
                return None;
            };
            let place = match c.get(&"Slot".into()) {
                Some(mod_api::Tag::Byte(b)) => *b as i32,
                _ => 0,
            };
            ItemStack::from_nbt(host, c).map(|s| (place, s))
        })
        .collect()
}

fn angle_de(host: &dyn ClientHost, etat: BlockState) -> f32 {
    match host.block_state_string(etat).and_then(|t| propriete(&t, "facing").map(str::to_string)).as_deref() {
        Some("east") => -90.0,
        Some("south") => -180.0,
        Some("west") => -270.0,
        _ => 0.0,
    }
}

const AMBIANTE: i32 = 20;

fn metal_de_forge(id: &str) -> bool {
    entree(id).is_some()
}

fn entier(c: &mod_api::Compound, cle: &str, defaut: i32) -> i32 {
    match c.get(&cle.into()) {
        Some(mod_api::Tag::Int(v)) => *v,
        _ => defaut,
    }
}

fn metaux_de(c: &mod_api::Compound) -> Vec<mod_api::Compound> {
    match c.get(&"Metaux".into()) {
        Some(mod_api::Tag::List(l)) => l.iter().filter_map(|t| if let mod_api::Tag::Compound(m) = t { Some(m.clone()) } else { None }).collect(),
        _ => Vec::new(),
    }
}

fn place_de(m: &mod_api::Compound) -> i32 {
    match m.get(&"Slot".into()) {
        Some(mod_api::Tag::Byte(b)) => *b as i32,
        _ => 0,
    }
}






static CHAUD: LazyLock<Mutex<std::collections::HashMap<[i32; 3], (i32, Vec<(i32, i32, String)>)>>> = LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

fn teinte_metal(t: i32) -> u32 {
    let mel = |a: u32, b: u32, k: f32| {
        let c = |s: u32| ((a >> s & 0xFF) as f32 + (((b >> s & 0xFF) as f32) - ((a >> s & 0xFF) as f32)) * k).round() as u32;
        (c(16) << 16) | (c(8) << 8) | c(0)
    };
    match t {
        ..=350 => 0xFFFFFF,
        351..=800 => mel(0xFFFFFF, 0xFF7A26, (t - 350) as f32 / 450.0),
        801..=1100 => mel(0xFF7A26, 0xFFE45A, (t - 800) as f32 / 300.0),
        _ => 0xFFE45A,
    }
}

const PLACES: [[f32; 2]; 4] = [[4.5, 4.5], [4.5, 11.5], [11.5, 4.5], [11.5, 11.5]];

pub struct EcranHauteForge;

#[mod_api::sunrise_part]
impl mod_api::BlockPart for EcranHauteForge {}

#[mod_api::sunrise_part]
impl mod_api::BlockEntityPart for EcranHauteForge {
    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<mod_api::Compound> {
        let nbt = event.entity.nbt();
        let mut c = mod_api::Compound::new();
        for cle in ["Metaux", "Chaleur"] {
            if let Some(v) = nbt.get(&cle.into()) {
                c.insert(cle.into(), v.clone());
            }
        }
        Some(c)
    }


    fn block_entity_client_tick(&self, event: &mut mod_api::BlockEntityClientTickEvent<'_>) {
        let Some((p, chaleur, metaux, etat)) = event.subject.with_view(|v| {
            let n = v.nbt();
            (v.position(), entier(n, "Chaleur", AMBIANTE), metaux_de(n).iter().map(|m| (place_de(m), entier(m, "T", AMBIANTE), nom_metal(m))).collect::<Vec<_>>(), v.state())
        }) else {
            return;
        };
        {
            let mut chaud = CHAUD.lock().unwrap();
            if chaud.len() > 256 {
                chaud.clear();
            }
            chaud.insert(p, (chaleur, metaux));
        }
        let host = event.subject.host();
        let allume = host.block_state_string(etat).is_some_and(|t| propriete(&t, "allume") == Some("true"));
        let Some(k) = PARTICULES.get().filter(|_| allume) else {
            return;
        };
        let tour = {
            let mut tours = TOURS.lock().unwrap();
            if tours.len() > 256 {
                tours.clear();
            }
            let t = tours.entry(p).or_insert((p[0] ^ p[2]) as u32);
            *t = t.wrapping_add(1);
            *t
        };
        if !tour.is_multiple_of(4) {
            return;
        }
        let alea = |n: u32| ((tour.wrapping_mul(2654435761).wrapping_add(n * 40503) >> 8) % 1000) as f64 / 1000.0 - 0.5;
        let at = [p[0] as f64 + 0.5 + alea(1) * 0.3, p[1] as f64 + 3.8, p[2] as f64 + 0.5 + alea(2) * 0.3];
        let _ = host.add_particle(&ParticleOptions::simple(k[0]), at, [0.0, 0.07, 0.0]);
        if chaleur >= 600 {
            let _ = host.add_particle(&ParticleOptions::simple(k[3]), at, [alea(3) * 0.02, 0.04, alea(4) * 0.02]);
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, ev: &mut mod_api::BlockEntitySubmitEvent<'_>) {
        let angle = match host.block_state_string(ev.state).and_then(|t| propriete(&t, "facing").map(str::to_string)).as_deref() {
            Some("north") => 90.0,
            Some("east") => 180.0,
            Some("south") => 270.0,
            _ => 0.0,
        };
        let metaux = metaux_de(ev.entity.nbt());
        let chaleur = entier(ev.entity.nbt(), "Chaleur", AMBIANTE);
        let draw = &mut *ev.draw;
        let (dx, dz) = match host.block_state_string(ev.state).and_then(|t| propriete(&t, "facing").map(str::to_string)).as_deref() {
            Some("north") => (0.0, -1.0),
            Some("east") => (1.0, 0.0),
            Some("south") => (0.0, 1.0),
            _ => (-1.0, 0.0),
        };
        draw.push();
        draw.translate([0.5, 0.0, 0.5]);
        draw.rotate_about([0.0, 1.0, 0.0], -angle, [0.0; 3]);
        if chaleur > 150 {
            rougeoyer(draw, chaleur);
        }
        for m in &metaux {
            let Some(place) = PLACES.get(place_de(m) as usize) else {
                continue;
            };
            let Some(pile) = ItemStack::from_nbt(host, m) else {
                continue;
            };
            let t = entier(m, "T", AMBIANTE);
            let id = pile.item().id(host).map(|i| i.to_string()).unwrap_or_default();
            let sprite = id.replacen(':', ":item/", 1);
            let (x, z) = ((place[0] - 8.0) / 16.0, (place[1] - 8.0) / 16.0);
            if t > 500 {
                draw.unlit(true);
            } else {
                draw.level_light();
            }
            let brut = !(id.contains("lingot") || id.contains("ingot"));
            let fait = dessiner_metal(draw, &sprite, [x, 16.05 / 16.0, z], brut, 1.0, teinte_metal(t));
            if !fait {
                draw.push();
                draw.translate([x, 16.7 / 16.0, z]);
                draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
                draw.scale([0.4; 3]);
                draw.item(&pile, mod_api::ItemDisplayContext::Fixed, None, place_de(m));
                draw.pop();
            }
            draw.unlit(false);
        }
        draw.pop();
        if !onde(draw, [0.5 + dx * 0.1, 1.0, 0.5 + dz * 0.1], 0.85, 2.2, chaleur - 150) {
            draw.keep();
        }
    }
}

static TOURS: LazyLock<Mutex<std::collections::HashMap<[i32; 3], u32>>> = LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

static CHALEUR: Mutex<Option<mod_api::ModelRef>> = Mutex::new(None);

pub fn charger_chaleur(host: &dyn ClientHost) {
    *CHALEUR.lock().unwrap() = Identifier::parse("hystoria:block/chaleur").ok().and_then(|id| host.render_assets().model(&id).ok());
}

fn onde(draw: &mut dyn mod_api::BlockEntityDrawContext, centre: [f32; 3], largeur: f32, hauteur: f32, t: i32) -> bool {
    if t < 300 {
        return false;
    }
    let Some(modele) = *CHALEUR.lock().unwrap() else {
        return false;
    };
    let k = ((t - 300) as f32 / 700.0).clamp(0.0, 1.0);
    let c = |a: f32, b: f32| (a + (b - a) * k).round() as u32;
    let teinte = 0xFF000000 | (255 << 16) | (c(165.0, 225.0) << 8) | c(105.0, 165.0);
    let rubans = 2 + (k * 3.0).round() as usize;
    let temps = draw.animation_time() as f32;
    let yaw = draw.view().camera.yaw;
    draw.unlit(true);
    for i in 0..rubans {
        let f = i as f32;
        let u = if rubans > 1 { f / (rubans - 1) as f32 - 0.5 } else { 0.0 };
        let balance = (temps * (0.045 + 0.013 * f) + f * 1.7).sin() * 0.07 * largeur;
        let h = hauteur * (0.6 + 0.4 * k) * (0.8 + 0.2 * (f * 2.3).sin().abs());
        let l = largeur / rubans as f32 * 1.7;
        draw.push();
        draw.translate(centre);
        draw.rotate_about([0.0, 1.0, 0.0], -yaw, [0.0; 3]);
        draw.translate([u * largeur * 0.6 + balance, 0.05 * (f * 3.1).sin(), 0.01 * f]);
        draw.rotate_about([0.0, 0.0, 1.0], (temps * (0.03 + 0.01 * f) + f).sin() * 4.0, [0.0; 3]);
        draw.scale([if i % 2 == 0 { l } else { -l }, h, 1.0]);
        draw.translate([-0.5, 0.0, -0.5]);
        let _ = draw.model(modele, teinte);
        draw.pop();
    }
    draw.unlit(false);
    true
}

fn rougeoyer(draw: &mut dyn mod_api::BlockEntityDrawContext, chaleur: i32) {
    let k = ((chaleur - 150) as f32 / 850.0).clamp(0.0, 1.0);
    let c = |a: f32, b: f32| (a + (b - a) * k).round() as u32;
    let teinte = (c(90.0, 255.0) << 16) | (c(22.0, 110.0) << 8) | c(10.0, 40.0);
    let px = |v: f32| v / 16.0 - 0.5;
    let (x0, x1, z0, z1, y0, y1) = (-16.0, 15.7, -3.7, 19.7, 16.3, 47.0);
    draw.unlit(true);
    let mut pave = |coin: &dyn Fn(f32, f32) -> [f32; 3], a: (f32, f32), b: (f32, f32)| {
        let mut u = a.0;
        while u < a.1 {
            let u1 = (u + 16.0).min(a.1);
            let mut v = b.0;
            while v < b.1 {
                let v1 = (v + 16.0).min(b.1);
                let _ = draw.quad("hystoria:block/atelier_pierre", [coin(u, v1), coin(u, v), coin(u1, v), coin(u1, v1)], [0.0, 16.0 - (v1 - v), u1 - u, 16.0], teinte);
                v = v1;
            }
            u = u1;
        }
    };
    pave(&|z, y| [px(x1), y / 16.0, px(z)], (z0, z1), (y0, y1));
    pave(&|x, y| [px(x), y / 16.0, px(z0)], (x0, x1), (y0, y1));
    pave(&|x, y| [px(x1 + x0 - x), y / 16.0, px(z1)], (x0, x1), (y0, y1));
    pave(&|x, z| [px(x), y0 / 16.0, px(z0 + z1 - z)], (x0, x1), (z0, z1));
    pave(&|x, z| [px(x), (y1 - 0.3) / 16.0, px(z)], (x0, x1), (z0, z1));
    draw.unlit(false);
}

pub fn regard(host: &dyn ClientHost, pos: [i32; 3], etat: BlockState) -> Option<(String, Vec<(String, u32)>)> {
    let t = host.block_state_string(etat)?;
    let v = |n: &str| match propriete(&t, n).unwrap_or("z") {
        "m2" => -2,
        "m1" => -1,
        "p1" => 1,
        "p2" => 2,
        _ => 0,
    };
    let mut m = match id_de(&t) {
        "hystoria:partie" => [pos[0] - v("dx"), pos[1] - v("dy"), pos[2] - v("dz")],
        _ => pos,
    };
    let chaud = CHAUD.lock().unwrap();
    let (chaleur, metaux) = match chaud.get(&m) {
        Some(c) => c.clone(),
        None => {
            m[1] -= 2;
            chaud.get(&m)?.clone()
        }
    };
    drop(chaud);
    let mut lignes = vec![(format!("Foyer : {chaleur} °C"), 0xFF000000 | couleur_texte(chaleur))];
    let mut metaux = metaux;
    metaux.sort();
    for (_, tm, nom) in metaux {
        lignes.push((format!("{nom} : {tm} °C"), 0xFF000000 | couleur_texte(tm)));
    }
    Some(("Haute forge".to_string(), lignes))
}

fn nom_metal(m: &mod_api::Compound) -> String {
    texte_de(m, "Metal")
        .and_then(|id| metal(&id))
        .or_else(|| texte_de(m, "id").and_then(|id| entree(&id)))
        .map_or_else(|| "Métal".to_string(), |mt| mt.nom.to_string())
}

fn couleur_texte(t: i32) -> u32 {
    match t {
        ..=350 => ENCRE_DOUCE & 0xFFFFFF,
        351..=800 => 0xB4561E,
        _ => 0xC79A1C,
    }
}












pub struct PartForge;

#[mod_api::sunrise_part]
impl mod_api::BlockPart for PartForge {

}


pub fn enregistrer(r: &mut dyn mod_api::Registrar) {
    for bloc in ["hystoria:fourneau", "hystoria:partie", "hystoria:soufflet", "hystoria:table_coulee", "hystoria:cheminee", "hystoria:haute_forge", "hystoria:haute_forge_haut", ENCLUME, BAC] {
        let k = r.block_key(bloc);
        r.block_part(k, PartForge);
    }
    let e = r.block_entity_type("enclume").blocks(&["enclume"]).build();
    if let Err(err) = r.block_entity_part(&e, EcranEnclume) {
        log::error!("Hystoria: enclume sans rendu : {err:?}");
    }
    let t = r.block_entity_type("haute_forge").blocks(&["haute_forge"]).build();
    if let Err(e) = r.block_entity_part(&t, EcranHauteForge) {
        log::error!("Hystoria: haute forge sans rendu : {e:?}");
    }
    let k = r.block_key("hystoria:fourneau");
    let mut faces: [Vec<usize>; 6] = Default::default();
    faces[1] = (1..3).collect();
    for f in faces.iter_mut().skip(2) {
        *f = vec![0];
    }
    r.block_container(&k, mod_api::ModContainer { slots: 3, faces, inputs: (0..3).collect(), outputs: Vec::new(), insert_rules: Vec::new(), menu: Some("hystoria:fourneau".into()) });
    let t = r.block_entity_type("fourneau").blocks(&["fourneau"]).build();
    if let Err(e) = r.block_entity_part(&t, EcranFourneau) {
        log::error!("Hystoria: fourneau sans écran : {e:?}");
    }
    r.menu_part("hystoria:fourneau", ReglesFourneau);
    if let Err(e) = r.register_menu_screen("hystoria:fourneau", std::sync::Arc::new(|_: &dyn ClientHost, _: mod_api::MenuScreenOpen<'_>| Some(ecran_fourneau()))) {
        log::error!("Hystoria: écran du fourneau refusé : {e}");
    }
    let k = r.block_key("hystoria:table_coulee");
    r.block_container(&k, mod_api::ModContainer { slots: 2, faces: Default::default(), inputs: Vec::new(), outputs: Vec::new(), insert_rules: Vec::new(), menu: Some("hystoria:table_coulee".into()) });
    let t = r.block_entity_type("table_coulee").blocks(&["table_coulee"]).build();
    if let Err(e) = r.block_entity_part(&t, EcranTable) {
        log::error!("Hystoria: table sans écran : {e:?}");
    }
    r.menu_part("hystoria:table_coulee", ReglesTable);
    if let Err(e) = r.register_menu_screen("hystoria:table_coulee", std::sync::Arc::new(|_: &dyn ClientHost, _: mod_api::MenuScreenOpen<'_>| Some(ecran_table()))) {
        log::error!("Hystoria: écran de la table refusé : {e}");
    }
}

struct ReglesTable;

#[mod_api::sunrise_part]
impl mod_api::MenuPart for ReglesTable {
    fn menu_slot_rules(&self, host: &dyn mod_api::Host, event: &mut mod_api::MenuSlotRulesEvent<'_>) {
        if event.container != mod_api::MenuContainer::Main || event.slot >= 2 {
            return;
        }
        let id = event.stack.item().id(host).unwrap_or_default().to_string();
        event.may_place &= event.slot == 0 && forme_de(Some(&id)).is_some();
    }

    fn menu_button_valid(&self, _: &dyn mod_api::Host, event: &mut mod_api::MenuButtonValidEvent<'_>) -> mod_api::Flow {
        if (10..17).contains(&event.id) { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

}

const TL: f32 = 190.0;
const TH: f32 = 204.0;
const T_INV_Y: f32 = 122.0;
const T_INV_X: f32 = 14.0;
const T_MOULE: [f32; 2] = [14.0, 36.0];
const T_PIECE: [f32; 2] = [14.0, 76.0];
const NOMS_FORMES: [&str; 12] = ["lame d'épée", "tête de pioche", "tête de hache", "tête de pelle", "tête de houe", "casque", "plastron", "jambières", "bottes", "lame de couteau", "poêle", "marmite"];

fn lignes_table(data: &[i32]) -> Vec<(usize, i32)> {
    METAUX.iter().enumerate().map(|(k, _)| (k, data.get(1 + k).copied().unwrap_or(0))).filter(|(_, n)| *n > 0).take(5).collect()
}

fn bouton_table(rang: usize) -> [f32; 4] {
    [140.0, 35.0 + rang as f32 * 15.0, 40.0, 12.0]
}

struct EcranTable;

#[mod_api::sunrise_part]
impl mod_api::BlockPart for EcranTable {}

#[mod_api::sunrise_part]
impl mod_api::BlockEntityPart for EcranTable {
    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<mod_api::Compound> {
        Some(vue_client(event.entity.nbt()))
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, ev: &mut mod_api::BlockEntitySubmitEvent<'_>) {
        let angle = angle_de(host, ev.state);
        let objets = objets_vus(host, ev.entity.nbt());
        let draw = &mut *ev.draw;
        for (place, s) in &objets {
            draw.push();
            draw.translate([0.5, if *place == 0 { 0.315 } else { 0.33 }, 0.5]);
            draw.rotate_about([0.0, 1.0, 0.0], angle, [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
            draw.scale([0.75; 3]);
            if *place == 1 {
                let id = s.item().id(host).unwrap_or_default().to_string();
                let nom = id.split_once(':').map_or(id.as_str(), |(_, n)| n);
                if let Some((_, dx, dy)) = DECALAGES.iter().find(|(f, _, _)| nom.starts_with(f)) {
                    draw.translate([-dx / 16.0, -dy / 16.0, 0.0]);
                }
            }
            draw.item(s, mod_api::ItemDisplayContext::Fixed, None, *place);
            draw.pop();
        }
        draw.keep();
    }
}

struct ReglesFourneau;

#[mod_api::sunrise_part]
impl mod_api::MenuPart for ReglesFourneau {
    fn menu_slot_rules(&self, host: &dyn mod_api::Host, event: &mut mod_api::MenuSlotRulesEvent<'_>) {
        if event.container != mod_api::MenuContainer::Main || event.slot >= 3 {
            return;
        }
        let id = event.stack.item().id(host).unwrap_or_default().to_string();
        event.may_place &= if event.slot == 0 { combustible(&id).is_some() } else { entree(&id).is_some() };
    }

    fn menu_button_valid(&self, _: &dyn mod_api::Host, event: &mut mod_api::MenuButtonValidEvent<'_>) -> mod_api::Flow {
        if event.id == 1 { mod_api::Flow::Cancel } else { mod_api::Flow::Continue }
    }

}

const SL: f32 = 210.0;
const SH: f32 = 206.0;
const INV_Y: f32 = 124.0;
const INV_X: f32 = 24.0;
const FUEL: [f32; 2] = [40.0, 76.0];
const CREUSET_X: f32 = 112.0;
const CREUSET_Y: f32 = 32.0;
const BOUTON: [f32; 4] = [36.0, 100.0, 62.0, 14.0];

struct EcranFourneau;

#[mod_api::sunrise_part]
impl mod_api::BlockPart for EcranFourneau {}

fn couleur_chaleur(c: f32) -> u32 {
    let stops: [(f32, [f32; 3]); 6] = [
        (0.0, [60.0, 52.0, 48.0]),
        (300.0, [140.0, 36.0, 18.0]),
        (600.0, [220.0, 90.0, 20.0]),
        (800.0, [250.0, 170.0, 40.0]),
        (950.0, [255.0, 235.0, 150.0]),
        (1000.0, [255.0, 255.0, 240.0]),
    ];
    let mut a = stops[0];
    for s in stops {
        if c >= s.0 {
            a = s;
        } else {
            let t = (c - a.0) / (s.0 - a.0);
            let k = |i: usize| (a.1[i] + (s.1[i] - a.1[i]) * t) as u32;
            return 0xFF00_0000 | (k(0) << 16) | (k(1) << 8) | k(2);
        }
    }
    0xFFFFFFF0
}

pub(crate) fn papier(draw: &mut dyn mod_api::DrawContext, [x, y, l, h]: [f32; 4]) {
    draw.fill([x, y, l, h], 0xFF8C7653);
    draw.fill([x + 1.0, y + 1.0, l - 2.0, h - 2.0], 0xFFEADDC2);
    draw.fill([x + 2.0, y + 2.0, l - 4.0, 1.0], 0xFFF6EEDC);
}

pub(crate) fn case(draw: &mut dyn mod_api::DrawContext, [x, y]: [f32; 2]) {
    draw.fill([x - 1.0, y - 1.0, 18.0, 18.0], 0xFF8C7653);
    draw.fill([x, y, 16.0, 16.0], 0xFFC9B892);
}

#[mod_api::sunrise_part]
impl mod_api::BlockEntityPart for EcranFourneau {
    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<mod_api::Compound> {
        Some(vue_client(event.entity.nbt()))
    }

    fn block_entity_client_tick(&self, event: &mut mod_api::BlockEntityClientTickEvent<'_>) {
        let Some(k) = PARTICULES.get() else {
            return;
        };
        let Some((etat, p, cheminee)) = event.subject.with_view(|v| (v.state(), v.position(), matches!(v.nbt().get(&"Cheminee".into()), Some(mod_api::Tag::Byte(1))))) else {
            return;
        };
        let host = event.subject.host();
        let Some(t) = host.block_state_string(etat) else {
            return;
        };
        let chaleur: u32 = propriete(&t, "chaleur").and_then(|c| c.parse().ok()).unwrap_or(0);
        if chaleur == 0 {
            return;
        }
        let tour = {
            let mut tours = TOURS.lock().unwrap();
            if tours.len() > 256 {
                tours.clear();
            }
            let t = tours.entry(p).or_insert((p[0] ^ p[2]) as u32);
            *t = t.wrapping_add(1);
            *t
        };
        if tour % (8 - chaleur.min(4)) != 0 {
            return;
        }
        let v = vecteur(propriete(&t, "facing").unwrap_or("north"));
        let (base, hauteur) = if cheminee { ([p[0] - v[0], p[2] - v[2]], 4.05) } else { ([p[0], p[2]], 2.1) };
        let alea = |n: u32| ((tour.wrapping_mul(2654435761).wrapping_add(n * 40503) >> 8) % 1000) as f64 / 1000.0 - 0.5;
        let at = [base[0] as f64 + 0.5 + alea(1) * 0.3, p[1] as f64 + hauteur, base[1] as f64 + 0.5 + alea(2) * 0.3];
        let _ = host.add_particle(&ParticleOptions::simple(k[0]), at, [0.0, 0.07, 0.0]);
        if chaleur >= 3 {
            let _ = host.add_particle(&ParticleOptions::simple(k[3]), at, [alea(3) * 0.02, 0.04, alea(4) * 0.02]);
        }
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, ev: &mut mod_api::BlockEntitySubmitEvent<'_>) {
        let angle = angle_de(host, ev.state);
        let objets = objets_vus(host, ev.entity.nbt());
        let draw = &mut *ev.draw;
        for (place, s) in &objets {
            draw.push();
            draw.translate([0.5, 0.33, 0.5]);
            draw.rotate_about([0.0, 1.0, 0.0], angle, [0.0; 3]);
            draw.translate([if *place == 0 { -0.2 } else { 0.2 }, 0.0, 0.0]);
            draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
            draw.scale([0.4; 3]);
            draw.item(s, mod_api::ItemDisplayContext::Fixed, None, *place);
            draw.pop();
        }
        draw.keep();
    }
}

fn case_ecran(position: [f32; 2]) -> Option<mod_api::ScreenSlot> {
    Some(mod_api::ScreenSlot { position, no_item_icon: None })
}

fn ecran_table() -> mod_api::MenuScreen {
    let disposition = mod_api::MenuScreenLayout {
        width: TL,
        height: TH,
        slots: vec![case_ecran(T_MOULE), case_ecran(T_PIECE)],
        inventory_y: T_INV_Y,
        inventory_x: T_INV_X,
        own_labels: true,
        own_background: true,
        ..Default::default()
    };
    mod_api::MenuScreen::new(disposition)
        .with_draw(|_, cadre, draw| dessin_table(cadre.data, cadre.origin, draw))
        .with_click(|_, cadre, droit| if droit { None } else { clic_table(cadre.data, cadre.at) })
}

fn ecran_fourneau() -> mod_api::MenuScreen {
    let mut slots = vec![case_ecran(FUEL)];
    for i in 0..2 {
        slots.push(case_ecran([CREUSET_X + i as f32 * 18.0, CREUSET_Y]));
    }
    let disposition = mod_api::MenuScreenLayout {
        width: SL,
        height: SH,
        slots,
        inventory_y: INV_Y,
        inventory_x: INV_X,
        own_labels: true,
        own_background: true,
        ..Default::default()
    };
    mod_api::MenuScreen::new(disposition)
        .with_draw(|_, cadre, draw| dessin_fourneau(cadre.data, cadre.origin, draw))
        .with_click(|_, cadre, droit| if droit { None } else { clic_fourneau(cadre.at) })
}

fn dessin_table(data: &[i32], [ox, oy]: [f32; 2], draw: &mut dyn mod_api::DrawContext) {
    let d = |i: usize| data.get(i).copied().unwrap_or(0);
    let (chaleur, forme, etat, relie) = (d(0) as f32, d(8), d(9), d(10));
    papier(draw, [ox, oy, TL, TH]);
    draw.text("Table de coulée", [ox + 8.0, oy + 7.0], ENCRE, false);
    draw.fill([ox + 8.0, oy + 17.0, TL - 16.0, 1.0], BORD);
    draw.text("Moule", [ox + 8.0, oy + 24.0], ENCRE, false);
    case(draw, [ox + T_MOULE[0], oy + T_MOULE[1]]);
    draw.text("↓", [ox + 19.0, oy + 58.0], ENCRE_PALE, false);
    draw.text("Pièce", [ox + 8.0, oy + 66.0], ENCRE, false);
    case(draw, [ox + T_PIECE[0], oy + T_PIECE[1]]);
    draw.fill([ox + 38.0, oy + 22.0, 1.0, 94.0], BORD);
    draw.text("Bain de la forge", [ox + 46.0, oy + 24.0], ENCRE, false);
    let besoin = if forme > 0 { FORMES[(forme - 1) as usize].1 as i32 } else { 1 };
    let lignes = lignes_table(data);
    if relie == 0 {
        draw.text("Aucune forge reliée", [ox + 46.0, oy + 38.0], ROUGE, false);
    } else if lignes.is_empty() {
        draw.text("vide", [ox + 46.0, oy + 38.0], ENCRE_PALE, false);
    }
    for (rang, (k, n)) in lignes.iter().enumerate() {
        let mt = &METAUX[*k];
        let y = oy + 37.0 + rang as f32 * 15.0;
        let liquide = chaleur >= mt.point;
        draw.text(&format!("{} ×{}", mt.nom, n), [ox + 46.0, y], if liquide { 0xFFB0601E } else { ENCRE_PALE }, false);
        if !coulable_avec(mt, (forme > 0).then(|| (forme - 1) as usize)) {
            continue;
        }
        let actif = liquide && *n >= besoin && etat == 0;
        let b = bouton_table(rang);
        draw.fill([ox + b[0], oy + b[1], b[2], b[3]], if actif { 0xFF8C7653 } else { 0xFFB8A888 });
        draw.fill([ox + b[0] + 1.0, oy + b[1] + 1.0, b[2] - 2.0, b[3] - 2.0], if actif { 0xFFD8C7A0 } else { 0xFFD0C4AA });
        let lt = draw.text_width("Couler");
        draw.text("Couler", [ox + b[0] + (b[2] - lt) / 2.0, oy + b[1] + 2.0], if actif { ENCRE } else { ENCRE_PALE }, false);
    }
    let info = if forme > 0 {
        format!("Moule de {} : {} mesures", NOMS_FORMES[(forme - 1) as usize], besoin)
    } else {
        "Sans moule : un lingot (1 mesure)".to_string()
    };
    draw.text(&info, [ox + 8.0, oy + 102.0], ENCRE_DOUCE, false);
    let statut = match etat {
        1 => "Coulée en cours…",
        2 => "Retire la pièce pour libérer la table",
        _ => "",
    };
    draw.text(statut, [ox + 8.0, oy + 112.0], 0xFF7A4E0C, false);
    for r in 0..3 {
        for c in 0..9 {
            case(draw, [ox + T_INV_X + c as f32 * 18.0, oy + T_INV_Y + r as f32 * 18.0]);
        }
    }
    for c in 0..9 {
        case(draw, [ox + T_INV_X + c as f32 * 18.0, oy + T_INV_Y + 58.0]);
    }
}

fn clic_table(data: &[i32], [x, y]: [f32; 2]) -> Option<i32> {
    let forme = data.get(8).copied().unwrap_or(0);
    let f = (forme > 0).then(|| (forme - 1) as usize);
    lignes_table(data).iter().enumerate().find_map(|(rang, (k, _))| {
        let b = bouton_table(rang);
        (coulable_avec(&METAUX[*k], f) && x >= b[0] && x <= b[0] + b[2] && y >= b[1] && y <= b[1] + b[3]).then_some(10 + *k as i32)
    })
}

fn dessin_fourneau(data: &[i32], [ox, oy]: [f32; 2], draw: &mut dyn mod_api::DrawContext) {
    let d = |i: usize| data.get(i).copied().unwrap_or(0);
    let (chaleur, comb, comb_max, flags, prog, alliage, bloque) = (d(0) as f32, d(1), d(2).max(1), d(3), d(4), d(5), d(13));
    let bain: Vec<(&Metal, i32)> = METAUX.iter().enumerate().map(|(k, mt)| (mt, d(6 + k))).filter(|(_, n)| *n > 0).collect();
    papier(draw, [ox, oy, SL, SH]);
    draw.text("Forge", [ox + 8.0, oy + 7.0], ENCRE, false);
    draw.fill([ox + 8.0, oy + 17.0, SL - 16.0, 1.0], BORD);
    let (tx, ty, tl, th) = (ox + 12.0, oy + 24.0, 10.0, 80.0);
    draw.fill([tx - 1.0, ty - 1.0, tl + 2.0, th + 2.0], BORD);
    let pas = 20;
    for i in 0..pas {
        let c = 1000.0 * (i as f32 + 0.5) / pas as f32;
        let yy = ty + th - (i as f32 + 1.0) * th / pas as f32;
        draw.fill([tx, yy, tl, th / pas as f32], (couleur_chaleur(c) & 0x00FF_FFFF) | 0x4400_0000);
    }
    let hh = (th * (chaleur / 1000.0).clamp(0.0, 1.0)).round();
    draw.fill([tx, ty + th - hh, tl, hh], couleur_chaleur(chaleur));
    for (mt, _) in &bain {
        let yy = (ty + th - th * mt.point / 1000.0).round();
        draw.fill([tx - 2.0, yy, tl + 4.0, 1.0], ENCRE);
    }
    let yy = (ty + th - th * SURCHAUFFE / 1000.0).round();
    draw.fill([tx - 2.0, yy, tl + 4.0, 1.0], ROUGE);
    let degres = ((chaleur * 1.6) / 10.0).round() as i32 * 10;
    draw.text(&format!("{degres}°"), [ox + 6.0, ty + th + 4.0], ENCRE, false);
    let cx = ox + 32.0;
    let mut y = oy + 23.0;
    for (k, nom) in ["Cheminée", "Soufflet", "Table"].iter().enumerate() {
        let ok = flags & (1 << k) != 0;
        draw.text(if ok { "✔" } else { "✘" }, [cx, y], if ok { VERT } else { ROUGE }, false);
        draw.text(nom, [cx + 9.0, y], ENCRE_DOUCE, false);
        y += 10.0;
    }
    draw.text("Combustible", [cx, oy + 62.0], ENCRE, false);
    case(draw, [ox + FUEL[0], oy + FUEL[1]]);
    let part = comb as f32 / comb_max as f32;
    draw.fill([ox + 60.0, oy + 82.0, 40.0, 4.0], 0xFFA89068);
    draw.fill([ox + 60.0, oy + 82.0, (40.0 * part).round(), 4.0], if comb > 0 { 0xFFE0801E } else { ROUGE });
    draw.text(&format!("{comb} s"), [ox + 60.0, oy + 88.0], ENCRE_PALE, false);
    let souffle = flags & 2 != 0;
    let b = BOUTON;
    draw.fill([ox + b[0], oy + b[1], b[2], b[3]], if souffle { 0xFF8C7653 } else { 0xFFB8A888 });
    draw.fill([ox + b[0] + 1.0, oy + b[1] + 1.0, b[2] - 2.0, b[3] - 2.0], if souffle { 0xFFD8C7A0 } else { 0xFFD0C4AA });
    let lt = draw.text_width("Souffler");
    draw.text("Souffler", [ox + b[0] + (b[2] - lt) / 2.0, oy + b[1] + 3.0], if souffle { ENCRE } else { ENCRE_PALE }, false);
    draw.text("Creuset", [ox + CREUSET_X, oy + 22.0], ENCRE, false);
    for i in 0..2 {
        case(draw, [ox + CREUSET_X + i as f32 * 18.0, oy + CREUSET_Y]);
    }
    let by = oy + CREUSET_Y + 21.0;
    draw.fill([ox + CREUSET_X, by, 70.0, 3.0], 0xFFA89068);
    draw.fill([ox + CREUSET_X, by, (70.0 * prog as f32 / 100.0).round(), 3.0], 0xFFE0801E);
    if bloque > 0 {
        draw.text(if bloque >= 2 { "Exige un maître" } else { "Exige un compagnon" }, [ox + CREUSET_X, by + 5.0], ROUGE, false);
    }
    let mut y = oy + 82.0;
    draw.text("Bain de métal", [ox + CREUSET_X, y], ENCRE, false);
    y += 10.0;
    if bain.is_empty() {
        draw.text("vide", [ox + CREUSET_X, y], ENCRE_PALE, false);
    }
    for (mt, n) in bain.iter().take(3) {
        let liquide = chaleur >= mt.point;
        draw.text(&format!("{} ×{}", mt.nom, n), [ox + CREUSET_X, y], if liquide { 0xFFB0601E } else { ENCRE_PALE }, false);
        y += 9.0;
    }
    if alliage > 0 {
        draw.text(&format!("Alliage {alliage} %"), [ox + 36.0, oy + 116.0 - 2.0], 0xFF7A4E0C, false);
    }
    for r in 0..3 {
        for c in 0..9 {
            case(draw, [ox + INV_X + c as f32 * 18.0, oy + INV_Y + r as f32 * 18.0]);
        }
    }
    for c in 0..9 {
        case(draw, [ox + INV_X + c as f32 * 18.0, oy + INV_Y + 58.0]);
    }
}

fn clic_fourneau([x, y]: [f32; 2]) -> Option<i32> {
    let b = BOUTON;
    (x >= b[0] && x <= b[0] + b[2] && y >= b[1] && y <= b[1] + b[3]).then_some(1)
}

const PINCE: &str = "hystoria:pince";
const PINCE_CHARGEE: &str = "hystoria:pince_chargee";
const MARTEAU: &str = "hystoria:marteau_forgeron";
const ENCLUME: &str = "hystoria:enclume";
const BAC: &str = "hystoria:bac_trempe";

fn texte_de(c: &mod_api::Compound, cle: &str) -> Option<String> {
    match c.get(&cle.into()) {
        Some(mod_api::Tag::String(v)) if !v.0.is_empty() => Some(v.to_string_lossy()),
        _ => None,
    }
}

fn nom_forme(forme: i32) -> String {
    match forme {
        0 => "Lingot".to_string(),
        f if f > 0 => FORMES.get(f as usize - 1).map(|(n, _)| {
            let n = n.replace('_', " ");
            let mut c = n.chars();
            c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }).unwrap_or_default(),
        _ => "Aucune".to_string(),
    }
}


















static ENCLUMES: LazyLock<Mutex<std::collections::HashMap<[i32; 3], mod_api::Compound>>> = LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

pub struct EcranEnclume;

#[mod_api::sunrise_part]
impl mod_api::BlockPart for EcranEnclume {}

#[mod_api::sunrise_part]
impl mod_api::BlockEntityPart for EcranEnclume {
    fn block_entity_update_tag(&self, event: &mut mod_api::BlockEntityUpdateTagEvent<'_>) -> Option<mod_api::Compound> {
        let mut c = mod_api::Compound::new();
        let ouvrage = event.entity.nbt().get(&"Ouvrage".into()).cloned().unwrap_or_else(|| mod_api::Tag::Compound(mod_api::Compound::new()));
        c.insert("Ouvrage".into(), ouvrage);
        Some(c)
    }


    fn block_entity_client_tick(&self, event: &mut mod_api::BlockEntityClientTickEvent<'_>) {
        let Some((p, o)) = event.subject.with_view(|v| {
            let o = match v.nbt().get(&"Ouvrage".into()) {
                Some(mod_api::Tag::Compound(o)) => o.clone(),
                _ => mod_api::Compound::new(),
            };
            (v.position(), o)
        }) else {
            return;
        };
        let mut e = ENCLUMES.lock().unwrap();
        if e.len() > 256 {
            e.clear();
        }
        e.insert(p, o);
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, ev: &mut mod_api::BlockEntitySubmitEvent<'_>) {
        let Some(mod_api::Tag::Compound(o)) = ev.entity.nbt().get(&"Ouvrage".into()) else {
            ev.draw.keep();
            return;
        };
        let Some(id) = texte_de(o, "Metal") else {
            ev.draw.keep();
            return;
        };
        let (angle, decal) = match host.block_state_string(ev.state).and_then(|t| propriete(&t, "facing").map(str::to_string)).as_deref() {
            Some("east") => (90.0, [0.0, 0.5]),
            Some("south") => (0.0, [-0.5, 0.0]),
            Some("west") => (90.0, [0.0, -0.5]),
            _ => (0.0, [0.5, 0.0]),
        };
        let t = entier(o, "T", AMBIANTE);
        let forme = entier(o, "Forme", -1);
        let fini = entier(o, "Fini", 0) == 1 || entier(o, "Progres", 0) * 2 >= 8;
        let piece = if forme > 0 && fini {
            FORMES.get(forme as usize - 1).map(|(n, _)| if ustensile(forme as usize - 1) { if *n == "poele" { "farmersdelight:block/skillet_top".to_string() } else { "farmersdelight:item/cooking_pot".to_string() } } else { format!("hystoria:item/{n}_{id}") })
        } else {
            None
        };
        let sprite = piece.unwrap_or_else(|| metal(&id).map(|m| m.lingot.replacen(':', ":item/", 1)).unwrap_or_default());
        let taille = (5.0 + entier(o, "Mesures", 1).min(8) as f32 * 0.6) / 16.0;
        let draw = &mut *ev.draw;
        draw.push();
        draw.translate([0.5 + decal[0], 0.0, 0.5 + decal[1]]);
        draw.rotate_about([0.0, 1.0, 0.0], angle, [0.0; 3]);
        if t > 500 {
            draw.unlit(true);
        } else {
            draw.level_light();
        }
        let y = 16.05 / 16.0;
        if forme > 0 && fini {
            let d = 6.0 / 16.0;
            for k in 0..4 {
                let h = y + k as f32 * 0.25 / 16.0;
                let _ = draw.quad(&sprite, [[-d, h, -d], [-d, h, d], [d, h, d], [d, h, -d]], [0.0, 0.0, 16.0, 16.0], teinte_metal(t));
            }
            let _ = draw.quad(&sprite, [[-d, y, d], [-d, y, -d], [d, y, -d], [d, y, d]], [0.0, 16.0, 16.0, 0.0], teinte_metal(t));
        } else {
            let _ = dessiner_metal(draw, &sprite, [0.0, y, 0.0], false, taille * 16.0 / 7.0, teinte_metal(t));
        }
        draw.unlit(false);
        draw.pop();
        if !onde(draw, [0.5 + decal[0], 1.05, 0.5 + decal[1]], 0.8, 0.9, t) {
            draw.keep();
        }
    }
}

pub fn regard_enclume(host: &dyn ClientHost, pos: [i32; 3], etat: BlockState) -> Option<(String, Vec<(String, u32)>)> {
    let t = host.block_state_string(etat).unwrap_or_default();
    let d = |n: &str| match propriete(&t, n) {
        Some("m1") => -1,
        Some("p1") => 1,
        _ => 0,
    };
    let pos = if id_de(&t) == "hystoria:partie" { [pos[0] - d("dx"), pos[1] - d("dy"), pos[2] - d("dz")] } else { pos };
    let o = ENCLUMES.lock().unwrap().get(&pos)?.clone();
    let Some(id) = texte_de(&o, "Metal") else {
        return Some(("Enclume".to_string(), vec![("Vide".to_string(), 0xFF000000 | couleur_texte(0))]));
    };
    let t = entier(&o, "T", AMBIANTE);
    let nom = metal(&id).map_or(id.clone(), |m| m.nom.to_string());
    let mut lignes = vec![
        (format!("{nom} · {} mesure{}", entier(&o, "Mesures", 1), if entier(&o, "Mesures", 1) > 1 { "s" } else { "" }), 0xFF000000 | couleur_texte(0)),
        (format!("{t} °C"), 0xFF000000 | couleur_texte(t)),
    ];
    let forme = entier(&o, "Forme", -1);
    if forme >= 0 {
        lignes.push((format!("Pièce : {}", nom_forme(forme)), 0xFF000000 | couleur_texte(0)));
        lignes.push((if entier(&o, "Fini", 0) == 1 { "Prête pour la trempe".to_string() } else { format!("Façonnage {} / 8", entier(&o, "Progres", 0)) }, 0xFF000000 | couleur_texte(0)));
    }
    Some(("Enclume".to_string(), lignes))
}


fn pave(draw: &mut dyn mod_api::BlockEntityDrawContext, sprite: &str, a: [f32; 3], b: [f32; 3], teinte: u32, dessus: [f32; 4], cote: [f32; 4]) -> bool {
    let [x0, y0, z0] = a;
    let [x1, y1, z1] = b;
    let faces = [
        ([[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]], dessus),
        ([[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]], dessus),
        ([[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]], cote),
        ([[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]], cote),
        ([[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]], cote),
        ([[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]], cote),
    ];
    let mut fait = true;
    for (coins, uv) in faces {
        fait &= draw.quad(sprite, coins, uv, teinte);
    }
    fait
}

fn dessiner_metal(draw: &mut dyn mod_api::BlockEntityDrawContext, sprite: &str, centre: [f32; 3], brut: bool, echelle: f32, teinte: u32) -> bool {
    let px = |v: f32| v * echelle / 16.0;
    let [cx, y, cz] = centre;
    let boite = |draw: &mut dyn mod_api::BlockEntityDrawContext, dx: f32, dz: f32, w: f32, h: f32, d: f32, bas: f32, dessus: [f32; 4]| {
        pave(draw, sprite, [cx + px(dx - w / 2.0), y + px(bas), cz + px(dz - d / 2.0)], [cx + px(dx + w / 2.0), y + px(bas + h), cz + px(dz + d / 2.0)], teinte, dessus, [3.0, 7.0, 13.0, 9.0])
    };
    if brut {
        let a = boite(draw, 0.0, 0.0, 4.5, 2.5, 4.0, 0.0, [4.0, 4.0, 12.0, 12.0]);
        boite(draw, 1.6, -1.2, 3.0, 3.5, 2.6, 0.0, [5.0, 3.0, 11.0, 9.0]);
        boite(draw, -1.5, 1.4, 2.6, 1.8, 2.4, 0.0, [6.0, 6.0, 12.0, 12.0]);
        a
    } else {
        let a = boite(draw, 0.0, 0.0, 7.0, 1.6, 3.6, 0.0, [1.0, 5.0, 15.0, 11.0]);
        boite(draw, 0.0, 0.0, 5.6, 0.9, 2.4, 1.6, [2.0, 6.0, 14.0, 10.0]);
        a
    }
}





