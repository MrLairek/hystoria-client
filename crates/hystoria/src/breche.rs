use mod_api::{
    ClientHost, DrawContext, IPayloadContext, ParticleKey, ParticleOptions, SoundPlay, SoundSource,
    Text, ToClient, WorldDepth, WorldDrawContext, WorldQuad, WorldRenderView,
};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(mod_api::Wire, Clone, Copy)]
pub struct Maudit {
    pub actif: bool,
}

#[derive(mod_api::Wire, Clone, Copy)]
pub struct Faille {
    pub actif: bool,
    pub ici: [f64; 3],
    pub la: [f64; 3],
    pub force: f32,
}

pub static VERS_CLIENT: OnceLock<ToClient<Maudit>> = OnceLock::new();
pub static VERS_CLIENT_FAILLE: OnceLock<ToClient<Faille>> = OnceLock::new();

struct Suivi {
    faille: Faille,
    ouverte: Instant,
    fermee: Option<Instant>,
    fumee: bool,
}

static FAILLE: Mutex<Option<Suivi>> = Mutex::new(None);

const OUVERTURE: f64 = 3.0;
const FERMETURE: f64 = 0.8;
const ECLAIR: f64 = 0.5;

pub fn recevoir_faille(valeur: Faille, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut suivi = FAILLE.lock().unwrap();
    match suivi.as_mut() {
        Some(s) if valeur.actif && s.fermee.is_none() => s.faille = valeur,
        Some(s) if !valeur.actif => {
            if s.fermee.is_none() {
                s.fermee = Some(Instant::now());
            }
        }
        _ if valeur.actif => {
            *suivi = Some(Suivi {
                faille: valeur,
                ouverte: Instant::now(),
                fermee: None,
                fumee: false,
            })
        }
        _ => {}
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub struct Vue {
    pub ici: [f64; 3],
    pub la: [f64; 3],
    pub force: f32,
    pub largeur: f64,
    pub eclair: f64,
}

pub fn faille() -> Option<Vue> {
    let mut suivi = FAILLE.lock().unwrap();
    let s = suivi.as_ref()?;
    let lisse = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let ouvert = lisse(s.ouverte.elapsed().as_secs_f64() / OUVERTURE);
    let (ferme, eclair) = match s.fermee {
        Some(f) => {
            let e = f.elapsed().as_secs_f64();
            if e > FERMETURE + ECLAIR {
                *suivi = None;
                return None;
            }
            (
                1.0 - lisse(e / FERMETURE),
                if e > FERMETURE {
                    1.0 - (e - FERMETURE) / ECLAIR
                } else {
                    0.0
                },
            )
        }
        None => (1.0, 0.0),
    };
    Some(Vue {
        ici: s.faille.ici,
        la: s.faille.la,
        force: s.faille.force,
        largeur: 0.04 + 0.96 * ouvert * ferme,
        eclair,
    })
}

static TEMPS: AtomicU64 = AtomicU64::new(0);

pub fn temps() -> f64 {
    f64::from_bits(TEMPS.load(Ordering::Relaxed))
}

pub fn geometrie(view: &WorldRenderView<'_>, draw: &mut dyn WorldDrawContext) {
    let Some(f) = faille() else {
        return;
    };
    let camera = view.camera_position();
    let t = view.animation_time / 20.0 * 0.5;
    TEMPS.store(t.to_bits(), Ordering::Relaxed);
    let mut quads = Vec::with_capacity(800);
    for centre in [f.ici, f.la] {
        if let Some(forme) = Forme::new(centre, camera, t, f.force, f.largeur) {
            ovale(
                &mut quads,
                &forme,
                f.eclair,
                !crate::fenetre::fenetre_sur(centre),
            );
        }
    }
    if !quads.is_empty() {
        let _ = draw.quads(&quads);
    }
}

pub struct Forme {
    pub centre: [f64; 3],
    droite: [f64; 2],
    a: f64,
    b: f64,
    t: f64,
}

impl Forme {
    pub fn new(base: [f64; 3], camera: [f64; 3], t: f64, force: f32, largeur: f64) -> Option<Self> {
        let centre = [base[0], base[1] + 1.5, base[2]];
        let (dx, dz) = (camera[0] - centre[0], camera[2] - centre[2]);
        let n = dx.hypot(dz);
        if !(0.05..192.0).contains(&n) {
            return None;
        }
        let ouverture = 0.35 + 0.65 * force.clamp(0.0, 1.0) as f64;
        Some(Self {
            centre,
            droite: [-dz / n, dx / n],
            a: 0.9 * ouverture * largeur,
            b: 1.6,
            t,
        })
    }

    pub fn normale(&self) -> [f64; 2] {
        [self.droite[1], -self.droite[0]]
    }

    pub fn point(&self, angle: f64, k: f64) -> [f64; 3] {
        let t = self.t;
        let w = 1.0 + 0.018 * (angle * 3.0 + t * 0.7).sin() + 0.012 * (angle * 7.0 - t * 1.1).sin();
        let (s, co) = angle.sin_cos();
        let x = co * self.a * k * w;
        [
            self.centre[0] + self.droite[0] * x,
            self.centre[1] + s * self.b * k * w,
            self.centre[2] + self.droite[1] * x,
        ]
    }
}

fn ovale(quads: &mut Vec<WorldQuad>, forme: &Forme, eclair: f64, fond: bool) {
    use std::f64::consts::TAU;
    let point = |angle: f64, k: f64| forme.point(angle, k);
    let alpha = |base: u32, f: f64| {
        (((base >> 24) as f64 * f).clamp(0.0, 255.0) as u32) << 24 | (base & 0x00FF_FFFF)
    };
    let anneaux = [
        (0.001, 0.62, 0xF206_0102u32, 1.0),
        (0.62, 0.88, 0xF012_0305, 1.0),
        (0.88, 0.965, 0xE83A_0C06, 1.0),
    ];
    const SEGMENTS: usize = 72;
    for i in 0..SEGMENTS {
        let a0 = i as f64 / SEGMENTS as f64 * TAU;
        let a1 = (i + 1) as f64 / SEGMENTS as f64 * TAU;
        for (k0, k1, couleur, f) in anneaux.into_iter().filter(|_| fond) {
            quads.push(WorldQuad::new(
                [point(a0, k0), point(a1, k0), point(a1, k1), point(a0, k1)],
                alpha(couleur, f),
                WorldDepth::Tested,
            ));
        }
        if eclair > 0.0 {
            for (k0, k1, couleur) in [(0.001, 1.4, 0xFFFF_F4E0u32), (1.4, 2.4, 0x80FF_C080)] {
                quads.push(WorldQuad::new(
                    [point(a0, k0), point(a1, k0), point(a1, k1), point(a0, k1)],
                    alpha(couleur, eclair),
                    WorldDepth::Tested,
                ));
            }
        }
    }
}

static PROCHE: AtomicU32 = AtomicU32::new(0);

pub fn tick_faille(host: &mut dyn ClientHost) {
    let ancien = f32::from_bits(PROCHE.load(Ordering::Relaxed));
    let Some(f) = faille() else {
        PROCHE.store((ancien * 0.85).to_bits(), Ordering::Relaxed);
        return;
    };
    let (Some(k), Some(moi)) = (
        PARTICULES.get(),
        host.local_player()
            .and_then(|j| j.entity().position(&*host)),
    ) else {
        return;
    };
    let pres = [f.ici, f.la]
        .iter()
        .map(|c| {
            ((moi[0] - c[0]).powi(2)
                + (moi[1] + 1.6 - c[1] - 1.5).powi(2)
                + (moi[2] - c[2]).powi(2))
            .sqrt()
        })
        .fold(f64::MAX, f64::min);
    let cible = ((1.0 - pres / 12.0).clamp(0.0, 1.0).powf(1.6) * f.largeur.min(1.0)) as f32;
    PROCHE.store(
        (ancien + (cible - ancien) * 0.15).to_bits(),
        Ordering::Relaxed,
    );
    let fermeture = {
        let mut suivi = FAILLE.lock().unwrap();
        match suivi.as_mut() {
            Some(s) if s.fermee.is_some() && !s.fumee => {
                s.fumee = true;
                true
            }
            _ => false,
        }
    };
    let r = |n: u32| hasard(n) as f64 / n as f64;
    for base in [f.ici, f.la] {
        let centre = [base[0], base[1] + 1.5, base[2]];
        if (moi[0] - centre[0]).hypot(moi[2] - centre[2]) > 48.0
            || (moi[1] - centre[1]).abs() > 48.0
        {
            continue;
        }
        let Some(forme) = Forme::new(base, moi, temps(), f.force, f.largeur) else {
            continue;
        };
        for _ in 0..hasard(2) {
            let angle = r(1000) * std::f64::consts::TAU;
            let p = forme.point(angle, 0.92 + 0.1 * r(100));
            let sortie = [
                (p[0] - centre[0]) * 0.03,
                (p[1] - centre[1]) * 0.02 + 0.015,
                (p[2] - centre[2]) * 0.03,
            ];
            let n = forme.normale();
            let vers = 0.02 + 0.03 * r(100);
            let v = [sortie[0] + n[0] * vers, sortie[1], sortie[2] + n[1] * vers];
            host.add_particle(&ParticleOptions::simple(k[5]), p, v);
        }
        if hasard(3) == 0 {
            let at = [
                centre[0] + (r(100) - 0.5) * 6.0,
                centre[1] + 1.5 + r(100) * 2.5,
                centre[2] + (r(100) - 0.5) * 6.0,
            ];
            host.add_particle(&ParticleOptions::simple(k[6]), at, [0.0, -0.01, 0.0]);
        }
        if f.force < 0.35 && hasard(6) == 0 {
            host.add_particle(
                &ParticleOptions::simple(k[4]),
                forme.point(r(1000) * std::f64::consts::TAU, 0.95),
                [0.0, 0.0, 0.0],
            );
        }
        if fermeture {
            for _ in 0..24 {
                let at = [
                    centre[0] + (r(100) - 0.5) * 2.0,
                    centre[1] + (r(100) - 0.5) * 3.0,
                    centre[2] + (r(100) - 0.5) * 2.0,
                ];
                host.add_particle(
                    &ParticleOptions::simple(k[0]),
                    at,
                    [
                        (r(100) - 0.5) * 0.08,
                        0.04 + r(100) * 0.06,
                        (r(100) - 0.5) * 0.08,
                    ],
                );
            }
        }
    }
}

pub static PARTICULES: OnceLock<[ParticleKey; 7]> = OnceLock::new();
static MAUDIT: AtomicBool = AtomicBool::new(false);
static GRAINE: AtomicU32 = AtomicU32::new(0x2545_F491);

pub fn recevoir(valeur: Maudit, _: &mut dyn IPayloadContext) -> Result<(), String> {
    MAUDIT.store(valeur.actif, Ordering::Relaxed);
    Ok(())
}

fn hasard(n: u32) -> u32 {
    let mut x = GRAINE.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    GRAINE.store(x, Ordering::Relaxed);
    x % n.max(1)
}

struct Vision {
    attente: u32,
    silhouette: Option<([f64; 3], u32)>,
    eclat: f32,
}

static VISION: Mutex<Vision> = Mutex::new(Vision {
    attente: 600,
    silhouette: None,
    eclat: 0.0,
});

const SONS: [&str; 7] = [
    "minecraft:entity.creeper.primed",
    "minecraft:entity.zombie.ambient",
    "minecraft:block.gravel.step",
    "minecraft:entity.enderman.stare",
    "minecraft:ambient.cave",
    "minecraft:entity.warden.heartbeat",
    "minecraft:entity.skeleton.ambient",
];

const MURMURES: [&str; 8] = [
    "…tu n'aurais pas dû revenir…",
    "…il te suit…",
    "…le Gouffre se souvient de toi…",
    "…retourne d'où tu viens…",
    "…ne te retourne pas…",
    "…ils savent ce que tu as vu…",
    "…la Brèche t'appelle…",
    "…tu n'es plus seul…",
];

pub fn tick_client(host: &mut dyn ClientHost) {
    tick_faille(host);
    if !MAUDIT.load(Ordering::Relaxed) {
        return;
    }
    let Some(joueur) = host.local_player() else {
        return;
    };
    let entite = joueur.entity();
    let (Some(p), Some(regard)) = (entite.position(&*host), entite.view_vector(&*host)) else {
        return;
    };
    let mut v = VISION.lock().unwrap();
    v.eclat = (v.eclat - 0.04).max(0.0);
    if let Some((pos, reste)) = v.silhouette.as_mut() {
        *reste = reste.saturating_sub(1);
        let d = [pos[0] - p[0], pos[1] + 1.0 - p[1] - 1.6, pos[2] - p[2]];
        let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.01);
        let cos = (d[0] * regard[0] + d[1] * regard[1] + d[2] * regard[2]) / n;
        if cos > 0.995 && *reste > 8 {
            *reste = 8;
        }
        let fin = *reste == 0;
        let pos = *pos;
        let disparait = *reste <= 8;
        if let Some(k) = PARTICULES.get() {
            let fumee = ParticleOptions::simple(k[if disparait { 1 } else { 0 }]);
            let points: &[[f64; 3]] = &[
                [0.0, 1.75, 0.0],
                [0.0, 1.55, 0.0],
                [0.0, 1.3, 0.0],
                [0.0, 1.05, 0.0],
                [0.0, 0.8, 0.0],
                [-0.32, 1.25, 0.0],
                [0.32, 1.25, 0.0],
                [-0.36, 0.95, 0.0],
                [0.36, 0.95, 0.0],
                [-0.12, 0.5, 0.0],
                [0.12, 0.5, 0.0],
                [-0.12, 0.15, 0.0],
                [0.12, 0.15, 0.0],
            ];
            for q in points {
                if hasard(3) == 0 || disparait {
                    let j = [
                        (hasard(100) as f64 - 50.0) / 600.0,
                        (hasard(100) as f64 - 50.0) / 600.0,
                    ];
                    let vit = if disparait {
                        [j[0] * 4.0, 0.03, j[1] * 4.0]
                    } else {
                        [0.0, 0.002, 0.0]
                    };
                    host.add_particle(
                        &fumee,
                        [pos[0] + q[0] + j[0], pos[1] + q[1], pos[2] + q[2] + j[1]],
                        vit,
                    );
                }
            }
        }
        if fin {
            v.silhouette = None;
        }
    }
    if v.attente > 0 {
        v.attente -= 1;
        return;
    }
    v.attente = 500 + hasard(900);
    match hasard(4) {
        0 => {
            let id = SONS[hasard(SONS.len() as u32) as usize];
            let recul = 3.0 + hasard(4) as f64;
            let cote = (hasard(100) as f64 - 50.0) / 40.0;
            let pos = [
                p[0] - regard[0] * recul + regard[2] * cote,
                p[1] + 1.0,
                p[2] - regard[2] * recul - regard[0] * cote,
            ];
            let repetitions = if id.ends_with("step") { 4 } else { 1 };
            for i in 0..repetitions {
                let mut son = SoundPlay::at(id, SoundSource::Hostile, pos);
                son.volume = 0.8;
                son.pitch = 0.8 + hasard(40) as f32 / 100.0;
                son.delay = i * 7;
                let _ = host.play_local_sound(&son, 0);
            }
        }
        1 if v.silhouette.is_none() => {
            let angle = (hasard(140) as f64 - 70.0).to_radians();
            let (s, c) = angle.sin_cos();
            let dir = [regard[0] * c - regard[2] * s, regard[0] * s + regard[2] * c];
            let n = dir[0].hypot(dir[1]).max(0.01);
            let distance = 14.0 + hasard(9) as f64;
            v.silhouette = Some((
                [
                    p[0] + dir[0] / n * distance,
                    p[1],
                    p[2] + dir[1] / n * distance,
                ],
                140,
            ));
        }
        2 => {
            let texte = MURMURES[hasard(MURMURES.len() as u32) as usize];
            let _ = host.set_overlay_message(Text::literal(format!("§8§o{texte}")), false);
        }
        _ => {
            v.eclat = 1.0;
            let mut son = SoundPlay::at(
                "minecraft:entity.warden.heartbeat",
                SoundSource::Hostile,
                [p[0], p[1] + 1.0, p[2]],
            );
            son.volume = 1.0;
            let _ = host.play_local_sound(&son, 0);
        }
    }
}

fn teinte(draw: &mut dyn DrawContext) {
    let i = f32::from_bits(PROCHE.load(Ordering::Relaxed));
    if i < 0.01 {
        return;
    }
    let [l, h] = draw.size();
    let onde = 0.85 + 0.15 * (temps() as f32 * 2.6).sin();
    let voile = ((i * 0.22 * onde * 255.0) as u32).min(255) << 24;
    draw.fill([0.0, 0.0, l, h], voile | 0xC2_3A0C);
    let bande = 40.0 + 70.0 * i;
    for n in 0..10 {
        let k = 1.0 - n as f32 / 10.0;
        let a = (((i * 0.45 * k * k) * 255.0) as u32).min(255) << 24 | 0x3A_0602;
        let w = bande / 10.0;
        draw.fill([n as f32 * w, 0.0, w, h], a);
        draw.fill([l - (n + 1) as f32 * w, 0.0, w, h], a);
        draw.fill([0.0, n as f32 * w, l, w], a);
        draw.fill([0.0, h - (n + 1) as f32 * w, l, w], a);
    }
}

pub fn dessiner(draw: &mut dyn DrawContext) {
    teinte(draw);
    if !MAUDIT.load(Ordering::Relaxed) {
        return;
    }
    let eclat = VISION.lock().unwrap().eclat;
    let [l, h] = draw.size();
    let base = 0.28 + 0.4 * eclat;
    let bande = 26.0 + 30.0 * eclat;
    let a = ((base * 255.0) as u32).min(255) << 24;
    draw.fill_gradient([0.0, 0.0, l, bande], a, 0);
    draw.fill_gradient([0.0, h - bande, l, bande], 0, a);
    for i in 0..8 {
        let k = 1.0 - i as f32 / 8.0;
        let alpha = (((base * k * k) * 255.0) as u32).min(255) << 24;
        let w = bande / 8.0;
        draw.fill([i as f32 * w, 0.0, w, h], alpha);
        draw.fill([l - (i + 1) as f32 * w, 0.0, w, h], alpha);
    }
    if eclat > 0.0 {
        draw.fill([0.0, 0.0, l, h], ((eclat * 60.0) as u32) << 24 | 0x2A0505);
    }
}
























