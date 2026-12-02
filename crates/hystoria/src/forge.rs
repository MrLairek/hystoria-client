use crate::charte::ENCRE_DOUCE;
use crate::metiers;
use mod_api::{
    BlockState, BlockUpdateFlags, ClientHost, HostSide, Identifier, ItemStack, LevelRef,
    ParticleKey, ParticleOptions, PlayerRef, ServerHost, SoundSource,
};
use std::sync::{LazyLock, Mutex, OnceLock};

pub struct Metal {
    pub id: &'static str,
    pub nom: &'static str,
    pub point: f32,
    pub rang: u8,
    pub lingot: &'static str,
}

pub const METAUX: [Metal; 7] = [
    Metal {
        id: "mythril_argent",
        nom: "Mythril-argent",
        point: 880.0,
        rang: 2,
        lingot: "hystoria:lingot_mythril_argent",
    },
    Metal {
        id: "mythril",
        nom: "Mythril",
        point: 900.0,
        rang: 2,
        lingot: "hystoria:lingot_mythril",
    },
    Metal {
        id: "acier_trempe",
        nom: "Acier trempé",
        point: 900.0,
        rang: 1,
        lingot: "hystoria:lingot_acier_trempe",
    },
    Metal {
        id: "electrum",
        nom: "Électrum",
        point: 640.0,
        rang: 1,
        lingot: "hystoria:lingot_electrum",
    },
    Metal {
        id: "argent",
        nom: "Argent",
        point: 600.0,
        rang: 0,
        lingot: "hystoria:lingot_argent",
    },
    Metal {
        id: "or",
        nom: "Or",
        point: 665.0,
        rang: 0,
        lingot: "minecraft:gold_ingot",
    },
    Metal {
        id: "fer",
        nom: "Fer",
        point: 880.0,
        rang: 0,
        lingot: "minecraft:iron_ingot",
    },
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
    ENTREES
        .iter()
        .find(|(e, _)| *e == id)
        .and_then(|(_, m)| metal(m))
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

pub static PARTICULES: OnceLock<[ParticleKey; 4]> = OnceLock::new();



fn id_de(etat: &str) -> &str {
    etat.split('[').next().unwrap_or_default()
}

fn propriete<'a>(etat: &'a str, nom: &str) -> Option<&'a str> {
    let props = etat.split_once('[')?.1.trim_end_matches(']');
    props.split(',').find_map(|kv| {
        kv.split_once('=')
            .filter(|(k, _)| *k == nom)
            .map(|(_, v)| v)
    })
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
        Some(mod_api::Tag::List(l)) => l
            .iter()
            .filter_map(|t| {
                if let mod_api::Tag::Compound(m) = t {
                    Some(m.clone())
                } else {
                    None
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn place_de(m: &mod_api::Compound) -> i32 {
    match m.get(&"Slot".into()) {
        Some(mod_api::Tag::Byte(b)) => *b as i32,
        _ => 0,
    }
}






static CHAUD: LazyLock<Mutex<std::collections::HashMap<[i32; 3], (i32, Vec<(i32, i32, String)>)>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

fn teinte_metal(t: i32) -> u32 {
    let mel = |a: u32, b: u32, k: f32| {
        let c = |s: u32| {
            ((a >> s & 0xFF) as f32 + (((b >> s & 0xFF) as f32) - ((a >> s & 0xFF) as f32)) * k)
                .round() as u32
        };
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
    fn block_entity_update_tag(
        &self,
        event: &mut mod_api::BlockEntityUpdateTagEvent<'_>,
    ) -> Option<mod_api::Compound> {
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
            (
                v.position(),
                entier(n, "Chaleur", AMBIANTE),
                metaux_de(n)
                    .iter()
                    .map(|m| (place_de(m), entier(m, "T", AMBIANTE), nom_metal(m)))
                    .collect::<Vec<_>>(),
                v.state(),
            )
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
        let allume = host
            .block_state_string(etat)
            .is_some_and(|t| propriete(&t, "allume") == Some("true"));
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
        let alea = |n: u32| {
            ((tour.wrapping_mul(2654435761).wrapping_add(n * 40503) >> 8) % 1000) as f64 / 1000.0
                - 0.5
        };
        let at = [
            p[0] as f64 + 0.5 + alea(1) * 0.3,
            p[1] as f64 + 3.8,
            p[2] as f64 + 0.5 + alea(2) * 0.3,
        ];
        let _ = host.add_particle(&ParticleOptions::simple(k[0]), at, [0.0, 0.07, 0.0]);
        if chaleur >= 600 {
            let _ = host.add_particle(
                &ParticleOptions::simple(k[3]),
                at,
                [alea(3) * 0.02, 0.04, alea(4) * 0.02],
            );
        }
    }

    fn block_entity_submit(
        &self,
        host: &dyn ClientHost,
        ev: &mut mod_api::BlockEntitySubmitEvent<'_>,
    ) {
        let angle = match host
            .block_state_string(ev.state)
            .and_then(|t| propriete(&t, "facing").map(str::to_string))
            .as_deref()
        {
            Some("north") => 90.0,
            Some("east") => 180.0,
            Some("south") => 270.0,
            _ => 0.0,
        };
        let metaux = metaux_de(ev.entity.nbt());
        let chaleur = entier(ev.entity.nbt(), "Chaleur", AMBIANTE);
        let draw = &mut *ev.draw;
        let (dx, dz) = match host
            .block_state_string(ev.state)
            .and_then(|t| propriete(&t, "facing").map(str::to_string))
            .as_deref()
        {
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
            let id = pile
                .item()
                .id(host)
                .map(|i| i.to_string())
                .unwrap_or_default();
            let sprite = id.replacen(':', ":item/", 1);
            let (x, z) = ((place[0] - 8.0) / 16.0, (place[1] - 8.0) / 16.0);
            if t > 500 {
                draw.unlit(true);
            } else {
                draw.level_light();
            }
            let brut = !(id.contains("lingot") || id.contains("ingot"));
            let fait = dessiner_metal(
                draw,
                &sprite,
                [x, 16.05 / 16.0, z],
                brut,
                1.0,
                teinte_metal(t),
            );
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
        if !onde(
            ev.pos,
            [0.5 + dx * 0.1, 1.0, 0.5 + dz * 0.1],
            0.85,
            2.2,
            chaleur - 150,
        ) {
            draw.keep();
        }
    }
}

static TOURS: LazyLock<Mutex<std::collections::HashMap<[i32; 3], u32>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

fn onde(pos: [i32; 3], centre: [f32; 3], largeur: f32, hauteur: f32, t: i32) -> bool {
    if t < 300 {
        return false;
    }
    let k = ((t - 300) as f32 / 700.0).clamp(0.0, 1.0);
    let base = [
        pos[0] as f64 + centre[0] as f64,
        pos[1] as f64 + centre[1] as f64,
        pos[2] as f64 + centre[2] as f64,
    ];
    crate::fenetre::chaleur(
        base,
        largeur as f64,
        (hauteur * (0.6 + 0.4 * k)) as f64,
        (0.35 + 0.65 * k) as f64,
    );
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
                let _ = draw.quad(
                    "hystoria:block/atelier_pierre",
                    [coin(u, v1), coin(u, v), coin(u1, v), coin(u1, v1)],
                    [0.0, 16.0 - (v1 - v), u1 - u, 16.0],
                    teinte,
                );
                v = v1;
            }
            u = u1;
        }
    };
    pave(&|z, y| [px(x1), y / 16.0, px(z)], (z0, z1), (y0, y1));
    pave(&|x, y| [px(x), y / 16.0, px(z0)], (x0, x1), (y0, y1));
    pave(
        &|x, y| [px(x1 + x0 - x), y / 16.0, px(z1)],
        (x0, x1),
        (y0, y1),
    );
    pave(
        &|x, z| [px(x), y0 / 16.0, px(z0 + z1 - z)],
        (x0, x1),
        (z0, z1),
    );
    pave(
        &|x, z| [px(x), (y1 - 0.3) / 16.0, px(z)],
        (x0, x1),
        (z0, z1),
    );
    draw.unlit(false);
}

pub fn regard(
    host: &dyn ClientHost,
    pos: [i32; 3],
    etat: BlockState,
) -> Option<(String, Vec<(String, u32)>)> {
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
    let mut lignes = vec![(
        format!("Foyer : {chaleur} °C"),
        0xFF000000 | couleur_texte(chaleur),
    )];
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
    for bloc in [
        "hystoria:partie",
        "hystoria:haute_forge",
        "hystoria:haute_forge_haut",
        ENCLUME,
        BAC,
    ] {
        let k = r.block_key(bloc);
        r.block_part(k, PartForge);
    }
    let e = r.block_entity_type("enclume").blocks(&["enclume"]).build();
    if let Err(err) = r.block_entity_part(&e, EcranEnclume) {
        log::error!("Hystoria: enclume sans rendu : {err:?}");
    }
    let t = r
        .block_entity_type("haute_forge")
        .blocks(&["haute_forge"])
        .build();
    if let Err(e) = r.block_entity_part(&t, EcranHauteForge) {
        log::error!("Hystoria: haute forge sans rendu : {e:?}");
    }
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
        f if f > 0 => FORMES
            .get(f as usize - 1)
            .map(|(n, _)| {
                let n = n.replace('_', " ");
                let mut c = n.chars();
                c.next()
                    .map(|p| p.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            })
            .unwrap_or_default(),
        _ => "Aucune".to_string(),
    }
}


















static ENCLUMES: LazyLock<Mutex<std::collections::HashMap<[i32; 3], mod_api::Compound>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

pub struct EcranEnclume;

#[mod_api::sunrise_part]
impl mod_api::BlockPart for EcranEnclume {}

#[mod_api::sunrise_part]
impl mod_api::BlockEntityPart for EcranEnclume {
    fn block_entity_update_tag(
        &self,
        event: &mut mod_api::BlockEntityUpdateTagEvent<'_>,
    ) -> Option<mod_api::Compound> {
        let mut c = mod_api::Compound::new();
        let ouvrage = event
            .entity
            .nbt()
            .get(&"Ouvrage".into())
            .cloned()
            .unwrap_or_else(|| mod_api::Tag::Compound(mod_api::Compound::new()));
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

    fn block_entity_submit(
        &self,
        host: &dyn ClientHost,
        ev: &mut mod_api::BlockEntitySubmitEvent<'_>,
    ) {
        let Some(mod_api::Tag::Compound(o)) = ev.entity.nbt().get(&"Ouvrage".into()) else {
            ev.draw.keep();
            return;
        };
        let Some(id) = texte_de(o, "Metal") else {
            ev.draw.keep();
            return;
        };
        let (angle, decal) = match host
            .block_state_string(ev.state)
            .and_then(|t| propriete(&t, "facing").map(str::to_string))
            .as_deref()
        {
            Some("east") => (90.0, [0.0, 0.5]),
            Some("south") => (0.0, [-0.5, 0.0]),
            Some("west") => (90.0, [0.0, -0.5]),
            _ => (0.0, [0.5, 0.0]),
        };
        let t = entier(o, "T", AMBIANTE);
        let forme = entier(o, "Forme", -1);
        let fini = entier(o, "Fini", 0) == 1 || entier(o, "Progres", 0) * 2 >= 8;
        let piece = if forme > 0 && fini {
            FORMES.get(forme as usize - 1).map(|(n, _)| {
                if ustensile(forme as usize - 1) {
                    if *n == "poele" {
                        "farmersdelight:block/skillet_top".to_string()
                    } else {
                        "farmersdelight:item/cooking_pot".to_string()
                    }
                } else {
                    format!("hystoria:item/{n}_{id}")
                }
            })
        } else {
            None
        };
        let sprite = piece.unwrap_or_else(|| {
            metal(&id)
                .map(|m| m.lingot.replacen(':', ":item/", 1))
                .unwrap_or_default()
        });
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
                let _ = draw.quad(
                    &sprite,
                    [[-d, h, -d], [-d, h, d], [d, h, d], [d, h, -d]],
                    [0.0, 0.0, 16.0, 16.0],
                    teinte_metal(t),
                );
            }
            let _ = draw.quad(
                &sprite,
                [[-d, y, d], [-d, y, -d], [d, y, -d], [d, y, d]],
                [0.0, 16.0, 16.0, 0.0],
                teinte_metal(t),
            );
        } else {
            let _ = dessiner_metal(
                draw,
                &sprite,
                [0.0, y, 0.0],
                false,
                taille * 16.0 / 7.0,
                teinte_metal(t),
            );
        }
        draw.unlit(false);
        draw.pop();
        if !onde(ev.pos, [0.5 + decal[0], 1.05, 0.5 + decal[1]], 0.8, 0.9, t) {
            draw.keep();
        }
    }
}

pub fn regard_enclume(
    host: &dyn ClientHost,
    pos: [i32; 3],
    etat: BlockState,
) -> Option<(String, Vec<(String, u32)>)> {
    let t = host.block_state_string(etat).unwrap_or_default();
    let d = |n: &str| match propriete(&t, n) {
        Some("m1") => -1,
        Some("p1") => 1,
        _ => 0,
    };
    let pos = if id_de(&t) == "hystoria:partie" {
        [pos[0] - d("dx"), pos[1] - d("dy"), pos[2] - d("dz")]
    } else {
        pos
    };
    let o = ENCLUMES.lock().unwrap().get(&pos)?.clone();
    let Some(id) = texte_de(&o, "Metal") else {
        return Some((
            "Enclume".to_string(),
            vec![("Vide".to_string(), 0xFF000000 | couleur_texte(0))],
        ));
    };
    let t = entier(&o, "T", AMBIANTE);
    let nom = metal(&id).map_or(id.clone(), |m| m.nom.to_string());
    let mut lignes = vec![
        (
            format!(
                "{nom} · {} mesure{}",
                entier(&o, "Mesures", 1),
                if entier(&o, "Mesures", 1) > 1 {
                    "s"
                } else {
                    ""
                }
            ),
            0xFF000000 | couleur_texte(0),
        ),
        (format!("{t} °C"), 0xFF000000 | couleur_texte(t)),
    ];
    let forme = entier(&o, "Forme", -1);
    if forme >= 0 {
        lignes.push((
            format!("Pièce : {}", nom_forme(forme)),
            0xFF000000 | couleur_texte(0),
        ));
        lignes.push((
            if entier(&o, "Fini", 0) == 1 {
                "Prête pour la trempe".to_string()
            } else {
                format!("Façonnage {} / 8", entier(&o, "Progres", 0))
            },
            0xFF000000 | couleur_texte(0),
        ));
    }
    Some(("Enclume".to_string(), lignes))
}

fn pave(
    draw: &mut dyn mod_api::BlockEntityDrawContext,
    sprite: &str,
    a: [f32; 3],
    b: [f32; 3],
    teinte: u32,
    dessus: [f32; 4],
    cote: [f32; 4],
) -> bool {
    let [x0, y0, z0] = a;
    let [x1, y1, z1] = b;
    let faces = [
        (
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            dessus,
        ),
        (
            [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
            dessus,
        ),
        (
            [[x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [x0, y1, z0]],
            cote,
        ),
        (
            [[x0, y1, z1], [x0, y0, z1], [x1, y0, z1], [x1, y1, z1]],
            cote,
        ),
        (
            [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1]],
            cote,
        ),
        (
            [[x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [x1, y1, z0]],
            cote,
        ),
    ];
    let mut fait = true;
    for (coins, uv) in faces {
        fait &= draw.quad(sprite, coins, uv, teinte);
    }
    fait
}

fn dessiner_metal(
    draw: &mut dyn mod_api::BlockEntityDrawContext,
    sprite: &str,
    centre: [f32; 3],
    brut: bool,
    echelle: f32,
    teinte: u32,
) -> bool {
    let px = |v: f32| v * echelle / 16.0;
    let [cx, y, cz] = centre;
    let boite = |draw: &mut dyn mod_api::BlockEntityDrawContext,
                 dx: f32,
                 dz: f32,
                 w: f32,
                 h: f32,
                 d: f32,
                 bas: f32,
                 dessus: [f32; 4]| {
        pave(
            draw,
            sprite,
            [cx + px(dx - w / 2.0), y + px(bas), cz + px(dz - d / 2.0)],
            [
                cx + px(dx + w / 2.0),
                y + px(bas + h),
                cz + px(dz + d / 2.0),
            ],
            teinte,
            dessus,
            [3.0, 7.0, 13.0, 9.0],
        )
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





