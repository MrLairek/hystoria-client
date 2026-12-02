use mod_api::{
    BlockKey, BlockState, BlockUpdateFlags, Compound, FeatureContext, FeatureError, FeatureType,
    HeightmapType, Registrar, Tag,
};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Bloc {
    Air,
    Chene,
    Bouleau,
    Epicea,
    FeuilleChene,
    FeuilleBouleau,
    FeuilleAzalee,
    Mousse,
    TapisMousse,
    Podzol,
    MousseSuspendue,
    Lumiere,
    Pied,
    ChapeauRouge,
    ChapeauBrun,
    Pierre,
    PierreMoussue,
    PierreFendue,
    PierreSculptee,
    Pave,
    PaveMousse,
    Andesite,
    Gravier,
    Planches,
    LaineRouge,
    LaineBrune,
    LaineBlanche,
    Feu,
    Tonneau,
    Coffre,
    Paille,
    Buche,
    Lanterne,
    Barriere,
    Fougere,
    TerreCuiteOrange,
    TerreCuiteRouge,
    TerreCuiteBrune,
    TerreCuiteBlanche,
    TerreCuite,
    GresRouge,
    Os,
    Labour,
    Ble,
    Carotte,
    PommeDeTerre,
    Betterave,
    Eau,
    Citrouille,
    Composteur,
    Ruche,
    FeuilleCerisier,
    Rondin,
    Glace,
    GlaceBleue,
    Neige,
    NeigeTassee,
    Ardoise,
    ArdoisePolie,
    Rail,
    Basalte,
    Lave,
    TerreGrossiere,
    Sable,
    Roche,
    PierreNoirePolie,
    PierreNoireSculptee,
    ObsidiennePleureuse,
    FeuSignal,
    BasalteLisse,
    PierreNoire,
    Magma,
    Obsidienne,
    Tuf,
    Nenuphar,
    Calcite,
    Amethyste,
    Toile,
    Dalle,
    Lutrin,
    Pieu,
    Crane,
    Fleurs,
    Lanterne2,
    Chou,
    Oignon,
    Tomate,
    Riz,
    Panicule,
}

const BLOCS: [(Bloc, &str, &[(&str, &str)]); 88] = [
    (Bloc::Chene, "minecraft:dark_oak_wood", &[]),
    (Bloc::Bouleau, "minecraft:birch_wood", &[]),
    (Bloc::Epicea, "minecraft:spruce_wood", &[]),
    (
        Bloc::FeuilleChene,
        "minecraft:oak_leaves",
        &[("persistent", "true")],
    ),
    (
        Bloc::FeuilleBouleau,
        "minecraft:birch_leaves",
        &[("persistent", "true")],
    ),
    (
        Bloc::FeuilleAzalee,
        "minecraft:flowering_azalea_leaves",
        &[("persistent", "true")],
    ),
    (Bloc::Mousse, "minecraft:moss_block", &[]),
    (Bloc::TapisMousse, "minecraft:moss_carpet", &[]),
    (Bloc::Podzol, "minecraft:podzol", &[]),
    (Bloc::MousseSuspendue, "minecraft:pale_hanging_moss", &[]),
    (Bloc::Lumiere, "minecraft:shroomlight", &[]),
    (Bloc::Pied, "minecraft:mushroom_stem", &[]),
    (Bloc::ChapeauRouge, "minecraft:red_mushroom_block", &[]),
    (Bloc::ChapeauBrun, "minecraft:brown_mushroom_block", &[]),
    (Bloc::Pierre, "minecraft:stone_bricks", &[]),
    (Bloc::PierreMoussue, "minecraft:mossy_stone_bricks", &[]),
    (Bloc::PierreFendue, "minecraft:cracked_stone_bricks", &[]),
    (Bloc::PierreSculptee, "minecraft:chiseled_stone_bricks", &[]),
    (Bloc::Pave, "minecraft:cobblestone", &[]),
    (Bloc::PaveMousse, "minecraft:mossy_cobblestone", &[]),
    (Bloc::Andesite, "minecraft:andesite", &[]),
    (Bloc::Gravier, "minecraft:gravel", &[]),
    (Bloc::Planches, "minecraft:spruce_planks", &[]),
    (Bloc::LaineRouge, "minecraft:red_wool", &[]),
    (Bloc::LaineBrune, "minecraft:brown_wool", &[]),
    (Bloc::LaineBlanche, "minecraft:white_wool", &[]),
    (Bloc::Feu, "minecraft:campfire", &[("lit", "false")]),
    (Bloc::Tonneau, "minecraft:barrel", &[]),
    (Bloc::Coffre, "minecraft:chest", &[]),
    (Bloc::Paille, "minecraft:hay_block", &[]),
    (Bloc::Buche, "minecraft:stripped_spruce_wood", &[]),
    (Bloc::Lanterne, "minecraft:lantern", &[]),
    (Bloc::Barriere, "minecraft:spruce_fence", &[]),
    (Bloc::Fougere, "minecraft:fern", &[]),
    (Bloc::TerreCuiteOrange, "minecraft:orange_terracotta", &[]),
    (Bloc::TerreCuiteRouge, "minecraft:red_terracotta", &[]),
    (Bloc::TerreCuiteBrune, "minecraft:brown_terracotta", &[]),
    (Bloc::TerreCuiteBlanche, "minecraft:white_terracotta", &[]),
    (Bloc::TerreCuite, "minecraft:terracotta", &[]),
    (Bloc::GresRouge, "minecraft:red_sandstone", &[]),
    (Bloc::Os, "minecraft:bone_block", &[]),
    (Bloc::Labour, "minecraft:farmland", &[("moisture", "7")]),
    (Bloc::Ble, "minecraft:wheat", &[("age", "7")]),
    (Bloc::Carotte, "minecraft:carrots", &[("age", "7")]),
    (Bloc::PommeDeTerre, "minecraft:potatoes", &[("age", "7")]),
    (Bloc::Betterave, "minecraft:beetroots", &[("age", "3")]),
    (Bloc::Eau, "minecraft:water", &[]),
    (Bloc::Citrouille, "minecraft:carved_pumpkin", &[]),
    (Bloc::Composteur, "minecraft:composter", &[]),
    (Bloc::Ruche, "minecraft:beehive", &[]),
    (
        Bloc::FeuilleCerisier,
        "minecraft:cherry_leaves",
        &[("persistent", "true")],
    ),
    (Bloc::Rondin, "minecraft:oak_log", &[]),
    (Bloc::Glace, "minecraft:packed_ice", &[]),
    (Bloc::GlaceBleue, "minecraft:blue_ice", &[]),
    (Bloc::Neige, "minecraft:snow", &[]),
    (Bloc::NeigeTassee, "minecraft:snow_block", &[]),
    (Bloc::Ardoise, "minecraft:deepslate_bricks", &[]),
    (Bloc::ArdoisePolie, "minecraft:polished_deepslate", &[]),
    (Bloc::Rail, "minecraft:rail", &[]),
    (Bloc::Basalte, "minecraft:basalt", &[]),
    (Bloc::Lave, "minecraft:lava", &[]),
    (Bloc::TerreGrossiere, "minecraft:coarse_dirt", &[]),
    (Bloc::Sable, "minecraft:sand", &[]),
    (Bloc::Roche, "minecraft:stone", &[]),
    (Bloc::PierreNoirePolie, "minecraft:polished_blackstone", &[]),
    (Bloc::PierreNoireSculptee, "minecraft:chiseled_polished_blackstone", &[]),
    (Bloc::ObsidiennePleureuse, "minecraft:crying_obsidian", &[]),
    (
        Bloc::FeuSignal,
        "minecraft:campfire",
        &[("lit", "true"), ("signal_fire", "true")],
    ),
    (Bloc::BasalteLisse, "minecraft:smooth_basalt", &[]),
    (Bloc::PierreNoire, "minecraft:blackstone", &[]),
    (Bloc::Magma, "minecraft:magma_block", &[]),
    (Bloc::Obsidienne, "minecraft:obsidian", &[]),
    (Bloc::Tuf, "minecraft:tuff", &[]),
    (Bloc::Nenuphar, "minecraft:lily_pad", &[]),
    (Bloc::Calcite, "minecraft:calcite", &[]),
    (Bloc::Amethyste, "minecraft:amethyst_block", &[]),
    (Bloc::Toile, "minecraft:cobweb", &[]),
    (Bloc::Dalle, "minecraft:stone_brick_slab", &[]),
    (Bloc::Lutrin, "minecraft:lectern", &[]),
    (Bloc::Pieu, "minecraft:spruce_log", &[]),
    (Bloc::Crane, "minecraft:skeleton_skull", &[]),
    (
        Bloc::Fleurs,
        "minecraft:wildflowers",
        &[("flower_amount", "4")],
    ),
    (Bloc::Lanterne2, "minecraft:soul_lantern", &[]),
    (Bloc::Chou, "farmersdelight:cabbages", &[("age", "7")]),
    (Bloc::Oignon, "farmersdelight:onions", &[("age", "7")]),
    (
        Bloc::Tomate,
        "farmersdelight:tomatoes",
        &[("age", "3"), ("ropelogged", "false")],
    ),
    (
        Bloc::Riz,
        "farmersdelight:rice",
        &[("age", "3"), ("supporting", "true")],
    ),
    (
        Bloc::Panicule,
        "farmersdelight:rice_panicles",
        &[("age", "3")],
    ),
];

pub trait Chantier {
    fn hasard(&mut self) -> u32;
    fn sol(&mut self, x: i32, z: i32) -> Option<i32>;
    fn libre(&mut self, p: [i32; 3]) -> bool;
    fn sec(&mut self, x: i32, z: i32) -> bool;
    fn poser(&mut self, p: [i32; 3], b: Bloc);
    fn coffre(&mut self, p: [i32; 3], table: &str);

    fn de(&mut self, n: u32) -> u32 {
        if n == 0 { 0 } else { self.hasard() % n }
    }
    fn reel(&mut self) -> f32 {
        (self.hasard() % 10_000) as f32 / 10_000.0
    }
    fn chance(&mut self, p: f32) -> bool {
        self.reel() < p
    }
    fn remplir(&mut self, p: [i32; 3], b: Bloc) {
        if self.libre(p) {
            self.poser(p, b);
        }
    }
}

fn terrain(c: &mut dyn Chantier, o: [i32; 3], r: i32) -> Option<i32> {
    let s = c.sol(o[0], o[2])?;
    for (dx, dz) in [
        (0, 0),
        (-r, 0),
        (r, 0),
        (0, -r),
        (0, r),
        (-r, -r),
        (r, r),
        (-r, r),
        (r, -r),
    ] {
        let (x, z) = (o[0] + dx, o[2] + dz);
        if !c.sec(x, z) || (c.sol(x, z)? - s).abs() > 3 {
            return None;
        }
    }
    Some(s)
}

fn boule(c: &mut dyn Chantier, centre: [f32; 3], r: f32, feuille: Bloc, fleurs: f32) {
    let n = r.ceil() as i32 + 1;
    for dx in -n..=n {
        for dz in -n..=n {
            for dy in -n..=n {
                let (fx, fy, fz) = (dx as f32, dy as f32 / 0.65, dz as f32);
                let d = (fx * fx + fy * fy + fz * fz).sqrt();
                if d > r || (d > r - 1.2 && c.chance(0.35)) {
                    continue;
                }
                let p = [
                    centre[0].round() as i32 + dx,
                    centre[1].round() as i32 + dy,
                    centre[2].round() as i32 + dz,
                ];
                let b = if c.chance(0.012) {
                    Bloc::Lumiere
                } else if c.chance(fleurs) {
                    Bloc::FeuilleAzalee
                } else {
                    feuille
                };
                c.remplir(p, b);
                if dy <= -n + 2 && d > r - 1.5 && c.chance(0.05) {
                    for k in 1..=1 + c.de(4) as i32 {
                        c.remplir([p[0], p[1] - k, p[2]], Bloc::MousseSuspendue);
                    }
                }
            }
        }
    }
}

pub fn arbre_geant(c: &mut dyn Chantier, o: [i32; 3], bouleau: bool) -> bool {
    let (bois, feuille, fleurs) = if bouleau {
        (Bloc::Bouleau, Bloc::FeuilleBouleau, 0.0)
    } else {
        (Bloc::Chene, Bloc::FeuilleChene, 0.12)
    };
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    let hauteur = 30 + c.de(14) as i32;
    let rayon = 2.6 + c.reel() * 1.0;
    let penche = [(c.reel() - 0.5) * 4.0, (c.reel() - 0.5) * 4.0];
    let mut sommet = [o[0] as f32, (sol + hauteur) as f32, o[2] as f32];
    for y in -3..hauteur {
        let t = y.max(0) as f32 / hauteur as f32;
        let r = rayon * (1.0 - 0.35 * t) + 2.6 * (-(y.max(0) as f32) / 3.0).exp();
        let cx = o[0] as f32 + penche[0] * t * t;
        let cz = o[2] as f32 + penche[1] * t * t;
        let n = r.ceil() as i32;
        for dx in -n..=n {
            for dz in -n..=n {
                if ((dx * dx + dz * dz) as f32) <= r * r {
                    c.poser(
                        [cx.round() as i32 + dx, sol + y, cz.round() as i32 + dz],
                        bois,
                    );
                }
            }
        }
        sommet = [cx, (sol + y) as f32, cz];
    }
    for dx in -9i32..=9 {
        for dz in -9i32..=9 {
            let d2 = dx * dx + dz * dz;
            if d2 > 81 || (d2 > 49 && c.chance(0.5)) {
                continue;
            }
            let (x, z) = (o[0] + dx, o[2] + dz);
            let Some(s) = c.sol(x, z) else { continue };
            let b = if c.chance(0.45) {
                Bloc::Mousse
            } else {
                Bloc::Podzol
            };
            c.poser([x, s - 1, z], b);
            if c.chance(0.25) {
                c.remplir([x, s, z], Bloc::TapisMousse);
            } else if c.chance(0.12) {
                c.remplir([x, s, z], Bloc::Fougere);
            }
        }
    }
    let racines = 7 + c.de(3);
    for i in 0..racines {
        let a = i as f32 / racines as f32 * TAU + c.reel() * 0.6;
        let longueur = 8 + c.de(5) as i32;
        for t in 0..longueur {
            let d = rayon + t as f32;
            let x = (o[0] as f32 + a.cos() * d).round() as i32;
            let z = (o[2] as f32 + a.sin() * d).round() as i32;
            let Some(s) = c.sol(x, z) else { break };
            let haut = s + 1 + ((longueur - t) as f32 * 4.5 / longueur as f32) as i32;
            for y in s - 2..haut {
                c.poser([x, y, z], bois);
            }
        }
    }
    let branches = 6 + c.de(3);
    for i in 0..branches {
        let a = i as f32 / branches as f32 * TAU + c.reel() * 0.8;
        let depart = sol as f32 + hauteur as f32 * (0.5 + c.reel() * 0.35);
        let longueur = 8 + c.de(5) as i32;
        let mut p = [sommet[0], depart, sommet[2]];
        for _ in 0..longueur {
            p = [p[0] + a.cos(), p[1] + 0.45, p[2] + a.sin()];
            let b = [
                p[0].round() as i32,
                p[1].round() as i32,
                p[2].round() as i32,
            ];
            c.poser(b, bois);
            c.poser([b[0], b[1] - 1, b[2]], bois);
        }
        let r = 5.0 + c.reel() * 2.0;
        boule(c, [p[0], p[1] + 1.0, p[2]], r, feuille, fleurs);
    }
    let r = 7.5 + c.reel() * 1.5;
    boule(
        c,
        [sommet[0], sommet[1] + 1.0, sommet[2]],
        r,
        feuille,
        fleurs,
    );
    true
}

pub fn champignon(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    let haut = 9 + c.de(7) as i32;
    let chapeau = if c.chance(0.5) {
        Bloc::ChapeauRouge
    } else {
        Bloc::ChapeauBrun
    };
    for y in -1..haut {
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            c.poser([o[0] + dx, sol + y, o[2] + dz], Bloc::Pied);
        }
    }
    let r = 5 + c.de(3) as i32;
    for dx in -r..=r {
        for dz in -r..=r {
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            if d > r as f32 + 0.4 {
                continue;
            }
            let y = sol + haut + ((r as f32 - d) * 0.7) as i32;
            c.poser([o[0] + dx, y, o[2] + dz], chapeau);
            if d > r as f32 - 1.0 {
                c.poser([o[0] + dx, y - 1, o[2] + dz], chapeau);
            } else if d > 0.5 && c.chance(0.4) {
                c.poser([o[0] + dx, y - 1, o[2] + dz], Bloc::Lumiere);
            }
        }
    }
    true
}

fn pierre_usee(c: &mut dyn Chantier) -> Bloc {
    match c.de(10) {
        0..=3 => Bloc::Pierre,
        4..=5 => Bloc::PierreMoussue,
        6..=7 => Bloc::PierreFendue,
        8 => Bloc::Pave,
        _ => Bloc::PaveMousse,
    }
}

fn fonder(c: &mut dyn Chantier, x: i32, y: i32, z: i32) {
    let Some(s) = c.sol(x, z) else { return };
    for yy in s - 1..y {
        c.poser([x, yy, z], Bloc::Pave);
    }
}

pub fn tour(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 6) else {
        return false;
    };
    let hauteur = 15 + c.de(8) as i32;
    let phase = c.reel() * TAU;
    let r = 5.0f32;
    for dx in -6i32..=6 {
        for dz in -6i32..=6 {
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            let (x, z) = (o[0] + dx, o[2] + dz);
            if d <= r + 0.5 {
                fonder(c, x, sol, z);
            }
            if d > r + 0.5 {
                continue;
            }
            let interieur = d < r - 1.3;
            if interieur {
                c.poser([x, sol - 1, z], Bloc::Pave);
                for y in 0..hauteur {
                    c.poser([x, sol + y, z], Bloc::Air);
                }
                if dx.abs() + dz.abs() >= 4 && c.chance(0.5) {
                    continue;
                }
                c.poser([x, sol + 6, z], Bloc::Planches);
                continue;
            }
            let a = (dz as f32).atan2(dx as f32);
            let cime = hauteur - ((a * 2.0 + phase).sin().abs() * 7.0) as i32 - c.de(3) as i32;
            let creneau = cime >= hauteur - 2 && ((a * 8.0 / TAU).round() as i32) % 2 == 0;
            let cime = if creneau { cime + 1 } else { cime };
            for y in 0..cime {
                let porte = dz == 0 && dx > 0 && y < 2;
                let fenetre = (y == 5 || y == 11) && (dx == 0 || dz == 0) && !porte;
                if porte || fenetre {
                    c.poser([x, sol + y, z], Bloc::Air);
                } else {
                    let b = pierre_usee(c);
                    c.poser([x, sol + y, z], b);
                }
            }
        }
    }
    let coffre = [o[0] - 2, sol, o[2] + 1];
    c.poser(coffre, Bloc::Coffre);
    c.coffre(coffre, "minecraft:chests/simple_dungeon");
    c.poser([o[0] - 2, sol, o[2] - 1], Bloc::Tonneau);
    for _ in 0..22 {
        let a = c.reel() * TAU;
        let d = 5.0 + c.reel() * 4.0;
        let (x, z) = (
            o[0] + (a.cos() * d).round() as i32,
            o[2] + (a.sin() * d).round() as i32,
        );
        let Some(s) = c.sol(x, z) else { continue };
        let b = if c.chance(0.3) {
            Bloc::Gravier
        } else {
            pierre_usee(c)
        };
        c.poser([x, s - 1, z], b);
        if c.chance(0.4) {
            let b = pierre_usee(c);
            c.remplir([x, s, z], b);
        }
    }
    true
}

pub fn cercle(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 10) else {
        return false;
    };
    let n = 9 + c.de(4);
    let rayon = 7.0 + c.reel() * 2.0;
    for dx in -10i32..=10 {
        for dz in -10i32..=10 {
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            if (d - rayon).abs() > 1.2 && d > 2.5 {
                continue;
            }
            let (x, z) = (o[0] + dx, o[2] + dz);
            let Some(s) = c.sol(x, z) else { continue };
            let b = if c.chance(0.5) {
                Bloc::Mousse
            } else if c.chance(0.5) {
                Bloc::Gravier
            } else {
                Bloc::PaveMousse
            };
            c.poser([x, s - 1, z], b);
        }
    }
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let (x, z) = (
            o[0] + (a.cos() * rayon).round() as i32,
            o[2] + (a.sin() * rayon).round() as i32,
        );
        let Some(s) = c.sol(x, z) else { continue };
        let pierre = if c.chance(0.5) {
            Bloc::Andesite
        } else {
            Bloc::PaveMousse
        };
        let haut = 3 + c.de(4) as i32;
        if c.chance(0.25) {
            for t in 0..haut {
                let p = [
                    x + (a.cos() * t as f32).round() as i32,
                    0,
                    z + (a.sin() * t as f32).round() as i32,
                ];
                let Some(s2) = c.sol(p[0], p[2]) else {
                    continue;
                };
                c.poser([p[0], s2, p[2]], pierre);
            }
            continue;
        }
        let large = c.chance(0.4);
        for y in 0..haut {
            c.poser([x, s + y, z], pierre);
            if large && y < haut - 1 {
                c.poser(
                    [
                        x + a.sin().round() as i32,
                        s + y,
                        z - a.cos().round() as i32,
                    ],
                    pierre,
                );
            }
        }
        if c.chance(0.3) {
            c.remplir([x, s + haut, z], Bloc::TapisMousse);
        }
    }
    for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        c.poser([o[0] + dx, sol, o[2] + dz], Bloc::PierreSculptee);
    }
    c.poser([o[0], sol + 1, o[2]], Bloc::Lanterne);
    true
}

fn tente(c: &mut dyn Chantier, o: [i32; 3], est: bool, laine: Bloc) {
    for l in 0..6 {
        for (h, w) in [(0, 3), (1, 2), (2, 1), (3, 0)] {
            for s in [-w, w] {
                let (x, z) = if est {
                    (o[0] + l, o[2] + s)
                } else {
                    (o[0] + s, o[2] + l)
                };
                c.poser([x, o[1] + h, z], laine);
                if h == 0 {
                    fonder(c, x, o[1], z);
                }
            }
        }
    }
}

pub fn campement(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 10) else {
        return false;
    };
    c.poser([o[0], sol, o[2]], Bloc::Feu);
    for (dx, dz) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
        if c.chance(0.6) {
            c.poser([o[0] + dx, sol, o[2] + dz], Bloc::Buche);
        }
    }
    let couleurs = [Bloc::LaineRouge, Bloc::LaineBrune, Bloc::LaineBlanche];
    let tentes = 2 + c.de(2);
    for i in 0..tentes {
        let a = i as f32 / tentes as f32 * TAU + c.reel();
        let p = [
            o[0] + (a.cos() * 8.0).round() as i32 - 3,
            0,
            o[2] + (a.sin() * 8.0).round() as i32 - 3,
        ];
        let Some(s) = terrain(c, [p[0] + 3, 0, p[2] + 3], 3) else {
            continue;
        };
        let couleur = couleurs[c.de(3) as usize];
        let est = c.chance(0.5);
        tente(c, [p[0], s, p[2]], est, couleur);
    }
    let coffre = [o[0] + 3, sol, o[2] - 3];
    c.poser(coffre, Bloc::Coffre);
    c.coffre(coffre, "minecraft:chests/village/village_weaponsmith");
    c.poser([o[0] + 4, sol, o[2] - 3], Bloc::Tonneau);
    c.poser([o[0] - 3, sol, o[2] + 3], Bloc::Paille);
    c.poser([o[0] - 4, sol, o[2] + 3], Bloc::Paille);
    c.poser([o[0] - 3, sol + 1, o[2] + 3], Bloc::Paille);
    for k in 0..3 {
        c.poser([o[0] + 3 + k, sol, o[2] + 4], Bloc::Barriere);
    }
    true
}

fn dir(a: f32) -> [f32; 2] {
    [a.cos(), a.sin()]
}

fn cercle_plein(c: &mut dyn Chantier, centre: [f32; 2], y: i32, r: f32, b: Bloc) {
    let n = r.ceil() as i32;
    for dx in -n..=n {
        for dz in -n..=n {
            if ((dx * dx + dz * dz) as f32) <= r * r {
                c.poser(
                    [
                        centre[0].round() as i32 + dx,
                        y,
                        centre[1].round() as i32 + dz,
                    ],
                    b,
                );
            }
        }
    }
}

fn bande(y: i32, phase: i32) -> Bloc {
    match (y + phase).div_euclid(2).rem_euclid(6) {
        0 => Bloc::TerreCuiteOrange,
        1 => Bloc::TerreCuiteRouge,
        2 => Bloc::TerreCuite,
        3 => Bloc::TerreCuiteBlanche,
        4 => Bloc::TerreCuiteBrune,
        _ => Bloc::GresRouge,
    }
}

pub fn aiguille(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    let phase = c.de(12) as i32;
    let colonne = |c: &mut dyn Chantier, base: [f32; 2], h: i32, r0: f32| {
        let mut p = base;
        for y in -3..h {
            let t = y.max(0) as f32 / h as f32;
            let r = r0 * (1.0 - 0.65 * t) + 0.6;
            p[0] += (y as f32 * 0.35).sin() * 0.25;
            cercle_plein(c, p, sol + y, r, bande(y, phase));
        }
    };
    let h = 14 + c.de(16) as i32;
    let r0 = 2.6 + c.reel() * 1.6;
    let base = [o[0] as f32, o[2] as f32];
    colonne(c, base, h, r0);
    if c.chance(0.35) {
        let a = c.reel() * TAU;
        let d = dir(a);
        let ecart = 9.0 + c.reel() * 4.0;
        let autre = [base[0] + d[0] * ecart, base[1] + d[1] * ecart];
        let h2 = h - 2 - c.de(4) as i32;
        colonne(c, autre, h2, r0 * 0.8);
        let haut = (h.min(h2) - 3) as f32;
        let n = (ecart * 2.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let y = sol as f32 + haut + (t * std::f32::consts::PI).sin() * 2.5;
            let p = [base[0] + d[0] * ecart * t, base[1] + d[1] * ecart * t];
            for dy in 0..2 {
                cercle_plein(c, p, y as i32 + dy, 1.3, bande(y as i32 - sol + dy, phase));
            }
        }
    }
    true
}

pub fn squelette(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    let a = c.reel() * TAU;
    let d = dir(a);
    let perp = [-d[1], d[0]];
    let longueur = 14 + c.de(7) as i32;
    let debut = -(longueur / 2);
    let enfoui = c.de(3) as i32;
    for t in debut..debut + longueur {
        let x = (o[0] as f32 + d[0] * t as f32).round() as i32;
        let z = (o[2] as f32 + d[1] * t as f32).round() as i32;
        c.poser([x, sol - 1 - enfoui + 1, z], Bloc::Os);
        c.poser([x, sol - enfoui + 1, z], Bloc::Os);
        let k = t - debut;
        if k >= 3 && k < longueur - 3 && k % 3 == 0 {
            let milieu = (k as f32 / longueur as f32 * std::f32::consts::PI).sin();
            let hr = (4.0 + milieu * 4.0) as i32;
            for cote in [-1.0f32, 1.0] {
                for h in 0..=hr {
                    let u = h as f32 / hr as f32;
                    let ecart = 1.0 + (u * std::f32::consts::PI).sin() * 3.5 * milieu.max(0.5);
                    let px = (x as f32 + perp[0] * cote * ecart).round() as i32;
                    let pz = (z as f32 + perp[1] * cote * ecart).round() as i32;
                    c.poser([px, sol - enfoui + 1 + h, pz], Bloc::Os);
                }
            }
        }
    }
    let tete = [
        (o[0] as f32 - d[0] * (longueur / 2 + 3) as f32).round() as i32,
        (o[2] as f32 - d[1] * (longueur / 2 + 3) as f32).round() as i32,
    ];
    for dx in -2..=1 {
        for dz in -2..=1 {
            for dy in 0..3 {
                c.poser([tete[0] + dx, sol - enfoui + dy, tete[1] + dz], Bloc::Os);
            }
        }
    }
    for (dx, dz) in [(-2, -2), (1, -2), (-2, 1), (1, 1)] {
        c.poser([tete[0] + dx, sol - enfoui + 2, tete[1] + dz], Bloc::Air);
    }
    true
}

fn marche(
    c: &mut dyn Chantier,
    o: [i32; 3],
    longueur: i32,
    tourne: u32,
    mut f: impl FnMut(&mut dyn Chantier, [i32; 2], i32),
) {
    let mut p = [o[0], o[2]];
    let mut sens = c.de(4);
    for i in 0..longueur {
        if c.de(tourne) == 0 {
            sens = (sens + if c.chance(0.5) { 1 } else { 3 }) % 4;
        }
        let (dx, dz) = [(1, 0), (0, 1), (-1, 0), (0, -1)][sens as usize];
        let suivant = [p[0] + dx, p[1] + dz];
        if (suivant[0] - o[0]).abs() > 14 || (suivant[1] - o[2]).abs() > 14 {
            sens = (sens + 2) % 4;
            continue;
        }
        p = suivant;
        f(c, p, i);
    }
}

pub fn haie(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let longueur = 26 + c.de(22) as i32;
    marche(c, o, longueur, 9, |c, p, _| {
        if c.chance(0.08) {
            return;
        }
        let Some(s) = c.sol(p[0], p[1]) else { return };
        c.remplir([p[0], s, p[1]], Bloc::FeuilleChene);
        if c.chance(0.85) {
            c.remplir([p[0], s + 1, p[1]], Bloc::FeuilleChene);
        }
        if c.chance(0.04) {
            for y in 0..4 {
                c.poser([p[0], s + y, p[1]], Bloc::Rondin);
            }
            boule(
                c,
                [p[0] as f32, (s + 5) as f32, p[1] as f32],
                2.6,
                Bloc::FeuilleChene,
                0.0,
            );
        }
    });
    true
}

pub fn muret(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let longueur = 10 + c.de(14) as i32;
    marche(c, o, longueur, 7, |c, p, _| {
        if c.chance(0.12) {
            return;
        }
        let Some(s) = c.sol(p[0], p[1]) else { return };
        let b = if c.chance(0.5) {
            Bloc::Pave
        } else {
            Bloc::PaveMousse
        };
        c.poser([p[0], s, p[1]], b);
        if c.chance(0.45) {
            c.poser([p[0], s + 1, p[1]], Bloc::PaveMousse);
        }
    });
    true
}

fn culture(c: &mut dyn Chantier) -> Bloc {
    match c.de(7) {
        0 => Bloc::Ble,
        1 => Bloc::Carotte,
        2 => Bloc::PommeDeTerre,
        3 => Bloc::Betterave,
        4 => Bloc::Chou,
        5 => Bloc::Oignon,
        _ => Bloc::Tomate,
    }
}

pub fn champ(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    let mut rang = culture(c);
    let riziere = c.chance(0.5);
    for dz in -5i32..=5 {
        if dz.rem_euclid(4) == 1 {
            rang = culture(c);
        }
        for dx in -5i32..=5 {
            let (x, z) = (o[0] + dx, o[2] + dz);
            let Some(s) = c.sol(x, z) else { continue };
            if (s - sol).abs() > 1 {
                continue;
            }
            if dx.abs() == 5 || dz.abs() == 5 {
                if c.chance(0.55) {
                    c.poser([x, s, z], Bloc::Barriere);
                }
                continue;
            }
            if dz == 0 {
                if riziere {
                    c.poser([x, s - 1, z], Bloc::Riz);
                    c.poser([x, s, z], Bloc::Panicule);
                } else {
                    c.poser([x, s - 1, z], Bloc::Eau);
                }
                continue;
            }
            c.poser([x, s - 1, z], Bloc::Labour);
            if c.chance(0.75) {
                c.poser([x, s, z], rang);
            }
        }
    }
    let ep = [o[0] + 3, o[2] - 3];
    if let Some(s) = c.sol(ep[0], ep[1]) {
        c.poser([ep[0], s, ep[1]], Bloc::Barriere);
        c.poser([ep[0], s + 1, ep[1]], Bloc::Paille);
        c.poser([ep[0], s + 2, ep[1]], Bloc::Citrouille);
    }
    true
}

fn petit_arbre(c: &mut dyn Chantier, x: i32, z: i32) {
    let Some(s) = c.sol(x, z) else { return };
    let h = 3 + c.de(2) as i32;
    for y in 0..h {
        c.poser([x, s + y, z], Bloc::Rondin);
    }
    let feuille = match c.de(3) {
        0 => Bloc::FeuilleCerisier,
        1 => Bloc::FeuilleAzalee,
        _ => Bloc::FeuilleChene,
    };
    boule(c, [x as f32, (s + h) as f32, z as f32], 2.4, feuille, 0.0);
}

pub fn verger(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let n = 3 + c.de(2) as i32;
    for i in 0..n {
        for j in 0..n {
            if c.chance(0.15) {
                continue;
            }
            petit_arbre(c, o[0] - 7 + i * 5, o[2] - 7 + j * 5);
        }
    }
    true
}

pub fn potager(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    for dx in -4i32..=4 {
        for dz in -3i32..=3 {
            let (x, z) = (o[0] + dx, o[2] + dz);
            let Some(s) = c.sol(x, z) else { continue };
            if (s - sol).abs() > 1 {
                continue;
            }
            if dx.abs() == 4 || dz.abs() == 3 {
                if !(dz == 3 && dx == 0) {
                    c.poser([x, s, z], Bloc::Barriere);
                }
                continue;
            }
            if dx == 0 {
                continue;
            }
            c.poser([x, s - 1, z], Bloc::Labour);
            let b = culture(c);
            c.poser([x, s, z], b);
        }
    }
    c.poser([o[0] + 5, sol, o[2] - 3], Bloc::Composteur);
    c.poser([o[0] + 5, sol, o[2] - 2], Bloc::Ruche);
    true
}

pub fn pic_glace(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let n = 2 + c.de(3);
    for _ in 0..n {
        let x = o[0] + c.de(13) as i32 - 6;
        let z = o[2] + c.de(13) as i32 - 6;
        let Some(s) = c.sol(x, z) else { continue };
        let h = 10 + c.de(17) as i32;
        let r0 = 1.4 + c.reel() * 1.2;
        for y in -2..h {
            let t = y.max(0) as f32 / h as f32;
            let r = r0 * (1.0 - t) + 0.3;
            cercle_plein(c, [x as f32, z as f32], s + y, r, Bloc::Glace);
            if r > 1.2 {
                c.poser([x, s + y, z], Bloc::GlaceBleue);
            }
        }
    }
    true
}

pub fn arbre_givre(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(s) = c.sol(o[0], o[2]) else {
        return false;
    };
    let h = 6 + c.de(6) as i32;
    for y in 0..h {
        c.poser([o[0], s + y, o[2]], Bloc::Pieu);
    }
    for _ in 0..3 + c.de(3) {
        let y = s + 2 + c.de((h - 2) as u32) as i32;
        let d = dir(c.reel() * TAU);
        let l = 2 + c.de(3) as i32;
        for t in 1..=l {
            let p = [
                o[0] + (d[0] * t as f32).round() as i32,
                y + t / 2,
                o[2] + (d[1] * t as f32).round() as i32,
            ];
            c.poser(p, Bloc::Epicea);
            c.remplir([p[0], p[1] + 1, p[2]], Bloc::Neige);
        }
    }
    c.remplir([o[0], s + h, o[2]], Bloc::Neige);
    true
}

pub fn entree_mine(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = c.sol(o[0], o[2]) else {
        return false;
    };
    let sens = c.de(4) as usize;
    let (dx, dz) = [(1, 0), (0, 1), (-1, 0), (0, -1)][sens];
    let (px, pz) = (-dz, dx);
    let longueur = 16;
    for d in -1..longueur {
        let fond = sol - (d.max(0) as f32 * 0.8) as i32;
        let (cx, cz) = (o[0] + dx * d, o[2] + dz * d);
        for l in -2i32..=2 {
            for h in -1..=4 {
                let p = [cx + px * l, fond + h, cz + pz * l];
                let bord = l.abs() == 2 || h == -1 || h == 4;
                if bord {
                    let b = if d % 4 == 0 && l.abs() == 2 && h >= 0 {
                        Bloc::Pieu
                    } else if d % 4 == 0 && h == 4 {
                        Bloc::Planches
                    } else if h == -1 {
                        Bloc::ArdoisePolie
                    } else {
                        Bloc::Ardoise
                    };
                    if d < 1 && h == 4 && l.abs() < 2 {
                        c.poser(p, Bloc::PierreSculptee);
                    } else if d < 1 && h < 4 && l.abs() < 2 {
                        continue;
                    } else {
                        c.poser(p, b);
                    }
                } else {
                    c.poser(p, Bloc::Air);
                }
            }
        }
        if d >= 1 {
            c.poser([cx, fond, cz], Bloc::Rail);
        }
        if d % 4 == 2 {
            c.poser([cx + px, fond + 3, cz + pz], Bloc::Lanterne);
        }
    }
    let fond = sol - ((longueur - 1) as f32 * 0.8) as i32;
    let coffre = [
        o[0] + dx * (longueur - 1) + px,
        fond,
        o[2] + dz * (longueur - 1) + pz,
    ];
    c.poser(coffre, Bloc::Coffre);
    c.coffre(coffre, "minecraft:chests/abandoned_mineshaft");
    true
}

pub fn coulee(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let longueur = 18 + c.de(14) as i32;
    marche(c, o, longueur, 5, |c, p, i| {
        let largeur = 1 + (i % 5 == 0) as i32;
        for dx in -largeur..=largeur {
            for dz in -largeur..=largeur {
                let (x, z) = (p[0] + dx, p[1] + dz);
                let Some(s) = c.sol(x, z) else { continue };
                let coeur = dx == 0 && dz == 0;
                let b = if coeur && c.chance(0.5) {
                    Bloc::Magma
                } else if c.chance(0.15) {
                    Bloc::Obsidienne
                } else if c.chance(0.5) {
                    Bloc::PierreNoire
                } else {
                    Bloc::Basalte
                };
                c.poser([x, s - 1, z], b);
            }
        }
    });
    true
}

pub fn camp_orque(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 10) else {
        return false;
    };
    let rayon = 9.0;
    let n = 56;
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        if a < 0.35 {
            continue;
        }
        let x = o[0] + (a.cos() * rayon).round() as i32;
        let z = o[2] + (a.sin() * rayon).round() as i32;
        let Some(s) = c.sol(x, z) else { continue };
        let h = 3 + c.de(2) as i32;
        for y in -1..h {
            c.poser([x, s + y, z], Bloc::Pieu);
        }
        c.poser([x, s + h, z], Bloc::Barriere);
    }
    for (dx, dz) in [(-4, -3), (2, 2)] {
        let Some(s) = c.sol(o[0] + dx, o[2] + dz) else {
            continue;
        };
        let est = c.chance(0.5);
        tente(c, [o[0] + dx, s, o[2] + dz], est, Bloc::LaineBrune);
    }
    for y in 0..4 {
        c.poser([o[0], sol + y, o[2] - 5], Bloc::Os);
    }
    c.poser([o[0], sol + 4, o[2] - 5], Bloc::Crane);
    c.poser([o[0] + 3, sol, o[2] - 2], Bloc::Feu);
    let coffre = [o[0] - 5, sol, o[2] + 4];
    c.poser(coffre, Bloc::Coffre);
    c.coffre(coffre, "minecraft:chests/pillager_outpost");
    for _ in 0..6 {
        let x = o[0] + c.de(15) as i32 - 7;
        let z = o[2] + c.de(15) as i32 - 7;
        if let Some(s) = c.sol(x, z) {
            c.remplir([x, s, z], Bloc::Os);
        }
    }
    true
}

pub fn sanctuaire_elfe(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 7) else {
        return false;
    };
    for dx in -7i32..=7 {
        for dz in -7i32..=7 {
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            if d > 7.5 {
                continue;
            }
            let (x, z) = (o[0] + dx, o[2] + dz);
            let Some(s) = c.sol(x, z) else { continue };
            if d < 2.0 {
                c.poser([x, sol - 1, z], Bloc::Eau);
                for y in sol..s {
                    c.poser([x, y, z], Bloc::Air);
                }
                if c.chance(0.4) {
                    c.poser([x, sol, z], Bloc::Nenuphar);
                }
            } else if d < 3.2 {
                c.poser([x, sol - 1, z], Bloc::Calcite);
            } else {
                c.poser([x, s - 1, z], Bloc::Mousse);
                if c.chance(0.3) {
                    c.remplir([x, s, z], Bloc::Fleurs);
                }
            }
        }
    }
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU;
        let x = o[0] + (a.cos() * 6.0).round() as i32;
        let z = o[2] + (a.sin() * 6.0).round() as i32;
        let Some(s) = c.sol(x, z) else { continue };
        for y in 0..6 {
            c.poser([x, s + y, z], Bloc::Bouleau);
        }
        boule(
            c,
            [x as f32, (s + 6) as f32, z as f32],
            2.2,
            Bloc::FeuilleAzalee,
            0.5,
        );
    }
    c.poser([o[0] + 3, sol, o[2]], Bloc::Lutrin);
    c.poser([o[0] - 3, sol, o[2]], Bloc::Lanterne);
    true
}

pub fn crypte(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 4) else {
        return false;
    };
    for dx in -3i32..=3 {
        for dz in -4i32..=4 {
            let (x, z) = (o[0] + dx, o[2] + dz);
            fonder(c, x, sol, z);
            for y in 0..5 {
                let mur = dx.abs() == 3 || dz.abs() == 4;
                let b = if y == 4 {
                    Bloc::Dalle
                } else if mur && !(dz == -4 && dx == 0 && y < 2) {
                    pierre_usee(c)
                } else {
                    Bloc::Air
                };
                if y == 4 && (dx.abs() == 3 || dz.abs() == 4) {
                    c.poser([x, sol + y, z], Bloc::PierreSculptee);
                } else {
                    c.poser([x, sol + y, z], b);
                }
            }
        }
    }
    let bas = sol - 8;
    for dx in -5i32..=5 {
        for dz in -6i32..=6 {
            for y in -1..=4 {
                let bord = dx.abs() == 5 || dz.abs() == 6 || y == -1 || y == 4;
                let b = if bord {
                    if c.chance(0.3) {
                        Bloc::PierreMoussue
                    } else {
                        Bloc::Ardoise
                    }
                } else if y == 3 && c.chance(0.12) {
                    Bloc::Toile
                } else {
                    Bloc::Air
                };
                c.poser([o[0] + dx, bas + y, o[2] + dz], b);
            }
        }
    }
    for i in 0..8 {
        let y = sol - 1 - i;
        let z = o[2] - 3 + i.min(6);
        for l in -1..=0 {
            for h in 0..3 {
                c.poser([o[0] + l, y + h, z], Bloc::Air);
            }
            c.poser([o[0] + l, y - 1, z], Bloc::Ardoise);
        }
    }
    for (dx, dz) in [(-3, 3), (3, 3)] {
        c.poser([o[0] + dx, bas, o[2] + dz], Bloc::PierreSculptee);
        c.poser([o[0] + dx, bas, o[2] + dz + 1], Bloc::PierreSculptee);
    }
    for (dx, dz) in [(-4, -5), (4, -5)] {
        let p = [o[0] + dx, bas, o[2] + dz];
        c.poser(p, Bloc::Coffre);
        c.coffre(p, "minecraft:chests/simple_dungeon");
    }
    c.poser([o[0], bas + 3, o[2]], Bloc::Lanterne2);
    true
}

pub fn repaire(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 3) else {
        return false;
    };
    for dx in -3i32..=3 {
        for dz in -2i32..=2 {
            let (x, z) = (o[0] + dx, o[2] + dz);
            fonder(c, x, sol, z);
            c.poser([x, sol - 1, z], Bloc::Planches);
            for y in 0..4 {
                let mur = (dz == -2 || dx.abs() == 3) && y < 3;
                let toit = y == 3 - (dz + 2) / 2;
                let b = if toit {
                    Bloc::Planches
                } else if mur {
                    if (dx.abs() == 3 && dz.abs() == 2) || c.chance(0.2) {
                        Bloc::Pieu
                    } else {
                        Bloc::Planches
                    }
                } else {
                    Bloc::Air
                };
                c.poser([x, sol + y, z], b);
            }
        }
    }
    c.poser([o[0] - 2, sol, o[2] - 1], Bloc::Tonneau);
    let coffre = [o[0] + 2, sol, o[2] - 1];
    c.poser(coffre, Bloc::Coffre);
    c.coffre(coffre, "minecraft:chests/village/village_weaponsmith");
    c.poser([o[0], sol, o[2] + 5], Bloc::Feu);
    for dx in -4i32..=4 {
        if c.chance(0.6)
            && let Some(s) = c.sol(o[0] + dx, o[2] + 7)
        {
            c.poser([o[0] + dx, s, o[2] + 7], Bloc::Barriere);
        }
    }
    true
}

pub fn volcan(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    use crate::volcan_carte::{CENTRE, COULEES, CRATERE, RAYON};
    let (x0, z0) = (o[0].div_euclid(16) * 16, o[2].div_euclid(16) * 16);
    let (r, k) = (RAYON as f32, CRATERE as f32);
    let polaire = |x: i32, z: i32| {
        let (dx, dz) = ((x - CENTRE[0]) as f32, (z - CENTRE[1]) as f32);
        ((dx * dx + dz * dz).sqrt(), dz.atan2(dx))
    };
    if polaire(x0 + 8, z0 + 8).0 > r + 120.0 {
        return false;
    }
    for x in x0..x0 + 16 {
        for z in z0..z0 + 16 {
            let (d, angle) = polaire(x, z);
            if d > r + 110.0 || !c.sec(x, z) {
                continue;
            }
            let Some(s) = c.sol(x, z) else { continue };
            if s <= 66 {
                for y in s - 3..s {
                    c.poser([x, y, z], Bloc::Sable);
                }
                continue;
            }
            let t = d / r;
            if t > 0.95 || (t > 0.78 && c.reel() > (0.95 - t) / 0.17) {
                continue;
            }
            let haut = if d < k * 2.0 {
                if c.chance(0.3) {
                    Bloc::Magma
                } else {
                    Bloc::PierreNoire
                }
            } else {
                match c.de(10) {
                    0..=3 => Bloc::Roche,
                    4 | 5 => Bloc::Andesite,
                    6 => Bloc::Tuf,
                    7 => Bloc::Gravier,
                    8 => Bloc::Pave,
                    _ => Bloc::Roche,
                }
            };
            for y in s - 3..s {
                c.poser([x, y, z], if y == s - 1 { haut } else { Bloc::Roche });
            }
            let coulee = COULEES.iter().any(|a| {
                let ecart = (angle - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                ecart.abs() * d < 1.6
            });
            if d < k * 0.6 || (coulee && d > k * 0.9 && d < r * 0.3) {
                c.poser([x, s - 1, z], Bloc::Lave);
            } else if d > k * 0.7 && d < k * 1.1 && c.chance(0.05) {
                c.poser([x, s, z], Bloc::FeuSignal);
            }
        }
    }
    true
}

pub fn arbre_mort(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 1) else {
        return false;
    };
    let [x, _, z] = o;
    if c.chance(0.25) {
        let (dx, dz) = if c.chance(0.5) { (1, 0) } else { (0, 1) };
        for i in 0..3 + c.de(3) as i32 {
            c.poser([x + dx * i, sol, z + dz * i], Bloc::Chene);
        }
        return true;
    }
    let haut = if c.chance(0.3) { 2 + c.de(2) as i32 } else { 5 + c.de(5) as i32 };
    for y in 0..haut {
        c.poser([x, sol + y, z], Bloc::Chene);
    }
    if haut > 4 {
        for _ in 0..2 + c.de(2) {
            let (dx, dz) = [(1, 0), (-1, 0), (0, 1), (0, -1)][c.de(4) as usize];
            let depart = sol + 2 + c.de((haut - 3) as u32) as i32;
            for i in 1..=1 + c.de(3) as i32 {
                c.poser([x + dx * i, depart + i / 2, z + dz * i], Bloc::Chene);
            }
        }
    }
    true
}

pub fn orgues(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    if terrain(c, o, 3).is_none() {
        return false;
    }
    for _ in 0..6 + c.de(9) {
        let (x, z) = (o[0] + c.de(11) as i32 - 5, o[2] + c.de(11) as i32 - 5);
        let Some(s) = c.sol(x, z) else { continue };
        let h = 2 + c.de(8) as i32;
        for y in s - 1..s + h {
            c.poser([x, y, z], Bloc::Basalte);
        }
        if c.chance(0.4) {
            c.poser([x, s + h - 1, z], Bloc::BasalteLisse);
        }
    }
    true
}

pub fn fumerolle(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(s) = terrain(c, o, 2) else {
        return false;
    };
    let [x, _, z] = o;
    if c.chance(0.4) {
        for dx in -1..=1 {
            for dz in -1..=1 {
                c.poser([x + dx, s - 2, z + dz], Bloc::Magma);
                c.poser([x + dx, s - 1, z + dz], Bloc::Eau);
            }
        }
        for (dx, dz) in [(-2, 0), (2, 0), (0, -2), (0, 2), (-2, -1), (2, 1), (-1, 2), (1, -2)] {
            c.poser([x + dx, s - 1, z + dz], Bloc::Tuf);
        }
        return true;
    }
    for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        c.poser([x + dx, s, z + dz], Bloc::PierreNoire);
        c.poser([x + dx, s - 1, z + dz], Bloc::Magma);
    }
    c.poser([x, s - 1, z], Bloc::Magma);
    c.poser([x, s, z], Bloc::FeuSignal);
    true
}

pub fn obelisque(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(s) = terrain(c, o, 2) else {
        return false;
    };
    let [x, _, z] = o;
    for dx in -1..=1 {
        for dz in -1..=1 {
            c.poser([x + dx, s - 1, z + dz], Bloc::PierreNoirePolie);
            c.poser([x + dx, s, z + dz], Bloc::PierreNoirePolie);
        }
    }
    let h = 7 + c.de(6) as i32;
    for y in 1..h {
        c.poser([x, s + y, z], if y % 4 == 0 { Bloc::PierreNoireSculptee } else { Bloc::PierreNoire });
    }
    c.poser([x, s + h, z], Bloc::ObsidiennePleureuse);
    true
}

pub fn sanctuaire_lunaire(c: &mut dyn Chantier, o: [i32; 3]) -> bool {
    let Some(sol) = terrain(c, o, 4) else {
        return false;
    };
    for dx in -4i32..=4 {
        for dz in -4i32..=4 {
            let d = ((dx * dx + dz * dz) as f32).sqrt();
            let (x, z) = (o[0] + dx, o[2] + dz);
            if d < 2.6 {
                c.poser([x, sol - 1, z], Bloc::Eau);
                c.poser([x, sol - 2, z], Bloc::Calcite);
            } else if d < 4.4 {
                c.poser([x, sol - 1, z], Bloc::Calcite);
                c.poser([x, sol, z], Bloc::Air);
            }
        }
    }
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU;
        let x = o[0] + (a.cos() * 7.0).round() as i32;
        let z = o[2] + (a.sin() * 7.0).round() as i32;
        let Some(s) = c.sol(x, z) else { continue };
        let h = 3 + c.de(4) as i32;
        for y in -1..h {
            c.poser([x, s + y, z], Bloc::Calcite);
        }
        c.poser([x, s + h, z], Bloc::Amethyste);
    }
    c.poser([o[0], sol, o[2]], Bloc::Amethyste);
    c.poser([o[0], sol + 1, o[2]], Bloc::Lanterne2);
    true
}

struct Contexte<'a> {
    ctx: &'a mut dyn FeatureContext,
    cles: &'a [BlockKey],
    cache: Vec<Option<BlockState>>,
    air: Option<BlockState>,
}

impl Contexte<'_> {
    fn etat(&mut self, b: Bloc) -> BlockState {
        let i = BLOCS.iter().position(|(x, _, _)| *x == b).unwrap_or(0);
        if let Some(e) = self.cache[i] {
            return e;
        }
        let e = self.ctx.state_with(self.cles[i], BLOCS[i].2);
        self.cache[i] = Some(e);
        e
    }
}

impl Chantier for Contexte<'_> {
    fn hasard(&mut self) -> u32 {
        self.ctx.random().next_int() as u32
    }
    fn sol(&mut self, x: i32, z: i32) -> Option<i32> {
        self.ctx.height(HeightmapType::WorldSurfaceWg, x, z)
    }
    fn libre(&mut self, p: [i32; 3]) -> bool {
        self.ctx.block(p).is_some_and(|b| self.ctx.is_air(b))
    }
    fn sec(&mut self, x: i32, z: i32) -> bool {
        let surface = self.ctx.height(HeightmapType::WorldSurfaceWg, x, z);
        surface.is_some() && surface == self.ctx.height(HeightmapType::OceanFloorWg, x, z)
    }
    fn poser(&mut self, p: [i32; 3], b: Bloc) {
        if !self.ctx.ensure_can_write(p) {
            return;
        }
        let e = if b == Bloc::Air {
            match self.air {
                Some(a) => a,
                None => return,
            }
        } else {
            self.etat(b)
        };
        self.ctx.set_block(
            p,
            e,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
    fn coffre(&mut self, p: [i32; 3], table: &str) {
        let nbt: Compound = [("LootTable".into(), Tag::String(table.into()))]
            .into_iter()
            .collect();
        self.ctx.block_entity(p, nbt);
    }
}

#[derive(Clone, Copy)]
enum Genre {
    ChenGeant,
    BouleauGeant,
    Champignon,
    Tour,
    Cercle,
    Campement,
    Aiguille,
    Squelette,
    Haie,
    Muret,
    Champ,
    Verger,
    Potager,
    PicGlace,
    ArbreGivre,
    EntreeMine,
    Coulee,
    CampOrque,
    SanctuaireElfe,
    Crypte,
    Repaire,
    SanctuaireLunaire,
    Volcan,
    ArbreMort,
    Orgues,
    Fumerolle,
    Obelisque,
}

struct Decor {
    genre: Genre,
    cles: Vec<BlockKey>,
    air: BlockKey,
}

impl FeatureType for Decor {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let air = Some(context.state(self.air));
        let mut c = Contexte {
            ctx: context,
            cles: &self.cles,
            cache: vec![None; BLOCS.len()],
            air,
        };
        Ok(match self.genre {
            Genre::ChenGeant => arbre_geant(&mut c, origin, false),
            Genre::BouleauGeant => arbre_geant(&mut c, origin, true),
            Genre::Champignon => champignon(&mut c, origin),
            Genre::Tour => tour(&mut c, origin),
            Genre::Cercle => cercle(&mut c, origin),
            Genre::Campement => campement(&mut c, origin),
            Genre::Aiguille => aiguille(&mut c, origin),
            Genre::Squelette => squelette(&mut c, origin),
            Genre::Haie => haie(&mut c, origin),
            Genre::Muret => muret(&mut c, origin),
            Genre::Champ => champ(&mut c, origin),
            Genre::Verger => verger(&mut c, origin),
            Genre::Potager => potager(&mut c, origin),
            Genre::PicGlace => pic_glace(&mut c, origin),
            Genre::ArbreGivre => arbre_givre(&mut c, origin),
            Genre::EntreeMine => entree_mine(&mut c, origin),
            Genre::Coulee => coulee(&mut c, origin),
            Genre::Volcan => volcan(&mut c, origin),
            Genre::ArbreMort => arbre_mort(&mut c, origin),
            Genre::Orgues => orgues(&mut c, origin),
            Genre::Fumerolle => fumerolle(&mut c, origin),
            Genre::Obelisque => obelisque(&mut c, origin),
            Genre::CampOrque => camp_orque(&mut c, origin),
            Genre::SanctuaireElfe => sanctuaire_elfe(&mut c, origin),
            Genre::Crypte => crypte(&mut c, origin),
            Genre::Repaire => repaire(&mut c, origin),
            Genre::SanctuaireLunaire => sanctuaire_lunaire(&mut c, origin),
        })
    }
}

pub fn enregistrer(r: &mut dyn Registrar) {
    let cles: Vec<BlockKey> = BLOCS.iter().map(|(_, nom, _)| r.block_key(nom)).collect();
    let air = r.block_key("minecraft:air");
    for (nom, genre) in [
        ("chene_geant", Genre::ChenGeant),
        ("bouleau_geant", Genre::BouleauGeant),
        ("champignon_lumineux", Genre::Champignon),
        ("tour_ruinee", Genre::Tour),
        ("cercle_pierres", Genre::Cercle),
        ("campement", Genre::Campement),
        ("aiguille_roche", Genre::Aiguille),
        ("squelette_geant", Genre::Squelette),
        ("haie", Genre::Haie),
        ("muret", Genre::Muret),
        ("champ", Genre::Champ),
        ("verger", Genre::Verger),
        ("potager", Genre::Potager),
        ("pic_glace", Genre::PicGlace),
        ("arbre_givre", Genre::ArbreGivre),
        ("entree_mine", Genre::EntreeMine),
        ("coulee", Genre::Coulee),
        ("camp_orque", Genre::CampOrque),
        ("sanctuaire_elfe", Genre::SanctuaireElfe),
        ("crypte", Genre::Crypte),
        ("repaire", Genre::Repaire),
        ("sanctuaire_lunaire", Genre::SanctuaireLunaire),
        ("volcan", Genre::Volcan),
        ("arbre_mort", Genre::ArbreMort),
        ("orgues", Genre::Orgues),
        ("fumerolle", Genre::Fumerolle),
        ("obelisque", Genre::Obelisque),
    ] {
        r.register_feature_type(
            nom,
            Vec::new(),
            Decor {
                genre,
                cles: cles.clone(),
                air,
            },
        );
    }
}

#[cfg(test)]
mod apercu {
    use super::*;
    use std::collections::HashMap;

    struct Maquette {
        blocs: HashMap<[i32; 3], Bloc>,
        graine: u64,
    }

    impl Maquette {
        fn sol_naturel(x: i32, z: i32) -> i32 {
            64 + ((x as f32 * 0.15).sin() * 1.5 + (z as f32 * 0.11).cos() * 1.5) as i32
        }
    }

    impl Chantier for Maquette {
        fn hasard(&mut self) -> u32 {
            self.graine ^= self.graine << 13;
            self.graine ^= self.graine >> 7;
            self.graine ^= self.graine << 17;
            (self.graine >> 16) as u32
        }
        fn sol(&mut self, x: i32, z: i32) -> Option<i32> {
            let mut y = Self::sol_naturel(x, z);
            while self.blocs.get(&[x, y, z]).is_some_and(|b| *b != Bloc::Air) {
                y += 1;
            }
            Some(y)
        }
        fn sec(&mut self, _x: i32, _z: i32) -> bool {
            true
        }
        fn libre(&mut self, p: [i32; 3]) -> bool {
            p[1] >= Self::sol_naturel(p[0], p[2])
                && self.blocs.get(&p).is_none_or(|b| *b == Bloc::Air)
        }
        fn poser(&mut self, p: [i32; 3], b: Bloc) {
            self.blocs.insert(p, b);
        }
        fn coffre(&mut self, _: [i32; 3], _: &str) {}
    }

    #[test]
    #[ignore]
    fn exporter() {
        for (nom, f) in [
            (
                "chene_geant",
                (|c: &mut dyn Chantier| arbre_geant(c, [0, 0, 0], false))
                    as fn(&mut dyn Chantier) -> bool,
            ),
            ("bouleau_geant", |c| arbre_geant(c, [0, 0, 0], true)),
            ("champignon", |c| champignon(c, [0, 0, 0])),
            ("tour", |c| tour(c, [0, 0, 0])),
            ("cercle", |c| cercle(c, [0, 0, 0])),
            ("campement", |c| campement(c, [0, 0, 0])),
            ("aiguille", |c| aiguille(c, [0, 0, 0])),
            ("squelette", |c| squelette(c, [0, 0, 0])),
            ("haie", |c| haie(c, [0, 0, 0])),
            ("muret", |c| muret(c, [0, 0, 0])),
            ("champ", |c| champ(c, [0, 0, 0])),
            ("verger", |c| verger(c, [0, 0, 0])),
            ("potager", |c| potager(c, [0, 0, 0])),
            ("pic_glace", |c| pic_glace(c, [0, 0, 0])),
            ("arbre_givre", |c| arbre_givre(c, [0, 0, 0])),
            ("entree_mine", |c| entree_mine(c, [0, 0, 0])),
            ("coulee", |c| coulee(c, [0, 0, 0])),
            ("camp_orque", |c| camp_orque(c, [0, 0, 0])),
            ("sanctuaire_elfe", |c| sanctuaire_elfe(c, [0, 0, 0])),
            ("crypte", |c| crypte(c, [0, 0, 0])),
            ("repaire", |c| repaire(c, [0, 0, 0])),
            ("sanctuaire_lunaire", |c| sanctuaire_lunaire(c, [0, 0, 0])),
        ] {
            let mut m = Maquette {
                blocs: HashMap::new(),
                graine: 0x9E37_79B9_7F4A_7C15,
            };
            f(&mut m);
            let mut sortie = String::new();
            for x in -18..=18 {
                for z in -18..=18 {
                    let s = Maquette::sol_naturel(x, z);
                    for y in s - 3..s {
                        m.blocs.entry([x, y, z]).or_insert(Bloc::Mousse);
                    }
                }
            }
            for (p, b) in &m.blocs {
                if *b != Bloc::Air {
                    sortie.push_str(&format!("{} {} {} {:?}\n", p[0], p[1], p[2], b));
                }
            }
            std::fs::write(format!("/tmp/decor_{nom}.txt"), sortie).unwrap();
        }
    }
}
