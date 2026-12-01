use crate::dans;
use crate::editeur::{BORD, DOUX, OR, PANNEAU, Pinceau, TEXTE};
use mod_api::{
    ClientHost, Flow, ItemKey, ItemStack, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent, Text,
};
use std::sync::{LazyLock, Mutex};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Genre {
    Objets,
    Creatures,
}

#[derive(Clone)]
enum Action {
    Choisir(String),
    Fermer,
    Rien,
}

struct Entree {
    id: String,
    nom: String,
    cle: Option<ItemKey>,
}

#[derive(Default)]
struct Selecteur {
    ouvert: Option<Genre>,
    recherche: String,
    defilement: usize,
    objets: Vec<Entree>,
    creatures: Vec<Entree>,
    zones: Vec<([f32; 4], Action)>,
    resultat: Option<String>,
}

static SELECTEUR: LazyLock<Mutex<Selecteur>> = LazyLock::new(|| Mutex::new(Selecteur::default()));

pub fn ouvrir(genre: Genre) {
    let mut selecteur = SELECTEUR.lock().unwrap();
    selecteur.ouvert = Some(genre);
    selecteur.recherche.clear();
    selecteur.defilement = 0;
    selecteur.resultat = None;
}

pub fn ouvert() -> bool {
    SELECTEUR.lock().unwrap().ouvert.is_some()
}

pub fn fermer() {
    SELECTEUR.lock().unwrap().ouvert = None;
}

pub fn resultat() -> Option<String> {
    SELECTEUR.lock().unwrap().resultat.take()
}

pub fn genre_de(type_objectif: &str) -> Genre {
    if matches!(type_objectif, "tuer" | "elever" | "apprivoiser") {
        Genre::Creatures
    } else {
        Genre::Objets
    }
}

fn lisible(id: &str) -> String {
    let nom = id.rsplit(':').next().unwrap_or(id).replace('_', " ");
    let mut lettres = nom.chars();
    lettres.next().map_or_else(String::new, |premiere| {
        premiere.to_uppercase().collect::<String>() + lettres.as_str()
    })
}

fn entrees(host: &dyn ClientHost, registre: &str) -> Vec<mod_api::Identifier> {
    let mut liste = Vec::new();
    let _ = host.visit_registry_entries(registre, &mut |id| {
        if let Ok(i) = mod_api::Identifier::parse(id) {
            liste.push(i);
        }
        std::ops::ControlFlow::Continue(())
    });
    liste
}

fn charger(host: &dyn ClientHost, selecteur: &mut Selecteur) {
    if selecteur.objets.is_empty() {
        for identifiant in entrees(host, "minecraft:item") {
            let id = identifiant.to_string();
            if id == "minecraft:air" {
                continue;
            }
            let cle = host.item_key(&identifiant);
            let nom = cle
                .and_then(|cle| host.hover_name(&ItemStack::of(cle)).ok())
                .map(|t| host.text_string(&t))
                .filter(|nom| !nom.is_empty())
                .unwrap_or_else(|| lisible(&id));
            selecteur.objets.push(Entree { id, nom, cle });
        }
        selecteur.objets.sort_by(|a, b| a.id.cmp(&b.id));
    }
    if selecteur.creatures.is_empty() {
        for identifiant in entrees(host, "minecraft:entity_type") {
            let id = identifiant.to_string();
            let nom = lisible(&id);
            selecteur.creatures.push(Entree { id, nom, cle: None });
        }
        selecteur.creatures.sort_by(|a, b| a.nom.cmp(&b.nom));
    }
}

fn simplifier(texte: &str) -> String {
    texte
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' => 'a',
            'î' | 'ï' => 'i',
            'ô' => 'o',
            'ù' | 'û' => 'u',
            'ç' => 'c',
            '_' => ' ',
            autre => autre,
        })
        .collect()
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn mod_api::DrawContext, souris: [f32; 2]) {
    let mut selecteur = SELECTEUR.lock().unwrap();
    let Some(genre) = selecteur.ouvert else {
        return;
    };
    charger(host, &mut selecteur);
    let [largeur, hauteur] = draw.size();
    let mut p: Pinceau<Action> = Pinceau {
        draw,
        zones: Vec::new(),
        souris,
    };
    p.draw.fill([0.0, 0.0, largeur, hauteur], 0xA0000000);
    let l = (largeur - 40.0).min(420.0).round();
    let h = (hauteur - 40.0).min(300.0).round();
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round();
    p.cadre([x0, y0, l, h], PANNEAU, OR);
    p.zones.push(([x0, y0, l, h], Action::Rien));
    let titre = if genre == Genre::Objets {
        "Choisir un objet ou un bloc"
    } else {
        "Choisir une créature"
    };
    p.texte(titre, [x0 + 8.0, y0 + 7.0], OR);
    p.bouton(
        [x0 + l - 20.0, y0 + 4.0, 16.0, 14.0],
        "x",
        0xFF4A2424,
        Action::Fermer,
    );
    let recherche = selecteur.recherche.clone();
    p.cadre([x0 + 8.0, y0 + 22.0, l - 16.0, 16.0], 0xFF0B0B10, OR);
    let affiche = if recherche.is_empty() {
        "Tape pour chercher (nom ou identifiant)…".to_string()
    } else {
        format!("{recherche}_")
    };
    p.texte(
        &affiche,
        [x0 + 12.0, y0 + 26.0],
        if recherche.is_empty() {
            0xFF55555F
        } else {
            TEXTE
        },
    );
    let filtre = simplifier(&recherche);
    let liste = if genre == Genre::Objets {
        &selecteur.objets
    } else {
        &selecteur.creatures
    };
    let trouves: Vec<&Entree> = liste
        .iter()
        .filter(|entree| {
            filtre.is_empty()
                || simplifier(&entree.nom).contains(&filtre)
                || simplifier(&entree.id).contains(&filtre)
        })
        .collect();
    let haut = y0 + 44.0;
    let disponible = h - 50.0;
    let mut survol = None;
    let mut zones = Vec::new();
    let defilement;
    if genre == Genre::Objets {
        let case = 20.0;
        let colonnes = ((l - 16.0) / case).floor().max(1.0) as usize;
        let rangees = (disponible / case).floor().max(1.0) as usize;
        let total = trouves.len().div_ceil(colonnes);
        defilement = selecteur.defilement.min(total.saturating_sub(rangees));
        for (rang, entree) in trouves
            .iter()
            .skip(defilement * colonnes)
            .take(colonnes * rangees)
            .enumerate()
        {
            let x = x0 + 8.0 + (rang % colonnes) as f32 * case;
            let y = haut + (rang / colonnes) as f32 * case;
            let zone = [x, y, case - 2.0, case - 2.0];
            let dessus = dans(zone, souris);
            p.cadre(
                zone,
                if dessus { 0xFF2A2516 } else { 0xFF15151B },
                if dessus { OR } else { BORD },
            );
            if let Some(cle) = entree.cle {
                p.draw.item(cle, [x + 1.0, y + 1.0], 16.0);
            }
            if dessus {
                survol = Some(format!("{}  ({})", entree.nom, entree.id));
            }
            zones.push((zone, Action::Choisir(entree.id.clone())));
        }
    } else {
        let pas = 14.0;
        let colonnes = 2;
        let largeur_colonne = (l - 16.0) / colonnes as f32;
        let rangees = (disponible / pas).floor().max(1.0) as usize;
        let total = trouves.len().div_ceil(colonnes);
        defilement = selecteur.defilement.min(total.saturating_sub(rangees));
        for (rang, entree) in trouves
            .iter()
            .skip(defilement * colonnes)
            .take(colonnes * rangees)
            .enumerate()
        {
            let x = x0 + 8.0 + (rang % colonnes) as f32 * largeur_colonne;
            let y = haut + (rang / colonnes) as f32 * pas;
            let zone = [x, y, largeur_colonne - 4.0, pas - 2.0];
            let dessus = dans(zone, souris);
            if dessus {
                p.draw.fill(zone, 0xFF2A2516);
                survol = Some(entree.id.clone());
            }
            p.texte(
                &entree.nom,
                [x + 3.0, y + 2.0],
                if dessus { OR } else { TEXTE },
            );
            zones.push((zone, Action::Choisir(entree.id.clone())));
        }
    }
    if trouves.is_empty() {
        p.texte("Aucun résultat.", [x0 + 10.0, haut + 4.0], DOUX);
    }
    p.zones.extend(zones);
    if let Some(texte) = survol {
        let _ = p.draw.gui_tooltip(&[Text::literal(texte)], souris);
    }
    let zones = p.zones;
    selecteur.defilement = defilement;
    selecteur.zones = zones;
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let mut selecteur = SELECTEUR.lock().unwrap();
    let souris = event.screen.mouse;
    let action = selecteur
        .zones
        .iter()
        .rev()
        .find(|(zone, _)| dans(*zone, souris))
        .map(|(_, action)| action.clone());
    match action {
        Some(Action::Choisir(id)) => {
            selecteur.resultat = Some(id);
            selecteur.ouvert = None;
        }
        Some(Action::Fermer) | None => selecteur.ouvert = None,
        Some(Action::Rien) => {}
    }
    Flow::Cancel
}

pub fn molette(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let mut selecteur = SELECTEUR.lock().unwrap();
    if event.scroll[1] > 0.0 {
        selecteur.defilement = selecteur.defilement.saturating_sub(2);
    } else if event.scroll[1] < 0.0 {
        selecteur.defilement += 2;
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    let mut selecteur = SELECTEUR.lock().unwrap();
    match event.key {
        "key.keyboard.escape" => selecteur.ouvert = None,
        "key.keyboard.backspace" => {
            selecteur.recherche.pop();
            selecteur.defilement = 0;
        }
        _ => {}
    }
    Flow::Cancel
}

pub fn caractere(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    let mut selecteur = SELECTEUR.lock().unwrap();
    if !event.c.is_control() && selecteur.recherche.chars().count() < 40 {
        selecteur.recherche.push(event.c);
        selecteur.defilement = 0;
    }
    Flow::Cancel
}
