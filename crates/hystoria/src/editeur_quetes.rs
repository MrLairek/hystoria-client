use crate::dans;
use crate::editeur::{BORD, DOUX, FOND, OR, PANNEAU, Pinceau, TEXTE};
use crate::logique::{self, Objectif, Quete};
use mod_api::{
    ClientHost, Flow, IPayloadContext, PlayerRef, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent,
    ScreenRenderPostEvent, ServerHost, ToClient, ToServer,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(mod_api::Wire, Clone)]
pub struct DemandeQuete {
    pub action: String,
    pub id: String,
    pub contenu: Vec<String>,
}

#[derive(mod_api::Wire, Clone)]
pub struct EtatQuetes {
    pub ids: Vec<String>,
    pub id: String,
    pub contenu: Vec<String>,
    pub conversations: Vec<String>,
    pub message: String,
    pub sources: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<EtatQuetes>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<DemandeQuete>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

const GENRES: [(&str, &str, &str); 15] = [
    ("apporter", "Apporter", "minecraft:iron_ingot"),
    ("ramasser", "Ramasser", "minecraft:wheat"),
    ("fabriquer", "Fabriquer", "minecraft:bread"),
    ("tuer", "Tuer", "minecraft:zombie"),
    ("miner", "Miner", "#minecraft:logs"),
    ("poser", "Poser un bloc", "minecraft:torch"),
    ("pecher", "Pêcher", "minecraft:cod"),
    ("manger", "Manger / boire", "minecraft:bread"),
    ("fondre", "Faire fondre", "minecraft:iron_ingot"),
    ("elever", "Faire se reproduire", "minecraft:cow"),
    ("apprivoiser", "Apprivoiser", "minecraft:wolf"),
    ("acheter", "Acheter (boutique)", "minecraft:bread"),
    ("vendre", "Vendre (boutique)", "minecraft:wheat"),
    ("parler", "Parler", ""),
    ("atteindre", "Atteindre un lieu", ""),
];






pub fn recevoir_demande(_: DemandeQuete, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Champ {
    NouvelId,
    Titre,
    Chapitre,
    Description,
    Suivante,
    Genre(usize),
    Texte(usize),
    Cible(usize),
    Conversation(usize),
    Etape(usize),
    Nombre(usize),
    Coord(usize, usize),
    Recompense(usize),
    RecompenseTexte(usize),
    Delai,
}

#[derive(Clone, Debug)]
enum Action {
    Selection(String),
    Focus(Champ),
    Liste(Champ),
    Choisir(Champ, String),
    Creer,
    FinAuto,
    Repetable,
    Parcourir(usize),
    AjouterObjectif,
    RetirerObjectif(usize),
    MonterObjectif(usize),
    MaPosition(usize),
    AjouterRecompense(bool),
    RetirerRecompense(bool, usize),
    Enregistrer,
    Annuler,
    Donner,
    Reinitialiser,
    OuvrirConversation(String),
    Supprimer,
    Fermer,
    Rien,
}

#[derive(Default)]
struct Editeur {
    ouvert: bool,
    ids: Vec<String>,
    conversations: Vec<String>,
    sources: Vec<String>,
    selection: String,
    origine: String,
    brouillon: Option<Quete>,
    nouvel_id: String,
    tampon: String,
    focus: Option<Champ>,
    liste: Option<Champ>,
    message: String,
    zones: Vec<([f32; 4], Action)>,
    defilement_ids: usize,
    defilement: f32,
    confirmation: bool,
    demandes: Vec<DemandeQuete>,
    image: u64,
    attente: Option<usize>,
}

static EDITEUR: LazyLock<Mutex<Editeur>> = LazyLock::new(|| Mutex::new(Editeur::default()));

pub fn ouvert() -> bool {
    EDITEUR.lock().unwrap().ouvert
}

pub fn marquer(ouvert: bool) {
    let mut editeur = EDITEUR.lock().unwrap();
    editeur.ouvert = ouvert;
    if !ouvert {
        editeur.focus = None;
        editeur.liste = None;
        editeur.confirmation = false;
    }
}

pub fn demander_ouverture(id: &str) {
    EDITEUR.lock().unwrap().demandes.push(DemandeQuete {
        action: "ouvrir".to_string(),
        id: id.to_string(),
        contenu: Vec::new(),
    });
}

pub fn demandes() -> Vec<DemandeQuete> {
    std::mem::take(&mut EDITEUR.lock().unwrap().demandes)
}

fn charger(editeur: &mut Editeur) {
    editeur.brouillon = serde_json::from_str(&editeur.origine).ok();
    editeur.focus = None;
    editeur.liste = None;
    editeur.confirmation = false;
    editeur.defilement = 0.0;
}

pub fn recevoir_etat(valeur: EtatQuetes, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut editeur = EDITEUR.lock().unwrap();
    editeur.ids = valeur.ids;
    editeur.conversations = valeur.conversations;
    if !valeur.id.is_empty() {
        editeur.sources = valeur.sources;
    }
    editeur.message = valeur.message;
    let recharger = !valeur.id.is_empty()
        && (editeur.selection != valeur.id
            || editeur.brouillon.is_none()
            || editeur.message.starts_with("Enregistré")
            || editeur.message == "Quête créée.");
    if !valeur.id.is_empty() {
        editeur.selection = valeur.id;
        editeur.origine = crate::recoller(&valeur.contenu);
    }
    if recharger {
        charger(&mut editeur);
    }
    if !editeur.ids.contains(&editeur.selection) {
        editeur.selection.clear();
        editeur.brouillon = None;
    }
    if !editeur.ouvert {
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn demander(editeur: &mut Editeur, action: &str, id: String, contenu: String) {
    editeur.demandes.push(DemandeQuete {
        action: action.to_string(),
        id,
        contenu: crate::decouper(&contenu),
    });
}

fn objectif_mut(editeur: &mut Editeur, rang: usize) -> Option<&mut Objectif> {
    editeur.brouillon.as_mut()?.objectifs.get_mut(rang)
}

fn nombre_de(editeur: &mut Editeur, champ: Champ) -> Option<String> {
    let quete = editeur.brouillon.as_ref()?;
    match champ {
        Champ::Nombre(rang) => quete.objectifs.get(rang).map(|o| o.nombre.to_string()),
        Champ::Coord(rang, axe) => quete
            .objectifs
            .get(rang)
            .map(|o| format_nombre([o.x, o.y, o.z, o.rayon][axe])),
        Champ::Delai => Some(quete.delai_heures.to_string()),
        _ => None,
    }
}

fn format_nombre(valeur: f64) -> String {
    if valeur.fract() == 0.0 {
        format!("{valeur:.0}")
    } else {
        format!("{valeur:.1}")
    }
}

fn texte_de(editeur: &mut Editeur, champ: Champ) -> Option<&mut String> {
    match champ {
        Champ::NouvelId => return Some(&mut editeur.nouvel_id),
        Champ::Nombre(_) | Champ::Coord(..) | Champ::Delai => return Some(&mut editeur.tampon),
        _ => {}
    }
    let quete = editeur.brouillon.as_mut()?;
    match champ {
        Champ::Titre => Some(&mut quete.titre),
        Champ::Chapitre => Some(&mut quete.chapitre),
        Champ::Description => Some(&mut quete.description),
        Champ::Texte(rang) => quete.objectifs.get_mut(rang).map(|o| &mut o.texte),
        Champ::Cible(rang) => quete.objectifs.get_mut(rang).map(|o| &mut o.cible),
        Champ::Etape(rang) => quete
            .objectifs
            .get_mut(rang)
            .map(|o| o.etape.get_or_insert_with(String::new)),
        Champ::Recompense(rang) => quete.recompenses.get_mut(rang),
        Champ::RecompenseTexte(rang) => quete.recompenses_texte.get_mut(rang),
        _ => None,
    }
}

fn apres_saisie(editeur: &mut Editeur) {
    let Some(champ) = editeur.focus else {
        return;
    };
    let tampon = editeur.tampon.trim().replace(',', ".");
    match champ {
        Champ::Delai => {
            if let Ok(valeur) = tampon.parse::<u32>()
                && let Some(quete) = editeur.brouillon.as_mut()
            {
                quete.delai_heures = valeur;
            }
        }
        Champ::Nombre(rang) => {
            if let Ok(valeur) = tampon.parse::<u32>()
                && let Some(objectif) = objectif_mut(editeur, rang)
            {
                objectif.nombre = valeur;
            }
        }
        Champ::Coord(rang, axe) => {
            if let Ok(valeur) = tampon.parse::<f64>()
                && let Some(objectif) = objectif_mut(editeur, rang)
            {
                match axe {
                    0 => objectif.x = valeur,
                    1 => objectif.y = valeur,
                    2 => objectif.z = valeur,
                    _ => objectif.rayon = valeur,
                }
            }
        }
        _ => {}
    }
}

fn options(editeur: &Editeur, champ: Champ) -> Vec<(String, String)> {
    match champ {
        Champ::Genre(_) => GENRES
            .iter()
            .map(|(v, l, _)| (v.to_string(), l.to_string()))
            .collect(),
        Champ::Suivante => std::iter::once((String::new(), "(aucune)".to_string()))
            .chain(
                editeur
                    .ids
                    .iter()
                    .filter(|id| **id != editeur.selection)
                    .map(|id| (id.clone(), id.clone())),
            )
            .collect(),
        Champ::Conversation(_) => editeur
            .conversations
            .iter()
            .map(|c| (c.clone(), c.clone()))
            .collect(),
        _ => Vec::new(),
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

struct Cadre {
    focus: Option<Champ>,
    liste: Option<Champ>,
    image: u64,
    bas: f32,
}

impl Cadre {
    fn voit(&self, y: f32, h: f32) -> bool {
        y >= 0.0 && y + h <= self.bas
    }
}

fn deroulante(
    p: &mut Pinceau<Action>,
    listes: &mut Vec<([f32; 4], Champ)>,
    cadre: &Cadre,
    zone: [f32; 4],
    champ: Champ,
    texte: &str,
) {
    p.cadre(
        zone,
        0xFF0B0B10,
        if cadre.liste == Some(champ) { OR } else { BORD },
    );
    let court = raccourcir(&*p.draw, texte, zone[2] - 16.0);
    p.texte(&court, [zone[0] + 4.0, zone[1] + 4.0], TEXTE);
    p.texte("v", [zone[0] + zone[2] - 9.0, zone[1] + 4.0], DOUX);
    p.zones.push((zone, Action::Liste(champ)));
    listes.push((zone, champ));
}

fn saisie(
    p: &mut Pinceau<Action>,
    cadre: &Cadre,
    zone: [f32; 4],
    valeur: &str,
    champ: Champ,
    exemple: &str,
    tampon: &str,
) {
    let actif = cadre.focus == Some(champ);
    let numerique = matches!(champ, Champ::Nombre(_) | Champ::Coord(..) | Champ::Delai);
    let affiche = if actif && numerique { tampon } else { valeur };
    p.champ(
        zone,
        affiche,
        actif,
        exemple,
        Action::Focus(champ),
        cadre.image,
    );
}

pub fn dessiner(event: &mut ScreenRenderPostEvent<'_>) {
    let mut editeur = EDITEUR.lock().unwrap();
    if let Some(rang) = editeur.attente
        && let Some(id) = crate::selecteur::resultat()
    {
        if let Some(objectif) = editeur
            .brouillon
            .as_mut()
            .and_then(|quete| quete.objectifs.get_mut(rang))
        {
            objectif.cible = id;
        }
        editeur.attente = None;
    }
    editeur.image = editeur.image.wrapping_add(1);
    let image = editeur.image;
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let [largeur, hauteur] = draw.size();
    let mut p: Pinceau<Action> = Pinceau {
        draw,
        zones: Vec::new(),
        souris,
    };
    p.draw.fill([0.0, 0.0, largeur, hauteur], FOND);
    let focus = editeur.focus;

    let barre = 150.0;
    p.cadre([0.0, 0.0, barre, hauteur], PANNEAU, BORD);
    p.texte("Quêtes", [10.0, 10.0], OR);
    let nouvel_id = editeur.nouvel_id.clone();
    p.champ(
        [8.0, 24.0, 96.0, 16.0],
        &nouvel_id,
        focus == Some(Champ::NouvelId),
        "id",
        Action::Focus(Champ::NouvelId),
        image,
    );
    p.bouton(
        [108.0, 24.0, 34.0, 16.0],
        "Créer",
        0xFF24452B,
        Action::Creer,
    );
    let ligne = 14.0;
    let visibles = ((hauteur - 56.0) / ligne).max(1.0) as usize;
    editeur.defilement_ids = editeur
        .defilement_ids
        .min(editeur.ids.len().saturating_sub(visibles));
    for (rang, id) in editeur
        .ids
        .iter()
        .skip(editeur.defilement_ids)
        .take(visibles)
        .enumerate()
    {
        let zone = [4.0, 48.0 + rang as f32 * ligne, barre - 8.0, ligne - 1.0];
        let choisi = *id == editeur.selection;
        if choisi {
            p.draw.fill(zone, 0xFF3A3020);
        } else if dans(zone, souris) {
            p.draw.fill(zone, 0xFF24242D);
        }
        p.texte(
            id,
            [zone[0] + 6.0, zone[1] + 3.0],
            if choisi { OR } else { TEXTE },
        );
        p.zones.push((zone, Action::Selection(id.clone())));
    }

    let Some(quete) = editeur.brouillon.clone() else {
        p.texte(
            "Choisis une quête à gauche, ou crée-en une nouvelle.",
            [barre + 14.0, 14.0],
            DOUX,
        );
        bas(&mut p, &editeur, largeur, hauteur, barre + 14.0, false);
        editeur.zones = p.zones;
        return;
    };

    let x = barre + 14.0;
    let large = largeur - x - 14.0;
    let tampon = editeur.tampon.clone();
    let cadre = Cadre {
        focus,
        liste: editeur.liste,
        image,
        bas: hauteur - 44.0,
    };
    let mut listes: Vec<([f32; 4], Champ)> = Vec::new();
    let mut y = 8.0 - editeur.defilement;
    let colonne = 92.0;

    if cadre.voit(y, 14.0) {
        p.texte(&format!("Quête : {}", editeur.selection), [x, y + 3.0], OR);
        let mut xp = x + p.draw.text_width(&format!("Quête : {}", editeur.selection)) + 20.0;
        p.texte("Donnée ou rendue dans :", [xp, y + 3.0], DOUX);
        xp += p.draw.text_width("Donnée ou rendue dans :") + 6.0;
        if editeur.sources.is_empty() {
            p.texte("aucune conversation", [xp, y + 3.0], 0xFF60606B);
        }
        for source in editeur.sources.clone() {
            let w = p.draw.text_width(&source) + 12.0;
            p.bouton(
                [xp, y, w, 14.0],
                &source,
                0xFF24324A,
                Action::OuvrirConversation(source.clone()),
            );
            xp += w + 4.0;
        }
    }
    y += 20.0;
    if cadre.voit(y, 16.0) {
        p.texte("Titre", [x, y + 4.0], DOUX);
        saisie(
            &mut p,
            &cadre,
            [x + colonne, y, large - colonne, 16.0],
            &quete.titre,
            Champ::Titre,
            "Du fer pour la forge",
            &tampon,
        );
    }
    y += 22.0;
    if cadre.voit(y, 16.0) {
        p.texte("Chapitre", [x, y + 4.0], DOUX);
        saisie(
            &mut p,
            &cadre,
            [x + colonne, y, large - colonne, 16.0],
            &quete.chapitre,
            Champ::Chapitre,
            "Chapitre I - Les forges de Valdheim",
            &tampon,
        );
    }
    y += 22.0;
    if cadre.voit(y, 16.0) {
        p.texte("Description", [x, y + 4.0], DOUX);
        saisie(
            &mut p,
            &cadre,
            [x + colonne, y, large - colonne, 16.0],
            &quete.description,
            Champ::Description,
            "Affichée dans le journal",
            &tampon,
        );
    }
    y += 22.0;
    if cadre.voit(y, 16.0) {
        p.texte("Suivante", [x, y + 4.0], DOUX);
        let suivante = quete
            .suivante
            .clone()
            .unwrap_or_else(|| "(aucune)".to_string());
        deroulante(
            &mut p,
            &mut listes,
            &cadre,
            [x + colonne, y, 180.0, 16.0],
            Champ::Suivante,
            &suivante,
        );
        if let Some(suivante) = &quete.suivante {
            p.bouton(
                [x + colonne + 184.0, y, 16.0, 16.0],
                "→",
                0xFF24324A,
                Action::Selection(suivante.clone()),
            );
        }
    }
    y += 22.0;
    if cadre.voit(y, 14.0) {
        let zone = [x, y + 1.0, 12.0, 12.0];
        p.cadre(zone, if quete.fin_auto { OR } else { 0xFF0B0B10 }, BORD);
        p.zones.push((zone, Action::FinAuto));
        p.texte(
            "Se termine dès que les objectifs sont remplis (sans revenir voir le PNJ)",
            [x + 18.0, y + 3.0],
            TEXTE,
        );
    }
    y += 20.0;
    if cadre.voit(y, 16.0) {
        let active = crate::logique::repetable(&quete);
        let zone = [x, y + 2.0, 12.0, 12.0];
        p.cadre(zone, if active { OR } else { 0xFF0B0B10 }, BORD);
        p.zones.push((zone, Action::Repetable));
        p.texte("Répétable", [x + 18.0, y + 4.0], TEXTE);
        if active {
            p.texte("Délai (heures réelles)", [x + 90.0, y + 4.0], DOUX);
            saisie(
                &mut p,
                &cadre,
                [x + 210.0, y, 50.0, 16.0],
                &quete.delai_heures.to_string(),
                Champ::Delai,
                "0",
                &tampon,
            );
            p.texte("0 = tout de suite", [x + 266.0, y + 4.0], DOUX);
        }
    }
    y += 24.0;
    if cadre.voit(y, 10.0) {
        p.texte("Objectifs", [x, y], OR);
    }
    y += 14.0;
    for (rang, objectif) in quete.objectifs.iter().enumerate() {
        let bloc = 44.0;
        if cadre.voit(y, bloc) {
            p.cadre([x, y, large, bloc], 0xFF15151B, BORD);
            p.texte(&format!("{}.", rang + 1), [x + 4.0, y + 7.0], OR);
            let libelle = GENRES
                .iter()
                .find(|(v, _, _)| *v == objectif.genre)
                .map_or(objectif.genre.clone(), |(_, l, _)| l.to_string());
            deroulante(
                &mut p,
                &mut listes,
                &cadre,
                [x + 18.0, y + 3.0, 112.0, 16.0],
                Champ::Genre(rang),
                &libelle,
            );
            saisie(
                &mut p,
                &cadre,
                [x + 134.0, y + 3.0, large - 172.0, 16.0],
                &objectif.texte,
                Champ::Texte(rang),
                "Texte du journal",
                &tampon,
            );
            p.bouton(
                [x + large - 35.0, y + 4.0, 14.0, 14.0],
                "^",
                0xFF2A2A33,
                Action::MonterObjectif(rang),
            );
            p.bouton(
                [x + large - 18.0, y + 4.0, 14.0, 14.0],
                "x",
                0xFF4A2424,
                Action::RetirerObjectif(rang),
            );
            let y2 = y + 24.0;
            match objectif.genre.as_str() {
                "parler" => {
                    p.texte("Conversation", [x + 18.0, y2 + 4.0], DOUX);
                    let conversation = if objectif.cible.is_empty() {
                        "(choisir)".to_string()
                    } else {
                        objectif.cible.clone()
                    };
                    deroulante(
                        &mut p,
                        &mut listes,
                        &cadre,
                        [x + 86.0, y2, 130.0, 16.0],
                        Champ::Conversation(rang),
                        &conversation,
                    );
                    if !objectif.cible.is_empty() {
                        p.bouton(
                            [x + 218.0, y2, 16.0, 16.0],
                            "→",
                            0xFF24324A,
                            Action::OuvrirConversation(objectif.cible.clone()),
                        );
                    }
                    p.texte("Étape", [x + 240.0, y2 + 4.0], DOUX);
                    let etape = objectif.etape.clone().unwrap_or_default();
                    saisie(
                        &mut p,
                        &cadre,
                        [x + 272.0, y2, (large - 278.0).max(60.0), 16.0],
                        &etape,
                        Champ::Etape(rang),
                        "(n'importe laquelle)",
                        &tampon,
                    );
                }
                "atteindre" => {
                    for (axe, nom) in ["X", "Y", "Z", "Rayon"].iter().enumerate() {
                        let decalage = 18.0 + axe as f32 * 86.0;
                        p.texte(nom, [x + decalage, y2 + 4.0], DOUX);
                        let valeur = format_nombre(
                            [objectif.x, objectif.y, objectif.z, objectif.rayon][axe],
                        );
                        let largeur_nom = p.draw.text_width(nom) + 4.0;
                        saisie(
                            &mut p,
                            &cadre,
                            [x + decalage + largeur_nom, y2, 76.0 - largeur_nom, 16.0],
                            &valeur,
                            Champ::Coord(rang, axe),
                            "0",
                            &tampon,
                        );
                    }
                    p.bouton(
                        [x + 18.0 + 4.0 * 86.0, y2, 80.0, 16.0],
                        "Ma position",
                        0xFF24324A,
                        Action::MaPosition(rang),
                    );
                }
                genre => {
                    let exemple = GENRES
                        .iter()
                        .find(|(v, _, _)| *v == genre)
                        .map_or("", |(_, _, e)| e);
                    p.texte("Cible", [x + 18.0, y2 + 4.0], DOUX);
                    let largeur_cible = (large - 150.0).max(80.0);
                    saisie(
                        &mut p,
                        &cadre,
                        [x + 50.0, y2, largeur_cible - 22.0, 16.0],
                        &objectif.cible,
                        Champ::Cible(rang),
                        exemple,
                        &tampon,
                    );
                    if cadre.voit(y2, 16.0) {
                        p.bouton(
                            [x + 50.0 + largeur_cible - 18.0, y2 + 1.0, 18.0, 14.0],
                            "...",
                            0xFF24324A,
                            Action::Parcourir(rang),
                        );
                    }
                    p.texte("Nombre", [x + large - 92.0, y2 + 4.0], DOUX);
                    saisie(
                        &mut p,
                        &cadre,
                        [x + large - 52.0, y2, 46.0, 16.0],
                        &objectif.nombre.to_string(),
                        Champ::Nombre(rang),
                        "1",
                        &tampon,
                    );
                }
            }
        }
        y += bloc + 4.0;
    }
    if cadre.voit(y, 16.0) {
        p.bouton(
            [x, y, 90.0, 16.0],
            "+ Objectif",
            0xFF24452B,
            Action::AjouterObjectif,
        );
    }
    y += 26.0;
    for (commandes, titre, exemple) in [
        (
            true,
            "Récompenses  (commandes, %joueur% = nom du joueur)",
            "give %joueur% minecraft:iron_sword 1",
        ),
        (
            false,
            "Récompenses affichées dans le journal",
            "1 épée en fer",
        ),
    ] {
        if cadre.voit(y, 10.0) {
            p.texte(titre, [x, y], OR);
        }
        y += 14.0;
        let elements = if commandes {
            &quete.recompenses
        } else {
            &quete.recompenses_texte
        };
        for (rang, texte) in elements.iter().enumerate() {
            if cadre.voit(y, 16.0) {
                let champ = if commandes {
                    Champ::Recompense(rang)
                } else {
                    Champ::RecompenseTexte(rang)
                };
                saisie(
                    &mut p,
                    &cadre,
                    [x, y, large - 22.0, 16.0],
                    texte,
                    champ,
                    exemple,
                    &tampon,
                );
                p.bouton(
                    [x + large - 18.0, y + 1.0, 14.0, 14.0],
                    "x",
                    0xFF4A2424,
                    Action::RetirerRecompense(commandes, rang),
                );
            }
            y += 19.0;
        }
        if cadre.voit(y, 14.0) {
            p.bouton(
                [x, y, 24.0, 14.0],
                "+",
                0xFF2A2A33,
                Action::AjouterRecompense(commandes),
            );
        }
        y += 24.0;
    }
    let total = y + editeur.defilement;
    editeur.defilement = editeur.defilement.min((total - cadre.bas).max(0.0));

    bas(&mut p, &editeur, largeur, hauteur, x, true);

    if let Some(champ) = editeur.liste
        && let Some((zone, _)) = listes.iter().find(|(_, c)| *c == champ)
    {
        let choix = options(&editeur, champ);
        let nombre = choix.len().min(14);
        let hauteur_liste = nombre as f32 * 13.0 + 2.0;
        let y0 = if zone[1] + zone[3] + hauteur_liste > hauteur {
            zone[1] - hauteur_liste
        } else {
            zone[1] + zone[3]
        };
        let largeur_liste = zone[2].max(140.0);
        p.cadre([zone[0], y0, largeur_liste, hauteur_liste], 0xFF0F0F15, OR);
        for (rang, (valeur, libelle)) in choix.into_iter().take(nombre).enumerate() {
            let ligne = [
                zone[0] + 1.0,
                y0 + 1.0 + rang as f32 * 13.0,
                largeur_liste - 2.0,
                13.0,
            ];
            if dans(ligne, souris) {
                p.draw.fill(ligne, 0xFF2E2A1E);
            }
            p.texte(&libelle, [ligne[0] + 4.0, ligne[1] + 3.0], TEXTE);
            p.zones.push((ligne, Action::Choisir(champ, valeur)));
        }
    }
    editeur.zones = p.zones;
}

fn bas(
    p: &mut Pinceau<Action>,
    editeur: &Editeur,
    largeur: f32,
    hauteur: f32,
    x0: f32,
    actif: bool,
) {
    let y = hauteur - 30.0;
    p.draw.fill([x0, y - 6.0, largeur - x0 - 10.0, 1.0], BORD);
    let mut x = x0;
    if actif {
        p.bouton(
            [x, y, 76.0, 20.0],
            "Enregistrer",
            0xFF2C5A35,
            Action::Enregistrer,
        );
        x += 82.0;
        p.bouton([x, y, 56.0, 20.0], "Annuler", 0xFF2A2A33, Action::Annuler);
        x += 62.0;
        p.bouton(
            [x, y, 76.0, 20.0],
            "Me la donner",
            0xFF24324A,
            Action::Donner,
        );
        x += 82.0;
        p.bouton(
            [x, y, 76.0, 20.0],
            "Réinitialiser",
            0xFF2A2A33,
            Action::Reinitialiser,
        );
        x += 82.0;
        let libelle = if editeur.confirmation {
            "Confirmer ?"
        } else {
            "Supprimer"
        };
        p.bouton([x, y, 66.0, 20.0], libelle, 0xFF5A2626, Action::Supprimer);
        x += 72.0;
    }
    p.bouton([x, y, 50.0, 20.0], "Fermer", 0xFF2A2A33, Action::Fermer);
    x += 58.0;
    let message = raccourcir(&*p.draw, &editeur.message, (largeur - x - 10.0).max(40.0));
    p.texte(&message, [x, y + 6.0], OR);
}

fn agir(host: &dyn ClientHost, editeur: &mut Editeur, action: Action) {
    editeur.focus = None;
    if !matches!(action, Action::Supprimer) {
        editeur.confirmation = false;
    }
    let id = editeur.selection.clone();
    match action {
        Action::Selection(nouveau) => {
            editeur.liste = None;
            if nouveau != editeur.selection {
                demander(editeur, "ouvrir", nouveau, String::new());
            }
            return;
        }
        Action::Focus(champ) => {
            if let Some(valeur) = nombre_de(editeur, champ) {
                editeur.tampon = valeur;
            }
            editeur.focus = Some(champ);
        }
        Action::Liste(champ) => {
            editeur.liste = if editeur.liste == Some(champ) {
                None
            } else {
                Some(champ)
            };
            return;
        }
        Action::Choisir(champ, valeur) => match champ {
            Champ::Suivante => {
                if let Some(quete) = editeur.brouillon.as_mut() {
                    quete.suivante = (!valeur.is_empty()).then_some(valeur);
                }
            }
            Champ::Genre(rang) => {
                if let Some(objectif) = objectif_mut(editeur, rang) {
                    if objectif.genre != valeur {
                        objectif.cible.clear();
                        objectif.etape = None;
                    }
                    objectif.genre = valeur;
                }
            }
            Champ::Conversation(rang) => {
                if let Some(objectif) = objectif_mut(editeur, rang) {
                    objectif.cible = valeur;
                }
            }
            _ => {}
        },
        Action::Creer => {
            let nouveau = std::mem::take(&mut editeur.nouvel_id);
            demander(editeur, "creer", nouveau, String::new());
        }
        Action::FinAuto => {
            if let Some(quete) = editeur.brouillon.as_mut() {
                quete.fin_auto = !quete.fin_auto;
            }
        }
        Action::Parcourir(rang) => {
            let genre = editeur
                .brouillon
                .as_ref()
                .and_then(|quete| quete.objectifs.get(rang))
                .map_or(crate::selecteur::Genre::Objets, |objectif| {
                    crate::selecteur::genre_de(&objectif.genre)
                });
            editeur.attente = Some(rang);
            editeur.focus = None;
            crate::selecteur::ouvrir(genre);
        }
        Action::Repetable => {
            if let Some(quete) = editeur.brouillon.as_mut() {
                quete.repetable = if crate::logique::repetable(quete) {
                    None
                } else {
                    Some("oui".to_string())
                };
            }
        }
        Action::AjouterObjectif => {
            if let Some(quete) = editeur.brouillon.as_mut() {
                quete.objectifs.push(Objectif::default());
            }
        }
        Action::RetirerObjectif(rang) => {
            if let Some(quete) = editeur.brouillon.as_mut()
                && rang < quete.objectifs.len()
            {
                quete.objectifs.remove(rang);
            }
        }
        Action::MonterObjectif(rang) => {
            if let Some(quete) = editeur.brouillon.as_mut()
                && rang > 0
                && rang < quete.objectifs.len()
            {
                quete.objectifs.swap(rang, rang - 1);
            }
        }
        Action::MaPosition(rang) => {
            let position = host
                .local_player()
                .and_then(|joueur| joueur.entity().position(host));
            if let (Some([px, py, pz]), Some(objectif)) = (position, objectif_mut(editeur, rang)) {
                objectif.x = (px * 10.0).round() / 10.0;
                objectif.y = (py * 10.0).round() / 10.0;
                objectif.z = (pz * 10.0).round() / 10.0;
            }
        }
        Action::AjouterRecompense(commandes) => {
            if let Some(quete) = editeur.brouillon.as_mut() {
                let liste = if commandes {
                    &mut quete.recompenses
                } else {
                    &mut quete.recompenses_texte
                };
                liste.push(String::new());
            }
        }
        Action::RetirerRecompense(commandes, rang) => {
            if let Some(quete) = editeur.brouillon.as_mut() {
                let liste = if commandes {
                    &mut quete.recompenses
                } else {
                    &mut quete.recompenses_texte
                };
                if rang < liste.len() {
                    liste.remove(rang);
                }
            }
        }
        Action::Enregistrer => {
            if let Some(quete) = editeur.brouillon.as_mut() {
                quete.recompenses.retain(|r| !r.trim().is_empty());
                quete.recompenses_texte.retain(|r| !r.trim().is_empty());
                for objectif in &mut quete.objectifs {
                    if objectif.etape.as_ref().is_some_and(|e| e.trim().is_empty()) {
                        objectif.etape = None;
                    }
                }
                let contenu = serde_json::to_string(quete).unwrap_or_default();
                demander(editeur, "enregistrer", id, contenu);
                editeur.message = "Enregistrement…".to_string();
            }
        }
        Action::Annuler => {
            charger(editeur);
            editeur.message = "Modifications annulées.".to_string();
        }
        Action::Donner => demander(editeur, "donner", id, String::new()),
        Action::Reinitialiser => demander(editeur, "reinitialiser", id, String::new()),
        Action::Supprimer => {
            if editeur.confirmation {
                demander(editeur, "supprimer", id, String::new());
                editeur.confirmation = false;
            } else {
                editeur.confirmation = true;
                editeur.message = "Clique à nouveau pour supprimer la quête.".to_string();
            }
        }
        Action::OuvrirConversation(nom) => crate::conversations::demander_ouverture(&nom),
        Action::Fermer => A_FERMER.store(true, Ordering::Relaxed),
        Action::Rien => {}
    }
    editeur.liste = None;
}

pub fn cliquer(host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    if event.button != 0 {
        return Flow::Cancel;
    }
    let mut editeur = EDITEUR.lock().unwrap();
    let souris = event.screen.mouse;
    let action = editeur
        .zones
        .iter()
        .rev()
        .find(|(zone, _)| dans(*zone, souris))
        .map_or(Action::Rien, |(_, action)| action.clone());
    if matches!(action, Action::Rien) {
        editeur.liste = None;
        editeur.focus = None;
        return Flow::Cancel;
    }
    agir(host, &mut editeur, action);
    Flow::Cancel
}

pub fn molette(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let mut editeur = EDITEUR.lock().unwrap();
    let vers_haut = event.scroll[1] > 0.0;
    if event.screen.mouse[0] < 150.0 {
        editeur.defilement_ids = if vers_haut {
            editeur.defilement_ids.saturating_sub(2)
        } else {
            editeur.defilement_ids + 2
        };
    } else {
        editeur.defilement = (editeur.defilement + if vers_haut { -30.0 } else { 30.0 }).max(0.0);
    }
    editeur.liste = None;
    Flow::Cancel
}

pub fn touche(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if event.key == "key.keyboard.escape" {
        return Flow::Continue;
    }
    let mut editeur = EDITEUR.lock().unwrap();
    let Some(champ) = editeur.focus else {
        return Flow::Cancel;
    };
    match event.key {
        "key.keyboard.backspace" => {
            if let Some(texte) = texte_de(&mut editeur, champ) {
                texte.pop();
            }
            apres_saisie(&mut editeur);
        }
        "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.tab" => {
            editeur.focus = None
        }
        _ => {}
    }
    Flow::Cancel
}

pub fn caractere(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    let mut editeur = EDITEUR.lock().unwrap();
    let Some(champ) = editeur.focus else {
        return Flow::Cancel;
    };
    if event.c.is_control() {
        return Flow::Cancel;
    }
    if matches!(champ, Champ::Nombre(_) | Champ::Coord(..))
        && !(event.c.is_ascii_digit() || matches!(event.c, '.' | ',' | '-'))
    {
        return Flow::Cancel;
    }
    let limite = if matches!(champ, Champ::Recompense(_) | Champ::Description) {
        400
    } else {
        120
    };
    if let Some(texte) = texte_de(&mut editeur, champ)
        && texte.chars().count() < limite
    {
        texte.push(event.c);
    }
    apres_saisie(&mut editeur);
    Flow::Cancel
}
