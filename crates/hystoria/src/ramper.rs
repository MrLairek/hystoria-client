use mod_api::{ClientHost, IPayloadContext, KeyRegistration, Registrar, ToClient, ToServer};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(mod_api::Wire, Clone)]
pub struct Rampe {
    pub entite: u32,
    pub actif: bool,
    pub plonge: bool,
    pub hisse: bool,
    pub glisse: bool,
}

pub static VERS_CLIENT: OnceLock<ToClient<Rampe>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<Rampe>> = OnceLock::new();
static RAMPENT: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static PLONGENT: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static PLONGEON: Mutex<Option<Glisse>> = Mutex::new(None);
static GLISSENT: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static HISSENT: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static HISSE_LOCAL: Mutex<bool> = Mutex::new(false);

pub fn signaler_hisse(actif: bool) {
    *HISSE_LOCAL.lock().unwrap() = actif;
    *A_ENVOYER.lock().unwrap() = true;
}

pub fn hisse(id: u32) -> bool {
    HISSENT.lock().unwrap().contains(&id)
}
static MODE: Mutex<bool> = Mutex::new(false);
static GLISSE: Mutex<Option<Glisse>> = Mutex::new(None);
static A_ENVOYER: Mutex<bool> = Mutex::new(false);

#[derive(Clone, Copy)]
struct Glisse {
    id: u32,
    tic: u32,
    dx: f64,
    dz: f64,
}

const ELAN: f64 = 0.55;
const FROTTEMENT: f64 = 0.9;
const DUREE: u32 = 22;
const ELAN_PLONGEON: f64 = 0.34;
const SAUT_PLONGEON: f64 = 0.6;

fn eau_devant(host: &dyn ClientHost, entite: mod_api::EntityRef, dx: f64, dz: f64) -> bool {
    let (Some(p), Some(niveau)) = (entite.position(host), host.level(host.dimension())) else {
        return false;
    };
    let y0 = p[1].floor() as i32;
    for d in [1.0, 2.0, 3.0, 4.0] {
        let (x, z) = (
            (p[0] + dx * d).floor() as i32,
            (p[2] + dz * d).floor() as i32,
        );
        for y in (y0 - 6..=y0).rev() {
            let Some(texte) = niveau
                .block_state(host, [x, y, z])
                .and_then(|e| host.block_state_string(e))
            else {
                break;
            };
            if texte.starts_with("minecraft:water") {
                return true;
            }
            if niveau
                .has_collisions(
                    host,
                    [
                        x as f64 + 0.1,
                        y as f64 + 0.1,
                        z as f64 + 0.1,
                        x as f64 + 0.9,
                        y as f64 + 0.9,
                        z as f64 + 0.9,
                    ],
                )
                .unwrap_or(true)
            {
                break;
            }
        }
    }
    false
}

fn vitesse(tic: u32) -> f64 {
    ELAN * FROTTEMENT.powi(tic as i32)
}

const TOUCHE: &str = "ramper";

pub fn enregistrer(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new(TOUCHE, "key.keyboard.z")
            .label("key.hystoria.ramper")
            .category("key.categories.hystoria"),
    );
}

pub fn rampe(id: u32) -> bool {
    RAMPENT.lock().unwrap().contains(&id)
}

pub fn plonge(id: u32) -> bool {
    PLONGENT.lock().unwrap().contains(&id)
}

pub fn glisse(id: u32) -> bool {
    GLISSENT.lock().unwrap().contains(&id)
}

fn marquer(m: &Rampe) {
    let id = m.entite;
    for (ensemble, oui) in [
        (&RAMPENT, m.actif),
        (&PLONGENT, m.plonge),
        (&HISSENT, m.hisse),
        (&GLISSENT, m.glisse),
    ] {
        let mut e = ensemble.lock().unwrap();
        if oui {
            e.insert(id);
        } else {
            e.remove(&id);
        }
    }
}

static AVIS: Mutex<(Option<&'static str>, u32)> = Mutex::new((None, 0));

fn avertir(verbe: &'static str) {
    let mut avis = AVIS.lock().unwrap();
    if avis.1 == 0 && avis.0.is_none() {
        avis.0 = Some(verbe);
    }
}

pub fn tick_client(host: &mut dyn ClientHost) {
    let verbe = {
        let mut avis = AVIS.lock().unwrap();
        avis.1 = avis.1.saturating_sub(1);
        let verbe = avis.0.take();
        if verbe.is_some() {
            avis.1 = 60;
        }
        verbe
    };
    if let Some(verbe) = verbe {
        let _ = host.set_overlay_message(
            mod_api::Text::literal(format!("§7Ton armure est trop lourde pour {verbe}.")),
            false,
        );
    }
    let Some(touche) = host.mod_key_mapping(crate::ID_MOD, TOUCHE).ok() else {
        return;
    };
    let mut bascule = false;
    while touche.consume_click(host) == Ok(true) {
        bascule = !bascule;
    }
    let Some(joueur) = host.local_player() else {
        return;
    };
    let id = joueur.entity().id();
    let entite = joueur.entity();
    let sol = entite.on_ground(host) == Some(true);
    let eau = entite.is_in_water(host) == Some(true);
    {
        let mut plongeon = PLONGEON.lock().unwrap();
        if let Some(p) = plongeon.as_mut() {
            p.tic += 1;
            if (sol && p.tic > 3) || eau || p.id != id || p.tic > 60 {
                let atterrit = sol && !eau && p.id == id;
                let (dx, dz) = (p.dx, p.dz);
                *plongeon = None;
                if atterrit {
                    *GLISSE.lock().unwrap() = Some(Glisse { id, tic: 3, dx, dz });
                }
                *A_ENVOYER.lock().unwrap() = true;
            }
        }
    }
    {
        let mut glisse = GLISSE.lock().unwrap();
        if let Some(g) = glisse.as_mut() {
            g.tic += 1;
            let arret = g.tic >= DUREE || vitesse(g.tic) < 0.12 || g.id != id || !sol && g.tic > 5;
            if arret {
                *glisse = None;
                *A_ENVOYER.lock().unwrap() = true;
            }
        }
    }
    if eau && std::mem::take(&mut *MODE.lock().unwrap()) {
        *A_ENVOYER.lock().unwrap() = true;
    }
    if bascule && !eau && !crate::energie::leger() && host.mod_screen().is_none() {
        avertir("ramper");
    }
    if !crate::energie::leger() && entite.is_sprinting(host) == Some(true) {
        avertir("courir");
    }
    if bascule
        && !eau
        && host.mod_screen().is_none()
        && GLISSE.lock().unwrap().is_none()
        && PLONGEON.lock().unwrap().is_none()
    {
        if entite.is_sprinting(host) == Some(true) && sol && !eau {
            let yaw = entite.rotation(host).map_or(0.0, |r| r[0]).to_radians();
            let elan = Glisse {
                id,
                tic: 0,
                dx: -yaw.sin() as f64,
                dz: yaw.cos() as f64,
            };
            if eau_devant(host, entite, elan.dx, elan.dz) {
                if crate::energie::peut(crate::energie::PLONGE) {
                    crate::energie::depenser(crate::energie::PLONGE);
                    *PLONGEON.lock().unwrap() = Some(elan);
                }
            } else if crate::energie::peut(crate::energie::GLISSE) {
                crate::energie::depenser(crate::energie::GLISSE);
                *GLISSE.lock().unwrap() = Some(elan);
            }
        } else {
            let mut mode = MODE.lock().unwrap();
            *mode = !*mode && crate::energie::leger();
        }
        *A_ENVOYER.lock().unwrap() = true;
    }
    if std::mem::take(&mut *A_ENVOYER.lock().unwrap()) {
        let actif = *MODE.lock().unwrap() || GLISSE.lock().unwrap().is_some();
        let plonge = PLONGEON.lock().unwrap().is_some();
        let hisse = *HISSE_LOCAL.lock().unwrap();
        let message = Rampe {
            entite: id,
            actif,
            plonge,
            hisse,
            glisse: GLISSE.lock().unwrap().is_some(),
        };
        marquer(&message);
        if let Some(jeton) = VERS_SERVEUR.get() {
            let _ = jeton.send(host, &message);
        }
    }
}

pub fn glisser(context: &dyn mod_api::LoopContext, event: &mut mod_api::LivingTravelEvent<'_>) {
    if context.side() != mod_api::LoopSide::Client || event.mode != mod_api::TravelMode::Air {
        return;
    }
    if let Some(p) = *PLONGEON.lock().unwrap()
        && p.id == event.entity
    {
        if p.tic == 0 {
            event.velocity[0] = p.dx * ELAN_PLONGEON;
            event.velocity[2] = p.dz * ELAN_PLONGEON;
            event.velocity[1] = SAUT_PLONGEON;
        }
        return;
    }
    let Some(g) = *GLISSE.lock().unwrap() else {
        return;
    };
    if g.id != event.entity {
        return;
    }
    let v = vitesse(g.tic);
    *event.input = [0.0; 3];
    event.velocity[0] = g.dx * v;
    event.velocity[2] = g.dz * v;
}

pub fn ajuster_touches(host: &dyn ClientHost, cles: &mut mod_api::MovementKeys) {
    if host.local_player().is_none() {
        return;
    }
    if PLONGEON.lock().unwrap().is_some() {
        cles.jump = false;
        cles.sneak = false;
        return;
    }
    let lourd = !crate::energie::leger();
    if !crate::energie::sprint_permis() {
        if lourd && cles.sprint && cles.forward {
            avertir("courir");
        }
        cles.sprint = false;
    }
    if lourd
        && let Some(j) = host.local_player()
        && !j.entity().is_in_water(host).unwrap_or(false)
        && j.entity().on_ground(host).unwrap_or(false)
    {
        if cles.jump {
            avertir("sauter");
        }
        cles.jump = false;
    }
    if !crate::energie::leger() && std::mem::take(&mut *MODE.lock().unwrap()) {
        *A_ENVOYER.lock().unwrap() = true;
    }
    if GLISSE.lock().unwrap().is_some() || *MODE.lock().unwrap() {
        cles.sneak = true;
        cles.jump = false;
        cles.sprint = false;
    }
}

pub fn taille(id: u32, pose: mod_api::Pose, taille: &mut [f32; 3]) {
    if pose == mod_api::Pose::Crouching && rampe(id) {
        *taille = [taille[0], 0.6, 0.4];
    }
}

pub fn recevoir(valeur: Rampe, _: &mut dyn IPayloadContext) -> Result<(), String> {
    marquer(&valeur);
    Ok(())
}



pub fn recevoir_serveur(_: Rampe, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}


