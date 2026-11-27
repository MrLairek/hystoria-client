use crate::charte::{
    self, BORD, ENCRE, ENCRE_DOUCE, ENCRE_PALE, ROUGE, SELECTION, SURVOL, VERT, VOILE,
};
use crate::logique::{self, EntreeJournal};
use crate::{couper, dans};
use mod_api::{
    Flow, IPayloadContext, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ToClient, ToServer, 
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

#[derive(mod_api::Wire, Clone)]
pub struct DemandeJournal {
    pub version: i32,
    pub abandon: String,
}

#[derive(mod_api::Wire, Clone)]
pub struct ContenuJournal {
    pub entrees: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<ContenuJournal>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<DemandeJournal>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);
static A_DEMANDER: AtomicBool = AtomicBool::new(false);

pub fn recevoir_demande(_: DemandeJournal, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

#[derive(Clone, Debug)]
enum Action {
    Onglet(bool),
    Selection(String),
    Abandonner(String),
    Fermer,
    Rien,
}

#[derive(Default)]
struct Journal {
    ouvert: bool,
    entrees: Vec<EntreeJournal>,
    terminees: bool,
    selection: String,
    zones: Vec<([f32; 4], Action)>,
    defilement: usize,
    derniere_demande: Option<Instant>,
    confirmation: Option<(String, Instant)>,
    abandon: Option<String>,
}

static JOURNAL: LazyLock<Mutex<Journal>> = LazyLock::new(|| Mutex::new(Journal::default()));

pub fn ouvert() -> bool {
    JOURNAL.lock().unwrap().ouvert
}

pub fn marquer(ouvert: bool) {
    JOURNAL.lock().unwrap().ouvert = ouvert;
}

pub fn recevoir_contenu(valeur: ContenuJournal, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut journal = JOURNAL.lock().unwrap();
    journal.entrees = serde_json::from_str(&crate::recoller(&valeur.entrees)).unwrap_or_default();
    let terminees = journal.terminees;
    let existe = journal.entrees.iter().any(|e| e.id == journal.selection && e.finie == terminees);
    if !existe {
        journal.selection = journal
            .entrees
            .iter()
            .find(|e| e.finie == terminees)
            .map(|e| e.id.clone())
            .unwrap_or_default();
    }
    Ok(())
}

pub fn demander() {
    A_DEMANDER.store(true, Ordering::Relaxed);
}

pub fn demande_a_envoyer() -> Option<DemandeJournal> {
    let mut journal = JOURNAL.lock().unwrap();
    let periodique = journal.ouvert && journal.derniere_demande.is_none_or(|instant| instant.elapsed().as_secs() >= 2);
    let abandon = journal.abandon.take();
    if A_DEMANDER.swap(false, Ordering::Relaxed) || periodique || abandon.is_some() {
        journal.derniere_demande = Some(Instant::now());
        return Some(DemandeJournal {
            version: 1,
            abandon: abandon.unwrap_or_default(),
        });
    }
    None
}

enum Ligne {
    Chapitre(String),
    Quete(EntreeJournal),
}

fn lignes(entrees: &[EntreeJournal]) -> Vec<Ligne> {
    let mut chapitres: Vec<String> = Vec::new();
    for entree in entrees {
        let nom = if entree.chapitre.trim().is_empty() { "Divers".to_string() } else { entree.chapitre.clone() };
        if !chapitres.contains(&nom) {
            chapitres.push(nom);
        }
    }
    if let Some(rang) = chapitres.iter().position(|c| c == "Divers") {
        let divers = chapitres.remove(rang);
        chapitres.push(divers);
    }
    let mut lignes = Vec::new();
    for chapitre in chapitres {
        lignes.push(Ligne::Chapitre(chapitre.clone()));
        for entree in entrees {
            let nom = if entree.chapitre.trim().is_empty() { "Divers" } else { entree.chapitre.as_str() };
            if nom == chapitre {
                lignes.push(Ligne::Quete(entree.clone()));
            }
        }
    }
    lignes
}

pub fn dessiner(event: &mut ScreenRenderPostEvent<'_>) {
    let mut journal = JOURNAL.lock().unwrap();
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let [largeur, hauteur] = draw.size();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    draw.fill([0.0, 0.0, largeur, hauteur], VOILE);
    let l = (largeur - 16.0).min(480.0).round();
    let h = (hauteur - 16.0).min(290.0).round();
    let x0 = ((largeur - l) / 2.0).round();
    let y0 = ((hauteur - h) / 2.0).round();
    charte::feuille(draw, [x0, y0, l, h]);
    let fermer = [x0 + l - 22.0, y0 + 5.0, 16.0, 16.0];
    charte::sceau(draw, [fermer[0], fermer[1]], dans(fermer, souris));
    zones.push((fermer, Action::Fermer));
    let pied = "J ou Échap pour fermer";
    let w = draw.text_width(pied);
    draw.text(pied, [x0 + l - 10.0 - w, y0 + h - 14.0], ENCRE_PALE, false);
    interieur(&mut journal, draw, souris, [x0, y0, l, h], &mut zones);
    journal.zones = zones;
}

pub fn dessiner_dans(draw: &mut dyn mod_api::DrawContext, souris: [f32; 2], zone: [f32; 4]) {
    let mut journal = JOURNAL.lock().unwrap();
    let mut zones: Vec<([f32; 4], Action)> = Vec::new();
    interieur(&mut journal, draw, souris, zone, &mut zones);
    journal.zones = zones;
}

fn interieur(journal: &mut Journal, draw: &mut dyn mod_api::DrawContext, souris: [f32; 2], [x0, y0, l, h]: [f32; 4], zones: &mut Vec<([f32; 4], Action)>) {
    draw.text("Journal de quêtes", [x0 + 10.0, y0 + 10.0], ENCRE_DOUCE, false);
    let terminees = journal.terminees;
    let mut xo = x0 + 10.0 + draw.text_width("Journal de quêtes") + 12.0;
    for (finies, nom) in [(false, "En cours"), (true, "Terminées")] {
        let nombre = journal.entrees.iter().filter(|e| e.finie == finies).count();
        let texte = format!("{nom} · {nombre}");
        let zone = [xo, y0 + 6.0, draw.text_width(&texte) + 20.0, 16.0];
        charte::bouton(draw, zone, &texte, terminees == finies, dans(zone, souris));
        zones.push((zone, Action::Onglet(finies)));
        xo += zone[2] + 4.0;
    }
    let total = format!("Quêtes : {}", journal.entrees.len());
    let w = draw.text_width(&total);
    draw.text(&total, [x0 + l - 30.0 - w, y0 + 10.0], ENCRE_PALE, false);
    draw.fill([x0 + 8.0, y0 + 27.0, l - 16.0, 1.0], BORD);

    let liste = [x0 + 6.0, y0 + 33.0, (l * 0.36).round(), h - 39.0];
    charte::encart(draw, liste);
    let entrees: Vec<EntreeJournal> = journal.entrees.iter().filter(|e| e.finie == terminees).cloned().collect();
    let lignes = lignes(&entrees);
    let pas = 16.0;
    let haut = liste[1] + 4.0;
    let places = ((liste[3] - 8.0) / pas).max(1.0) as usize;
    journal.defilement = journal.defilement.min(lignes.len().saturating_sub(places));
    for (rang, ligne) in lignes.iter().skip(journal.defilement).take(places).enumerate() {
        let y = haut + rang as f32 * pas;
        match ligne {
            Ligne::Chapitre(nom) => {
                let nom = raccourcir(&*draw, nom, liste[2] - 16.0);
                draw.text(&nom, [liste[0] + 7.0, y + 4.0], ENCRE_DOUCE, false);
                draw.fill([liste[0] + 6.0, y + 14.0, liste[2] - 14.0, 1.0], BORD);
            }
            Ligne::Quete(entree) => {
                let zone = [liste[0] + 2.0, y, liste[2] - 4.0, pas];
                let choisie = entree.id == journal.selection;
                if choisie {
                    draw.fill(zone, SELECTION);
                    draw.fill([zone[0], zone[1], 2.0, zone[3]], ROUGE);
                } else if dans(zone, souris) {
                    draw.fill(zone, SURVOL);
                }
                let icone = [zone[0] + 6.0, y + 2.0];
                if entree.finie {
                    charte::icone(draw, "coche", icone);
                } else if entree.prete {
                    charte::icone(draw, "lettre_scellee", icone);
                } else {
                    charte::icone(draw, "lettre", icone);
                }
                let titre = raccourcir(&*draw, &entree.titre, zone[2] - 28.0);
                draw.text(&titre, [zone[0] + 22.0, y + 4.0], if choisie { ENCRE } else { ENCRE_DOUCE }, false);
                zones.push((zone, Action::Selection(entree.id.clone())));
            }
        }
    }
    if entrees.is_empty() {
        let texte = if terminees { "Aucune quête terminée." } else { "Aucune quête en cours." };
        draw.text(texte, [liste[0] + 8.0, haut + 4.0], ENCRE_PALE, false);
    }

    let xd = liste[0] + liste[2] + 12.0;
    let ld = x0 + l - 10.0 - xd;
    if let Some(entree) = entrees.iter().find(|e| e.id == journal.selection) {
        let mut y = y0 + 36.0;
        for morceau in couper(&*draw, &entree.titre, ld) {
            draw.text(&morceau, [xd, y], ENCRE, false);
            y += 10.0;
        }
        y += 4.0;
        let (statut, teinte) = etat(entree);
        let mut xs = xd;
        if !entree.chapitre.trim().is_empty() {
            let chapitre = format!("{}  ·  ", entree.chapitre);
            draw.text(&chapitre, [xs, y], ENCRE_PALE, false);
            xs += draw.text_width(&chapitre);
        }
        draw.text(&statut, [xs, y], teinte, false);
        y += 12.0;
        draw.fill([xd, y, ld, 1.0], BORD);
        y += 8.0;
        if !entree.objectifs.is_empty() {
            draw.text("Objectifs", [xd, y], ENCRE_PALE, false);
            y += 12.0;
            for (texte, fait, total) in &entree.objectifs {
                let accompli = fait >= total;
                let libelle = if texte.is_empty() { "Objectif".to_string() } else { texte.clone() };
                let compte = format!("{fait}/{total}");
                let w = draw.text_width(&compte);
                let libelle = raccourcir(&*draw, &libelle, ld - w - 18.0);
                charte::puce(draw, [xd + 3.0, y], if accompli { VERT } else { ENCRE_DOUCE });
                draw.text(&libelle, [xd + 10.0, y], if accompli { VERT } else { ENCRE }, false);
                draw.text(&compte, [xd + ld - w, y], if accompli { VERT } else { ENCRE_DOUCE }, false);
                y += 10.0;
                let part = if *total == 0 { 1.0 } else { *fait as f32 / *total as f32 };
                charte::barre(draw, [xd + 10.0, y, ld - 10.0], part, if accompli { VERT } else { ROUGE });
                y += 6.0;
            }
            y += 4.0;
        }
        if !entree.description.trim().is_empty() {
            for morceau in couper(&*draw, &entree.description, ld) {
                draw.text(&morceau, [xd, y], ENCRE_DOUCE, false);
                y += 10.0;
            }
            y += 6.0;
        }
        if !entree.finie {
            let confirme = journal
                .confirmation
                .as_ref()
                .is_some_and(|(id, instant)| *id == entree.id && instant.elapsed().as_secs() < 3);
            let texte = if confirme { "Confirmer ?" } else { "Abandonner" };
            let zone = [xd + ld - 70.0, y0 + h - 34.0, 70.0, 16.0];
            charte::bouton_rouge(draw, zone, texte, dans(zone, souris));
            zones.push((zone, Action::Abandonner(entree.id.clone())));
        }
        if !entree.recompenses.is_empty() {
            draw.text("Récompenses", [xd, y], ENCRE_PALE, false);
            y += 12.0;
            for recompense in &entree.recompenses {
                charte::puce(draw, [xd + 3.0, y], ROUGE);
                for morceau in couper(&*draw, recompense, ld - 10.0) {
                    draw.text(&morceau, [xd + 10.0, y], ENCRE, false);
                    y += 10.0;
                }
            }
        }
    } else if !entrees.is_empty() {
        draw.text("Choisis une quête.", [xd, y0 + 36.0], ENCRE_PALE, false);
    }
}

fn etat(entree: &EntreeJournal) -> (String, u32) {
    if entree.prete {
        ("Prête à être rendue".to_string(), VERT)
    } else if entree.finie && entree.repetable {
        if entree.attente == 0 {
            ("Terminée · de nouveau disponible".to_string(), VERT)
        } else {
            let heures = entree.attente.div_ceil(3600);
            (format!("Terminée · de nouveau dans {heures} h"), ENCRE_PALE)
        }
    } else if entree.finie {
        ("Terminée".to_string(), ENCRE_PALE)
    } else {
        let fait: u32 = entree.objectifs.iter().map(|(_, f, t)| (*f).min(*t)).sum();
        let total: u32 = entree.objectifs.iter().map(|(_, _, t)| *t).sum();
        if total == 0 { ("En cours".to_string(), ROUGE) } else { (format!("En cours · {fait}/{total}"), ROUGE) }
    }
}

fn raccourcir(draw: &dyn mod_api::DrawContext, texte: &str, largeur: f32) -> String {
    if draw.text_width(texte) <= largeur {
        return texte.to_string();
    }
    let mut court: String = texte.to_string();
    while !court.is_empty() && draw.text_width(&format!("{court}…")) > largeur {
        court.pop();
    }
    format!("{court}…")
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let mut journal = JOURNAL.lock().unwrap();
    let souris = event.screen.mouse;
    let action = journal
        .zones
        .iter()
        .rev()
        .find(|(zone, _)| dans(*zone, souris))
        .map_or(Action::Rien, |(_, action)| action.clone());
    match action {
        Action::Onglet(finies) => {
            journal.terminees = finies;
            journal.defilement = 0;
            journal.selection = journal
                .entrees
                .iter()
                .find(|e| e.finie == finies)
                .map(|e| e.id.clone())
                .unwrap_or_default();
        }
        Action::Selection(id) => {
            journal.selection = id;
            journal.confirmation = None;
        }
        Action::Abandonner(id) => {
            let confirme = journal
                .confirmation
                .as_ref()
                .is_some_and(|(actuel, instant)| *actuel == id && instant.elapsed().as_secs() < 3);
            if confirme {
                journal.confirmation = None;
                journal.abandon = Some(id);
            } else {
                journal.confirmation = Some((id, Instant::now()));
            }
        }
        Action::Fermer => A_FERMER.store(true, Ordering::Relaxed),
        Action::Rien => {}
    }
    Flow::Cancel
}

pub fn molette(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let mut journal = JOURNAL.lock().unwrap();
    if event.scroll[1] > 0.0 {
        journal.defilement = journal.defilement.saturating_sub(1);
    } else if event.scroll[1] < 0.0 {
        journal.defilement += 1;
    }
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if event.key == "key.keyboard.j" {
        A_FERMER.store(true, Ordering::Relaxed);
        return Flow::Cancel;
    }
    Flow::Continue
}
