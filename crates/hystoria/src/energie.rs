use mod_api::{ClientHost, DrawContext, IPayloadContext, ToClient, ToServer};
use std::sync::{Mutex, OnceLock};

#[derive(mod_api::Wire, Clone, Copy, Default, PartialEq)]
pub struct Energie {
    pub valeur: u8,
    pub essouffle: bool,
    pub lourd: bool,
    pub actif: bool,
}

#[derive(mod_api::Wire, Clone, Copy)]
pub struct Effort {
    pub genre: u8,
}

pub const SAUT: u8 = 0;
pub const REBOND: u8 = 1;
pub const HISSE: u8 = 2;
pub const GLISSE: u8 = 3;
pub const PLONGE: u8 = 4;

pub fn cout(genre: u8) -> f32 {
    match genre {
        SAUT => 5.0,
        REBOND => 15.0,
        HISSE => 20.0,
        GLISSE | PLONGE => 15.0,
        _ => 3.0,
    }
}

pub static VERS_CLIENT: OnceLock<ToClient<Energie>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<Effort>> = OnceLock::new();

static CLIENT: Mutex<Energie> = Mutex::new(Energie { valeur: 100, essouffle: false, lourd: false, actif: false });
static EFFORTS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static LOCAL: Mutex<u32> = Mutex::new(0);
static AFFICHAGE: Mutex<(f32, f32)> = Mutex::new((100.0, 0.0));

pub fn recevoir(valeur: Energie, _: &mut dyn IPayloadContext) -> Result<(), String> {
    *CLIENT.lock().unwrap() = valeur;
    Ok(())
}

pub fn peut(genre: u8) -> bool {
    let e = *CLIENT.lock().unwrap();
    !e.actif || (!e.essouffle && f32::from(e.valeur) >= cout(genre))
}

pub fn sprint_permis() -> bool {
    let e = *CLIENT.lock().unwrap();
    !e.actif || (!e.essouffle && !e.lourd && e.valeur > 0)
}

pub fn depenser(genre: u8) {
    if CLIENT.lock().unwrap().actif {
        EFFORTS.lock().unwrap().push(genre);
    }
}

pub fn sauter(context: &dyn mod_api::LoopContext, entite: u32) {
    if context.side() == mod_api::LoopSide::Client && entite == *LOCAL.lock().unwrap() {
        depenser(SAUT);
    }
}

pub fn freiner(context: &dyn mod_api::LoopContext, event: &mut mod_api::LivingTravelEvent<'_>) {
    if context.side() == mod_api::LoopSide::Client && event.entity == *LOCAL.lock().unwrap() && !sprint_permis() {
        for v in event.input.iter_mut() {
            *v *= 0.77;
        }
    }
}

pub fn tick_client(host: &mut dyn ClientHost) {
    if let Some(j) = host.local_player() {
        *LOCAL.lock().unwrap() = j.entity().id();
    }
    let efforts = std::mem::take(&mut *EFFORTS.lock().unwrap());
    if let Some(jeton) = VERS_SERVEUR.get() {
        for genre in efforts {
            let _ = jeton.send(host, &Effort { genre });
        }
    }
    let e = *CLIENT.lock().unwrap();
    let mut a = AFFICHAGE.lock().unwrap();
    a.0 += (f32::from(e.valeur) - a.0) * 0.35;
    let visible = e.actif && e.valeur < 100;
    a.1 = (a.1 + if visible { 0.2 } else { -0.05 }).clamp(0.0, 1.0);
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if host.mod_screen().is_some() {
        return;
    }
    let (valeur, opacite) = *AFFICHAGE.lock().unwrap();
    if opacite <= 0.0 {
        return;
    }
    let e = *CLIENT.lock().unwrap();
    let [l, h] = draw.size();
    let a = (opacite * 255.0) as u32;
    let (x, y, w) = ((l / 2.0 - 91.0).floor(), h - 34.0, 182.0);
    let couleur = if e.essouffle || valeur < 25.0 {
        0xC0392B
    } else if valeur < 50.0 {
        0xE08A2E
    } else {
        0xE8C766
    };
    let fin = x + (w * valeur / 100.0).clamp(0.0, w);
    let milieu = (l / 2.0).floor();
    for (debut, bout) in [(x, milieu - 12.0), (milieu + 12.0, x + w)] {
        draw.fill([debut - 1.0, y - 1.0, bout - debut + 2.0, 5.0], (a.min(200) << 24) | 0x2A1A0E);
        draw.fill([debut, y, bout - debut, 3.0], (a.min(170) << 24) | 0x5A4632);
        let rempli = fin.min(bout) - debut;
        if rempli > 0.0 {
            draw.fill([debut, y, rempli, 3.0], (a << 24) | couleur);
            draw.fill([debut, y, rempli, 1.0], ((a / 2) << 24) | 0xFFF3C4);
        }
    }
}






pub fn recevoir_effort(_: Effort, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}




