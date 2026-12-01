use mod_api::{ClientHost, EntityRef, LevelRef, LoopContext, LoopSide, TravelMode};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

#[derive(Clone, Copy, Default)]
struct Touches {
    avant: bool,
    saut_avant: bool,
}

#[derive(Clone, Copy, Default)]
struct Prise {
    id: u32,
    sol: bool,
    cotes: [bool; 4],
}

struct Rebond {
    impulsion: Option<[f64; 3]>,
    recharge: u32,
    sauts: u32,
}

static TOUCHES: Mutex<Touches> = Mutex::new(Touches {
    avant: false,
    saut_avant: false,
});
static PRISE: Mutex<Prise> = Mutex::new(Prise {
    id: 0,
    sol: false,
    cotes: [false; 4],
});
static REBOND: Mutex<Rebond> = Mutex::new(Rebond {
    impulsion: None,
    recharge: 0,
    sauts: 0,
});
const NORMALES: [[f64; 2]; 4] = [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]];
const REBOND_HAUT: f64 = 0.66;
const REBOND_LARGE: f64 = 0.34;
const REBONDS_MAX: u32 = 3;
static HAUTEURS: LazyLock<Mutex<HashMap<u32, Suivi>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Clone, Copy)]
struct Suivi {
    y: f64,
    phase: f32,
    dy: f64,
    en_l_air: bool,
    rebond: f32,
    hisse: Option<f32>,
}

#[derive(Clone, Copy)]
struct Hisse {
    id: u32,
    tic: u32,
    y: f64,
    cible: f64,
}

static HISSE: Mutex<Option<Hisse>> = Mutex::new(None);
static SAUT_FRAIS: Mutex<bool> = Mutex::new(false);
static SOL_AVANT: Mutex<bool> = Mutex::new(false);
const DUREE_HISSE: f32 = 16.0;

pub struct Gestes {
    pub grimpe: Option<f32>,
    pub rebond: Option<f32>,
    pub hisse: Option<f32>,
}

const GRIMPANTS: [&str; 10] = [
    "minecraft:ladder",
    "minecraft:vine",
    "minecraft:weeping_vines",
    "minecraft:weeping_vines_plant",
    "minecraft:twisting_vines",
    "minecraft:twisting_vines_plant",
    "minecraft:cave_vines",
    "minecraft:cave_vines_plant",
    "minecraft:scaffolding",
    "minecraft:glow_lichen",
];
const DUREE_REBOND: f32 = 9.0;

pub fn touches(cles: &mod_api::MovementKeys) {
    let mut t = TOUCHES.lock().unwrap();
    let appui = cles.jump && !t.saut_avant;
    *t = Touches {
        avant: cles.forward,
        saut_avant: cles.jump,
    };
    drop(t);
    if !appui {
        return;
    }
    *SAUT_FRAIS.lock().unwrap() = true;
    let prise = *PRISE.lock().unwrap();
    if prise.sol || HISSE.lock().unwrap().is_some() {
        return;
    }
    let mut rebond = REBOND.lock().unwrap();
    if rebond.recharge > 0
        || rebond.sauts >= REBONDS_MAX
        || !crate::energie::peut(crate::energie::REBOND)
    {
        return;
    }
    let (mut nx, mut nz) = (0.0, 0.0);
    for (i, n) in NORMALES.iter().enumerate() {
        if prise.cotes[i] {
            nx += n[0];
            nz += n[1];
        }
    }
    let l = (nx * nx + nz * nz).sqrt();
    if l < 1e-6 {
        return;
    }
    rebond.impulsion = Some([nx / l * REBOND_LARGE, REBOND_HAUT, nz / l * REBOND_LARGE]);
    rebond.recharge = 8;
    rebond.sauts += 1;
    crate::energie::depenser(crate::energie::REBOND);
}

fn cotes(host: &dyn mod_api::Host, niveau: LevelRef, entite: EntityRef) -> [bool; 4] {
    let Some(p) = entite.position(host) else {
        return [false; 4];
    };
    let [l, h] = entite.dimensions(host).unwrap_or([0.6, 1.8]);
    let r = l / 2.0 - 0.02;
    [[0.15, 0.0], [-0.15, 0.0], [0.0, 0.15], [0.0, -0.15]].map(|[dx, dz]| {
        niveau
            .has_collisions(
                host,
                [
                    p[0] - r + dx,
                    p[1] + 0.3,
                    p[2] - r + dz,
                    p[0] + r + dx,
                    p[1] + h - 0.3,
                    p[2] + r + dz,
                ],
            )
            .unwrap_or(false)
    })
}

pub fn tick_client(host: &dyn ClientHost) {
    let Some(joueur) = host.local_player() else {
        return;
    };
    let entite = joueur.entity();
    let Some(niveau) = host.level(host.dimension()) else {
        return;
    };
    let yaw = entite.rotation(host).map_or(0.0, |r| r[0]);
    let sol = entite.on_ground(host).unwrap_or(true);
    let sol_avant = std::mem::replace(&mut *SOL_AVANT.lock().unwrap(), sol);
    *PRISE.lock().unwrap() = Prise {
        id: entite.id(),
        sol,
        cotes: cotes(host, niveau, entite),
    };
    let mut rebond = REBOND.lock().unwrap();
    rebond.recharge = rebond.recharge.saturating_sub(1);
    if sol {
        rebond.sauts = 0;
    }
    drop(rebond);
    let Some(p) = entite.position(host) else {
        return;
    };
    let mut hisse = HISSE.lock().unwrap();
    if let Some(h) = hisse.as_mut() {
        h.tic += 1;
        h.y = p[1];
        if h.id != entite.id() || h.tic > 24 || (sol && p[1] >= h.cible - 0.01) {
            *hisse = None;
            crate::ramper::signaler_hisse(false);
        }
        return;
    }
    let t = *TOUCHES.lock().unwrap();
    let frais = std::mem::take(&mut *SAUT_FRAIS.lock().unwrap());
    if !(frais && t.avant && (sol || sol_avant)) || !crate::energie::peut(crate::energie::HISSE) {
        return;
    }
    let (s, c) = yaw.to_radians().sin_cos();
    let (dx, dz) = (-s as f64, c as f64);
    let [l, h] = entite.dimensions(host).unwrap_or([0.6, 1.8]);
    let q = [p[0] + dx * (l / 2.0 + 0.3), p[2] + dz * (l / 2.0 + 0.3)];
    let (x, z, y0) = (q[0].floor(), q[1].floor(), (p[1] + 0.001).floor());
    let plein = |y: f64| {
        niveau
            .has_collisions(host, [x + 0.1, y + 0.1, z + 0.1, x + 0.9, y + 0.9, z + 0.9])
            .unwrap_or(true)
    };
    if !plein(y0 + 1.0) || plein(y0 + 2.0) || plein(y0 + 3.0) {
        return;
    }
    let r = l / 2.0 - 0.02;
    let dessus = niveau
        .has_collisions(
            host,
            [
                x + 0.5 - r,
                y0 + 2.01,
                z + 0.5 - r,
                x + 0.5 + r,
                y0 + 2.0 + h,
                z + 0.5 + r,
            ],
        )
        .unwrap_or(true);
    let tete = niveau
        .has_collisions(
            host,
            [
                p[0] - r,
                p[1] + h,
                p[2] - r,
                p[0] + r,
                y0 + 2.0 + h,
                p[2] + r,
            ],
        )
        .unwrap_or(true);
    if dessus || tete {
        return;
    }
    *hisse = Some(Hisse {
        id: entite.id(),
        tic: 0,
        y: p[1],
        cible: y0 + 2.0,
    });
    crate::energie::depenser(crate::energie::HISSE);
    crate::ramper::signaler_hisse(true);
}

pub fn voyager(context: &dyn LoopContext, event: &mut mod_api::LivingTravelEvent<'_>) {
    if context.side() != LoopSide::Client || event.mode != TravelMode::Air {
        return;
    }
    let prise = *PRISE.lock().unwrap();
    if prise.id != event.entity {
        return;
    }
    if let Some(impulsion) = REBOND.lock().unwrap().impulsion.take() {
        *event.velocity = impulsion;
        return;
    }
    if let Some(h) = *HISSE.lock().unwrap()
        && h.id == event.entity
    {
        event.velocity[1] = if h.y < h.cible + 0.05 {
            if h.tic < 4 { 0.04 } else { 0.2 }
        } else {
            event.velocity[1].max(0.0)
        };
    }
}

pub fn gestes(host: &dyn ClientHost, id: u32, age: f32) -> Gestes {
    let rien = Gestes {
        grimpe: None,
        rebond: None,
        hisse: None,
    };
    let Some(entite) = host.entity(id) else {
        return rien;
    };
    let Some(p) = entite.position(host) else {
        return rien;
    };
    let Some(niveau) = host.level(host.dimension()) else {
        return rien;
    };
    let sol = entite.on_ground(host).unwrap_or(true);
    let couche = matches!(
        entite.pose(host),
        Some("swimming" | "fall_flying" | "sleeping")
    );
    let mut hauteurs = HAUTEURS.lock().unwrap();
    if hauteurs.len() > 128 {
        hauteurs.clear();
    }
    let mut s = hauteurs.get(&id).copied().unwrap_or(Suivi {
        y: p[1],
        phase: 0.0,
        dy: 0.0,
        en_l_air: false,
        rebond: -100.0,
        hisse: None,
    });
    let hisse = crate::ramper::hisse(id);
    s.hisse = match (hisse, s.hisse) {
        (true, None) => Some(age),
        (true, debut) => debut,
        (false, _) => None,
    };
    let dy = p[1] - s.y;
    if dy.abs() > 1e-4 {
        s.phase += (dy * 9.0) as f32;
        if !sol
            && s.en_l_air
            && dy > 0.25
            && s.dy < 0.12
            && cotes(host, niveau, entite).iter().any(|c| *c)
        {
            s.rebond = age;
        }
        s.y = p[1];
        s.dy = dy;
        s.en_l_air = !sol;
    } else if sol {
        s.en_l_air = false;
    }
    hauteurs.insert(id, s);
    drop(hauteurs);
    let rebond = ((age - s.rebond) / DUREE_REBOND).clamp(0.0, 1.0);
    let rebond = (age - s.rebond < DUREE_REBOND && !couche).then_some(rebond);
    if couche {
        return rien;
    }
    if let Some(debut) = s.hisse {
        return Gestes {
            grimpe: None,
            rebond: None,
            hisse: Some(((age - debut) / DUREE_HISSE).clamp(0.0, 1.0)),
        };
    }
    let pieds = [
        p[0].floor() as i32,
        p[1].floor() as i32,
        p[2].floor() as i32,
    ];
    let echelle = [pieds, [pieds[0], pieds[1] + 1, pieds[2]]]
        .into_iter()
        .any(|b| {
            niveau
                .block_state(host, b)
                .and_then(|e| host.block_state_string(e))
                .is_some_and(|t| GRIMPANTS.contains(&t.split('[').next().unwrap_or_default()))
        });
    Gestes {
        grimpe: (echelle && !sol).then_some(s.phase),
        rebond,
        hisse: None,
    }
}
