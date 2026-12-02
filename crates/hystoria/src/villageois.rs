use crate::allure::{self, Allure, Mouvement, Vu};
use mod_api::BlockEntityDrawContext;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub const TAG: &str = "hystoria_villageois";
const NOMS: &str = include_str!("../donnees/villageois.json");
const GARDES: [&str; 6] = [
    "float",
    "panic",
    "stroll",
    "look_at_player",
    "random_look_around",
    "avoid_entity",
];

#[derive(Deserialize, Default)]
struct Noms {
    hommes: Vec<String>,
    femmes: Vec<String>,
    noms: Vec<String>,
}

#[derive(Clone)]
pub struct Habitant {
    pub peuple: String,
    pub graine: u64,
    pub metier: String,
    lit: Option<[i32; 3]>,
    recherche: u64,
}

static LISTES: LazyLock<HashMap<String, Noms>> =
    LazyLock::new(|| serde_json::from_str(NOMS).unwrap_or_default());

fn suivant(etat: &mut u64) -> u64 {
    *etat = etat.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *etat;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn parmi<'a, T>(etat: &mut u64, liste: &'a [T]) -> Option<&'a T> {
    if liste.is_empty() {
        None
    } else {
        Some(&liste[(suivant(etat) % liste.len() as u64) as usize])
    }
}

fn femme(graine: u64) -> bool {
    graine & 1 == 1
}

pub fn nom(peuple: &str, graine: u64) -> String {
    let Some(listes) = LISTES.get(peuple).or_else(|| LISTES.get("humain")) else {
        return String::new();
    };
    let mut etat = graine ^ 0x5EED;
    let prenoms = if femme(graine) {
        &listes.femmes
    } else {
        &listes.hommes
    };
    let prenom = parmi(&mut etat, prenoms).cloned().unwrap_or_default();
    let famille = parmi(&mut etat, &listes.noms).cloned().unwrap_or_default();
    format!("{prenom} {famille}").trim().to_string()
}

fn tenue(metier: &str) -> &'static str {
    match metier {
        "forgeron" | "tailleur" | "teinturier" => "artisan",
        "pretre" => "erudit",
        "archer" => "chasseur",
        "aubergiste" => "voyageur",
        _ => "paysan",
    }
}

fn composer(entite: u32, peuple: &str, graine: u64, metier: &str) -> Option<(Vu, Allure)> {
    let donnees = crate::personnage::donnees();
    let fiche = donnees
        .peuples
        .iter()
        .find(|p| p.id == peuple)
        .or_else(|| donnees.peuples.iter().find(|p| p.id == "humain"))?;
    let mut etat = graine;
    let elle = femme(graine);
    let couleur = |etat: &mut u64, liste: &[String], max: usize| {
        let borne = liste.len().min(max);
        parmi(etat, &liste[..borne]).map_or(0xFFFFFF, |c| allure::couleur(c))
    };
    let coupes: &[&str] = if elle {
        &[
            "courts",
            "meche",
            "bol",
            "mi_longs",
            "longs",
            "queue",
            "chignon",
            "deux_tresses",
            "natte",
        ]
    } else {
        &[
            "chauve", "rase", "courts", "brosse", "meche", "bol", "mi_longs", "longs", "queue",
            "tonsure", "criniere",
        ]
    };
    let coupes: Vec<&str> = coupes
        .iter()
        .copied()
        .filter(|c| donnees.cheveux.iter().any(|choix| choix.id == *c))
        .collect();
    let barbes: Vec<&str> = donnees.barbes.iter().map(|b| b.id.as_str()).collect();
    let yeux = if peuple == "elfe" { 10 } else { 6 };
    let mut a = Allure {
        fin: elle,
        poitrine: elle,
        peau: couleur(&mut etat, &fiche.peaux, usize::MAX),
        yeux: couleur(&mut etat, &donnees.couleurs_yeux, yeux),
        teinte_cheveux: couleur(&mut etat, &donnees.couleurs_cheveux, 11),
        cheveux: parmi(&mut etat, &coupes).map_or_else(|| "courts".to_string(), |c| c.to_string()),
        tenue: tenue(metier).to_string(),
        teinte_tenue: couleur(&mut etat, &donnees.couleurs_tenue, usize::MAX),
        teinte_bas: couleur(&mut etat, &donnees.couleurs_tenue, usize::MAX),
        pointes: None,
        ..Allure::default()
    };
    a.barbe = if elle || peuple == "elfe" || suivant(&mut etat).is_multiple_of(3) {
        "aucune".to_string()
    } else {
        parmi(&mut etat, &barbes).map_or_else(|| "aucune".to_string(), |b| b.to_string())
    };
    let vu = Vu {
        entite,
        allure: Some(a.clone()),
        taille: fiche.taille as f32,
        largeur: if fiche.largeur > 0.0 {
            fiche.largeur as f32
        } else {
            1.0
        },
        oreilles: fiche.oreilles,
        visage: fiche.visage.clone(),
        ..Vu::default()
    };
    Some((vu, a))
}

static CACHE: LazyLock<Mutex<HashMap<u32, (u64, Vu, Allure)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn dessiner(
    draw: &mut dyn BlockEntityDrawContext,
    entite: u32,
    habitant: (&str, u64, &str),
    angle: f32,
    couche: Option<f32>,
    mouvement: Mouvement,
) -> bool {
    let (peuple, graine, metier) = habitant;
    let mut cache = CACHE.lock().unwrap();
    if cache.get(&entite).is_none_or(|(g, _, _)| *g != graine) {
        let Some((vu, a)) = composer(entite, peuple, graine, metier) else {
            return false;
        };
        if cache.len() > 2048 {
            cache.clear();
        }
        cache.insert(entite, (graine, vu, a));
    }
    let Some((_, vu, a)) = cache.get(&entite) else {
        return false;
    };
    draw.push();
    match couche {
        Some(lacet) => {
            draw.rotate_about([0.0, 1.0, 0.0], lacet, [0.0; 3]);
            draw.translate([0.0, 0.0, 1.45]);
            draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
        }
        None => draw.rotate_about([0.0, 1.0, 0.0], -angle, [0.0; 3]),
    }
    allure::MARCHE.set(Some((mouvement.pas, mouvement.vitesse)));
    allure::dessiner_joueur(draw, vu, a, None, mouvement);
    allure::MARCHE.set(None);
    draw.pop();
    true
}










