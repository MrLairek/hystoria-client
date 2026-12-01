use mod_api::{ClientHost, IPayloadContext, ToClient, ToServer};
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

static CLIENT: Mutex<Energie> = Mutex::new(Energie {
    valeur: 100,
    essouffle: false,
    lourd: false,
    actif: false,
});
static EFFORTS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static LOCAL: Mutex<u32> = Mutex::new(0);
static AFFICHAGE: Mutex<(f32, f32)> = Mutex::new((100.0, 0.0));

pub fn recevoir(valeur: Energie, _: &mut dyn IPayloadContext) -> Result<(), String> {
    *CLIENT.lock().unwrap() = valeur;
    Ok(())
}

pub fn valeur() -> u8 {
    CLIENT.lock().unwrap().valeur
}

pub fn peut(genre: u8) -> bool {
    let e = *CLIENT.lock().unwrap();
    !e.actif || (!e.essouffle && !e.lourd && f32::from(e.valeur) >= cout(genre))
}

pub fn leger() -> bool {
    let e = *CLIENT.lock().unwrap();
    !e.actif || !e.lourd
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

static COURT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn freiner(context: &dyn mod_api::LoopContext, event: &mut mod_api::LivingTravelEvent<'_>) {
    if context.side() == mod_api::LoopSide::Client
        && event.entity == *LOCAL.lock().unwrap()
        && COURT.load(std::sync::atomic::Ordering::Relaxed)
        && !sprint_permis()
    {
        for v in event.input.iter_mut() {
            *v *= 0.77;
        }
    }
}

pub fn tick_client(host: &mut dyn ClientHost) {
    if let Some(j) = host.local_player() {
        *LOCAL.lock().unwrap() = j.entity().id();
        COURT.store(
            j.entity().is_sprinting(&*host) == Some(true),
            std::sync::atomic::Ordering::Relaxed,
        );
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

pub fn affichage() -> (f32, bool) {
    let valeur = AFFICHAGE.lock().unwrap().0;
    (valeur, CLIENT.lock().unwrap().essouffle)
}






pub fn recevoir_effort(_: Effort, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}




