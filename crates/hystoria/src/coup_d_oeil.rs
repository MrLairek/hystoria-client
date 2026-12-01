use crate::charte::{ENCRE_DOUCE, ENCRE_PALE, ROUGE, VERT};
use crate::{allure, habitants, marqueurs};
use mod_api::{
    BlockKey, BlockState, ClientHost, CrosshairTarget, DrawContext, HostBlockStates,
    IPayloadContext, Identifier, ItemKey, KeyRegistration, Registrar, SettingSpec, ToClient,
    ToServer,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

const ID_MOD: &str = "hystoria";
const TOUCHE: &str = "coup_d_oeil";
const REGLAGE_ACTIF: &str = "coup_d_oeil";
const REGLAGE_POSITION: &str = "coup_d_oeil_position";
const REGLAGE_TAILLE: &str = "coup_d_oeil_taille";
const REGLAGE_DETAILS: &str = "coup_d_oeil_details";
const CULTURES: &[&str] = &[
    "minecraft:nether_wart",
    "minecraft:cocoa",
    "minecraft:sweet_berry_bush",
    "minecraft:melon_stem",
    "minecraft:pumpkin_stem",
];
const OUTILS: &[(&str, &str)] = &[
    ("minecraft:mineable/pickaxe", "pioche"),
    ("minecraft:mineable/axe", "hache"),
    ("minecraft:mineable/shovel", "pelle"),
    ("minecraft:mineable/hoe", "houe"),
];
const NIVEAUX: &[(&str, &str)] = &[
    ("minecraft:needs_diamond_tool", "en diamant"),
    ("minecraft:needs_iron_tool", "en fer"),
    ("minecraft:needs_stone_tool", "en pierre"),
];

#[derive(mod_api::Wire, Clone)]
pub struct RegardDemande {
    pub entite: i32,
}

#[derive(mod_api::Wire, Clone)]
pub struct RegardReponse {
    pub entite: i32,
    pub vie: i32,
    pub max: i32,
    pub titre: String,
}

pub static VERS_SERVEUR: OnceLock<ToServer<RegardDemande>> = OnceLock::new();
pub static VERS_CLIENT: OnceLock<ToClient<RegardReponse>> = OnceLock::new();

#[derive(Clone)]
struct Espece {
    genre: String,
    nom: Option<String>,
    petit: bool,
}

#[derive(Clone, Default)]
struct Reponse {
    vie: f32,
    max: f32,
    titre: String,
}

#[derive(Clone, PartialEq)]
struct Ligne {
    texte: String,
    couleur: u32,
}

#[derive(Clone, PartialEq)]
struct Vue {
    cle: String,
    icone: Option<ItemKey>,
    titre: String,
    lignes: Vec<Ligne>,
    barre: Option<(f32, u32)>,
}

#[derive(Default)]
struct Etat {
    vue: Option<Vue>,
    opacite: f32,
    entite: Option<u32>,
}

static ESPECES: LazyLock<Mutex<HashMap<u32, Espece>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static REPONSES: LazyLock<Mutex<HashMap<u32, Reponse>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static ETAT: LazyLock<Mutex<Etat>> = LazyLock::new(|| Mutex::new(Etat::default()));
static COMPTEUR: AtomicU32 = AtomicU32::new(0);

pub fn enregistrer(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new(TOUCHE, "key.keyboard.v")
            .label("key.hystoria.coup_d_oeil")
            .category("key.categories.hystoria"),
    );
    let reglages = [
        (
            REGLAGE_ACTIF,
            SettingSpec::toggle(REGLAGE_ACTIF, "hystoria.reglage.coup_d_oeil", true)
                .tooltip("hystoria.reglage.coup_d_oeil.aide"),
        ),
        (
            REGLAGE_POSITION,
            SettingSpec::choice(
                REGLAGE_POSITION,
                "hystoria.reglage.coup_d_oeil_position",
                [
                    "hystoria.reglage.position.haut",
                    "hystoria.reglage.position.gauche",
                    "hystoria.reglage.position.droite",
                ],
                0,
            ),
        ),
        (
            crate::reglages::RAMASSAGE,
            SettingSpec::toggle(
                crate::reglages::RAMASSAGE,
                "hystoria.reglage.ramassage",
                true,
            )
            .tooltip("hystoria.reglage.ramassage.aide"),
        ),
        (
            REGLAGE_TAILLE,
            SettingSpec::range(
                REGLAGE_TAILLE,
                "hystoria.reglage.coup_d_oeil_taille",
                0.75,
                1.5,
                0.25,
                1.0,
            ),
        ),
        (
            REGLAGE_DETAILS,
            SettingSpec::toggle(
                REGLAGE_DETAILS,
                "hystoria.reglage.coup_d_oeil_details",
                true,
            )
            .tooltip("hystoria.reglage.coup_d_oeil_details.aide"),
        ),
    ];
    for (nom, reglage) in reglages {
        match r.register_setting(reglage) {
            Ok(cle) => crate::reglages::noter(nom, cle),
            Err(erreur) => log::warn!("Hystoria: réglage refusé : {erreur:?}"),
        }
    }
}

pub fn retenir(id: u32, genre: &str, nom: Option<&str>, petit: bool) {
    let mut especes = ESPECES.lock().unwrap();
    if especes.len() > 2048 {
        especes.clear();
    }
    especes.insert(
        id,
        Espece {
            genre: genre.to_string(),
            nom: nom.map(str::to_string),
            petit,
        },
    );
}

fn traduire(host: &dyn ClientHost, cle: &str, id: &str) -> String {
    if let Some(texte) = host.translate(cle) {
        return texte;
    }
    let court = id.rsplit(':').next().unwrap_or(id).replace('_', " ");
    let mut lettres = court.chars();
    match lettres.next() {
        Some(premiere) => premiere.to_uppercase().chain(lettres).collect(),
        None => court,
    }
}

fn ligne(texte: impl Into<String>, couleur: u32) -> Ligne {
    Ligne {
        texte: texte.into(),
        couleur,
    }
}

fn vue_bloc(host: &dyn ClientHost, state: BlockState, details: bool) -> Option<Vue> {
    let texte = host.block_state_string(state)?;
    let (id, proprietes) = match texte.split_once('[') {
        Some((id, reste)) => (id.to_string(), reste.trim_end_matches(']').to_string()),
        None => (texte.clone(), String::new()),
    };
    let bloc = state.block();
    let titre = traduire(host, &format!("block.{}", id.replace(':', ".")), &id);
    let air = Identifier::parse("minecraft:air")
        .ok()
        .and_then(|cle| host.item_key(&cle));
    let icone = host.block_item(bloc).filter(|item| Some(*item) != air);
    let mut vue = Vue {
        cle: texte.clone(),
        icone,
        titre,
        lignes: Vec::new(),
        barre: None,
    };
    if !details {
        return Some(vue);
    }
    if est_culture(host, bloc, &id)
        && let Some(age) = proprietes
            .split(',')
            .find_map(|p| p.strip_prefix("age="))
            .and_then(|v| v.parse::<u32>().ok())
    {
        let max = host
            .block_states()
            .definition(bloc)
            .and_then(|liste| liste.iter().find(|p| p.name == "age"))
            .map_or(7, |p| p.values.len().saturating_sub(1) as u32)
            .max(1);
        if age >= max {
            vue.lignes.push(ligne("Prêt à récolter", VERT));
        } else {
            let part = age as f32 / max as f32;
            vue.lignes.push(ligne(
                format!("Croissance : {} %", (part * 100.0).round()),
                ENCRE_DOUCE,
            ));
            vue.barre = Some((part, VERT));
        }
    }
    if host
        .block_states()
        .destroy_speed(state)
        .is_some_and(|v| v < 0.0)
    {
        vue.lignes.push(ligne("Incassable", ROUGE));
    } else if let Some(outil) = outil(host, bloc) {
        let requis = host.block_states().requires_correct_tool(state) == Some(true);
        let bon = requis
            && host
                .local_player()
                .and_then(|joueur| {
                    mod_api::LivingRef::new(joueur.entity())
                        .with_hand_item(host, mod_api::Hand::Main, |v| v.project())
                        .flatten()
                })
                .and_then(|pile| host.block_states().is_correct_tool_for_drops(&pile, state))
                == Some(true);
        vue.lignes.push(match (requis, bon) {
            (true, true) => ligne(format!("✔ {outil}"), VERT),
            (true, false) => ligne(format!("✘ {outil}"), ROUGE),
            _ => ligne(outil, ENCRE_PALE),
        });
    }
    if crate::metiers::minerai_reserve(&id) && crate::metiers::metier_local() != "mineur" {
        vue.lignes
            .push(ligne("✘ Filon délicat : affaire de mineur", ROUGE));
    }
    Some(vue)
}

fn est_culture(host: &dyn ClientHost, bloc: BlockKey, id: &str) -> bool {
    CULTURES.contains(&id) || crate::logique::bloc_dans(host, bloc, "minecraft:crops") == Some(true)
}

fn outil(host: &dyn ClientHost, bloc: BlockKey) -> Option<String> {
    let (_, outil) = OUTILS
        .iter()
        .find(|(tag, _)| crate::logique::bloc_dans(host, bloc, tag) == Some(true))?;
    let niveau = NIVEAUX
        .iter()
        .find(|(tag, _)| crate::logique::bloc_dans(host, bloc, tag) == Some(true));
    Some(match niveau {
        Some((_, niveau)) => format!("Outil : {outil} {niveau}"),
        None => format!("Outil : {outil}"),
    })
}

fn vue_entite(host: &dyn ClientHost, entite: mod_api::EntityRef, details: bool) -> Option<Vue> {
    let id = entite.id();
    if let Some(vu) = allure::vu(id) {
        let mut vue = Vue {
            cle: format!("j{id}"),
            icone: None,
            titre: vu.nom.clone(),
            lignes: Vec::new(),
            barre: None,
        };
        if !vu.connu {
            vue.lignes.push(ligne("Ne s'est pas présenté", ENCRE_PALE));
        }
        return Some(vue);
    }
    let espece = ESPECES.lock().unwrap().get(&id).cloned();
    let reponse = REPONSES.lock().unwrap().get(&id).cloned();
    let Some(espece) = espece else {
        let titre = entite.name(host)?;
        return Some(Vue {
            cle: format!("e{id}"),
            icone: None,
            titre,
            lignes: Vec::new(),
            barre: None,
        });
    };
    if espece.genre == "minecraft:player" {
        return Some(Vue {
            cle: format!("j{id}"),
            icone: None,
            titre: "Inconnu".into(),
            lignes: Vec::new(),
            barre: None,
        });
    }
    if espece.genre == habitants::TYPE_VIVANT {
        let titre = espece
            .nom
            .clone()
            .or_else(|| entite.name(host))
            .unwrap_or_else(|| "Habitant".into());
        let mut vue = Vue {
            cle: format!("p{id}"),
            icone: None,
            titre,
            lignes: Vec::new(),
            barre: None,
        };
        if let Some(reponse) = &reponse
            && !reponse.titre.is_empty()
        {
            vue.lignes.push(ligne(reponse.titre.clone(), ENCRE_DOUCE));
        }
        if details && let Some(statut) = marqueurs::statut(id) {
            vue.lignes.push(ligne(statut, 0xFF8A5A10));
        }
        return Some(vue);
    }
    let nom_espece = traduire(
        host,
        &format!("entity.{}", espece.genre.replace(':', ".")),
        &espece.genre,
    );
    let mut titre = espece.nom.clone().unwrap_or_else(|| nom_espece.clone());
    if espece.petit {
        titre.push_str(" (petit)");
    }
    let icone = Identifier::parse(&format!("{}_spawn_egg", espece.genre))
        .ok()
        .and_then(|cle| host.item_key(&cle));
    let mut vue = Vue {
        cle: format!("e{id}"),
        icone,
        titre,
        lignes: Vec::new(),
        barre: None,
    };
    if espece.nom.is_some() {
        vue.lignes.push(ligne(nom_espece, ENCRE_PALE));
    }
    if details
        && let Some(reponse) = reponse
        && reponse.max > 0.0
    {
        let coeurs = |v: f32| {
            let c = (v / 2.0 * 2.0).round() / 2.0;
            if c.fract() == 0.0 {
                format!("{}", c as i32)
            } else {
                format!("{c:.1}").replace('.', ",")
            }
        };
        vue.lignes.push(ligne(
            format!("♥ {} / {}", coeurs(reponse.vie), coeurs(reponse.max)),
            ROUGE,
        ));
        vue.barre = Some(((reponse.vie / reponse.max).clamp(0.0, 1.0), ROUGE));
    }
    Some(vue)
}

fn libre(host: &dyn ClientHost) -> bool {
    host.mod_screen().is_none()
        && host
            .observed_screen_id()
            .is_none_or(|ecran| ecran.id == "playing")
}

pub fn tick(host: &mut dyn ClientHost) {
    crate::reglages::appliquer(host);
    let touche = host.mod_key_mapping(ID_MOD, TOUCHE).ok();
    while touche.is_some_and(|t| t.consume_click(host) == Ok(true)) {
        if host.mod_screen().is_none() {
            crate::reglages::A_OUVRIR.store(true, Ordering::Relaxed);
        }
    }
    let actif = crate::reglages::actif(&*host, REGLAGE_ACTIF);
    let details = crate::reglages::actif(&*host, REGLAGE_DETAILS);
    let mut demande = None;
    let vue = if actif {
        match host.crosshair_target() {
            Some(CrosshairTarget::Block { state, pos, .. }) => vue_bloc(
                &*host,
                maitre_de(&*host, [pos.x, pos.y, pos.z], state).unwrap_or(state),
                details,
            )
            .map(|mut vue| {
                let regard = crate::forge::regard(&*host, [pos.x, pos.y, pos.z], state)
                    .or_else(|| crate::forge::regard_enclume(&*host, [pos.x, pos.y, pos.z], state));
                if let Some((titre, lignes)) = regard {
                    let icone = if titre == "Enclume" {
                        "hystoria:enclume"
                    } else {
                        "hystoria:haute_forge"
                    };
                    vue.titre = titre;
                    vue.icone = Identifier::parse(icone)
                        .ok()
                        .and_then(|cle| host.item_key(&cle));
                    if details {
                        vue.lignes = lignes
                            .into_iter()
                            .map(|(texte, couleur)| ligne(texte, couleur))
                            .collect();
                    }
                }
                vue
            }),
            Some(CrosshairTarget::Entity { entity, .. }) => {
                let id = entity.id();
                if allure::vu(id).is_none() && ESPECES.lock().unwrap().contains_key(&id) {
                    demande = Some(id);
                }
                vue_entite(&*host, entity, details)
            }
            _ => None,
        }
    } else {
        None
    };
    let mut etat = ETAT.lock().unwrap();
    let nouvelle = demande.is_some() && etat.entite != demande;
    etat.entite = demande;
    match vue {
        Some(vue) => {
            etat.opacite = (etat.opacite + 0.34).min(1.0);
            etat.vue = Some(vue);
        }
        None => {
            etat.opacite = (etat.opacite - 0.2).max(0.0);
            if etat.opacite <= 0.0 {
                etat.vue = None;
            }
        }
    }
    drop(etat);
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    if let Some(id) = demande
        && (nouvelle || n.is_multiple_of(10))
        && let Some(jeton) = VERS_SERVEUR.get()
    {
        let _ = jeton.send(
            host,
            &RegardDemande {
                entite: (id as i32),
            },
        );
    }
}

pub fn recevoir_demande(_: RegardDemande, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

pub fn recevoir_reponse(valeur: RegardReponse, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut reponses = REPONSES.lock().unwrap();
    if reponses.len() > 256 {
        reponses.clear();
    }
    reponses.insert(
        valeur.entite as u32,
        Reponse {
            vie: valeur.vie as f32 / 10.0,
            max: valeur.max as f32 / 10.0,
            titre: valeur.titre,
        },
    );
    Ok(())
}

fn teinte(couleur: u32, opacite: f32) -> u32 {
    let a = ((couleur >> 24) as f32 * opacite).round() as u32;
    (a.max(5) << 24) | (couleur & 0x00FF_FFFF)
}

fn lisible(couleur: u32) -> u32 {
    let r = ((couleur >> 16) & 0xFF) as f32;
    let g = ((couleur >> 8) & 0xFF) as f32;
    let b = (couleur & 0xFF) as f32;
    if 0.299 * r + 0.587 * g + 0.114 * b < 110.0 {
        crate::theme::TEXTE
    } else {
        couleur | 0xFF00_0000
    }
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    use crate::theme as t;
    if !libre(host) {
        return;
    }
    let (vue, opacite) = {
        let etat = ETAT.lock().unwrap();
        match &etat.vue {
            Some(vue) if etat.opacite > 0.0 => (vue.clone(), etat.opacite),
            _ => return,
        }
    };
    t::echelle(host, draw);
    let k = crate::reglages::cle(REGLAGE_TAILLE)
        .and_then(|c| host.setting_f64(c).ok())
        .unwrap_or(1.0)
        .clamp(0.75, 1.5) as f32;
    let position = crate::reglages::cle(REGLAGE_POSITION)
        .and_then(|c| host.setting_choice(c).ok())
        .unwrap_or(0);
    let taille_titre = ((9.0 * k).round() as u8).clamp(7, 14);
    let taille = ((7.0 * k).round() as u8).clamp(6, 12);
    let marge = (6.0 * k).round();
    let icone = if vue.icone.is_some() {
        (16.0 * k + 6.0 * k).round()
    } else {
        0.0
    };
    let largeur_titre = t::largeur(&*draw, &vue.titre, taille_titre, true);
    let largeur_lignes = vue
        .lignes
        .iter()
        .map(|l| t::largeur(&*draw, &l.texte, taille, false))
        .fold(0.0_f32, f32::max);
    let largeur_texte = largeur_titre
        .max(largeur_lignes)
        .max(if vue.barre.is_some() { 74.0 } else { 0.0 });
    let ligne_h = taille as f32 + 3.0;
    let mut h_texte = taille_titre as f32 + 3.0 + vue.lignes.len() as f32 * ligne_h;
    if vue.barre.is_some() {
        h_texte += 10.0;
    }
    let l = (marge * 2.0 + icone + largeur_texte).round();
    let h = (marge * 2.0 + h_texte.max(if vue.icone.is_some() { 16.0 * k } else { 0.0 })).round();
    let [ecran, _] = draw.size();
    let x = match position {
        1 => 4.0,
        2 => ecran - l - 4.0,
        _ => ((ecran - l) / 2.0).round(),
    };
    let y = 4.0;
    draw.fill([x, y, l, h], teinte(0xFF3A2A18, opacite));
    draw.fill(
        [x + 1.0, y + 1.0, l - 2.0, h - 2.0],
        teinte(0xD0140E0A, opacite),
    );
    draw.fill([x + 1.0, y, l - 2.0, 1.0], teinte(0xFF8A6A3A, opacite));
    draw.fill(
        [x + 1.0, y + h - 1.0, l - 2.0, 1.0],
        teinte(0xFF8A6A3A, opacite),
    );
    if let Some(item) = vue.icone
        && opacite > 0.6
    {
        draw.item(
            item,
            [x + marge, y + ((h - 16.0 * k) / 2.0).round()],
            16.0 * k,
        );
    }
    let tx = x + marge + icone;
    let mut ty = y + ((h - h_texte) / 2.0).round();
    t::texte(
        draw,
        &vue.titre,
        [tx, ty],
        taille_titre,
        true,
        teinte(t::OR, opacite),
    );
    ty += taille_titre as f32 + 3.0;
    for ligne in &vue.lignes {
        t::texte(
            draw,
            &ligne.texte,
            [tx, ty],
            taille,
            false,
            teinte(lisible(ligne.couleur), opacite),
        );
        ty += ligne_h;
    }
    if let Some((part, couleur)) = vue.barre {
        let segments = ((largeur_texte - 3.0) / 6.0).floor().max(4.0) as i32;
        let lb = segments as f32 * 6.0 + 3.0;
        draw.fill([tx, ty + 1.0, lb, 7.0], teinte(0xFF8A6A3A, opacite));
        draw.fill(
            [tx + 1.0, ty + 2.0, lb - 2.0, 5.0],
            teinte(0xF0080504, opacite),
        );
        let rempli = part.clamp(0.0, 1.0) * segments as f32;
        let couleur = lisible(couleur);
        for s in 0..segments {
            let sx = tx + 2.0 + s as f32 * 6.0;
            let f = (rempli - s as f32).clamp(0.0, 1.0);
            if f > 0.0 {
                let w = (5.0 * f).round().max(1.0);
                draw.fill([sx, ty + 3.0, w, 3.0], teinte(couleur, opacite));
                draw.fill([sx, ty + 3.0, w, 1.0], teinte(0x60FFFFFF, opacite));
            } else {
                draw.fill([sx, ty + 3.0, 5.0, 3.0], teinte(0xFF1C1410, opacite));
            }
        }
    }
}

fn maitre_de(host: &dyn ClientHost, pos: [i32; 3], state: BlockState) -> Option<BlockState> {
    let t = host.block_state_string(state)?;
    let rest = t.strip_prefix("hystoria:partie[")?;
    let v = |n: &str| match rest
        .split([',', ']'])
        .find_map(|kv| kv.strip_prefix(n)?.strip_prefix('='))
        .unwrap_or("z")
    {
        "m2" => -2,
        "m1" => -1,
        "p1" => 1,
        "p2" => 2,
        _ => 0,
    };
    let niveau = host.level(host.dimension())?;
    niveau.block_state(host, [pos[0] - v("dx"), pos[1] - v("dy"), pos[2] - v("dz")])
}
