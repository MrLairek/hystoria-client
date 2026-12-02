use crate::editeur::{BORD, DOUX, FOND, OR, PANNEAU, Pinceau, TEXTE};
use crate::{Choix, Conversation, Etape, couleur, dans};
use mod_api::{
    Flow, IPayloadContext, PlayerRef, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    ServerHost, ToClient, ToServer,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(mod_api::Wire, Clone)]
pub struct DemandeConversation {
    pub action: String,
    pub nom: String,
    pub contenu: Vec<String>,
}

#[derive(mod_api::Wire, Clone)]
pub struct EtatConversations {
    pub noms: Vec<String>,
    pub nom: String,
    pub contenu: Vec<String>,
    pub message: String,
    pub quetes: Vec<String>,
    pub pnjs: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<EtatConversations>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<DemandeConversation>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);

const COULEURS: [(&str, &str); 16] = [
    ("white", "Blanc"),
    ("gray", "Gris"),
    ("dark_gray", "Gris foncé"),
    ("black", "Noir"),
    ("gold", "Or"),
    ("yellow", "Jaune"),
    ("green", "Vert"),
    ("dark_green", "Vert foncé"),
    ("aqua", "Cyan"),
    ("dark_aqua", "Cyan foncé"),
    ("blue", "Bleu"),
    ("dark_blue", "Bleu foncé"),
    ("red", "Rouge"),
    ("dark_red", "Rouge foncé"),
    ("light_purple", "Rose"),
    ("dark_purple", "Violet"),
];

fn valide(nom: &str) -> bool {
    !nom.is_empty()
        && nom.len() <= 48
        && nom
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}





pub fn recevoir_demande(_: DemandeConversation, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cible {
    Choix(usize),
    Depart(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Champ {
    NouveauNom,
    NouvelleEtape,
    Titre,
    Ligne(usize),
    ChoixTexte(usize),
    Couleur(usize),
    Suite(usize),
    CondType(Cible, usize),
    CondQuete(Cible, usize),
    CondArg(Cible, usize),
    Marqueur(bool, usize, usize),
    Commande(usize, usize),
    MessageVerrou(usize),
    Demarrer(usize),
    Rendre(usize),
    DepartEtape(usize),
}

#[derive(Clone, Debug)]
enum Action {
    Selection(String),
    Etape(String),
    Departs,
    Focus(Champ),
    Liste(Champ),
    Choisir(Champ, String),
    Creer,
    AjouterEtape,
    RenommerEtape,
    SupprimerEtape,
    Depart,
    AjouterLigne,
    RetirerLigne(usize),
    AjouterChoix,
    RetirerChoix(usize),
    Monter(usize),
    Descendre(usize),
    Deplier(usize),
    CondAjouter(Cible),
    CondRetirer(Cible, usize),
    CondInverser(Cible, usize),
    Verrou(usize),
    Boutique(usize),
    MarqueurAjouter(bool, usize),
    MarqueurRetirer(bool, usize, usize),
    CommandeAjouter(usize),
    CommandeRetirer(usize, usize),
    DepartAjouter,
    DepartRetirer(usize),
    DepartMonter(usize),
    OuvrirQuete(String),
    OuvrirPnj(String),
    Enregistrer,
    Annuler,
    Tester,
    Supprimer,
    Fermer,
    Rien,
}

const TYPES: [(&str, &str, &str); 15] = [
    ("marqueur", "A le marqueur", "nom_du_marqueur"),
    ("objet", "Possède l'objet", "minecraft:iron_ingot:10"),
    ("quete_disponible", "Quête disponible", ""),
    ("quete_active", "Quête en cours", ""),
    ("quete_prete", "Quête prête à rendre", ""),
    ("quete_finie", "Quête terminée", ""),
    ("metier", "A le métier", "forgeron"),
    ("rang_metier", "Rang de métier", "apprenti"),
    ("sans_metier", "Sans métier", ""),
    ("au_plafond", "Au rang maximal", ""),
    ("en_clan", "Fait partie d'un clan", ""),
    ("chef_de_clan", "Chef de clan", ""),
    ("clan_libre", "Clan sans royaume", ""),
    ("royaume", "Clan au service de", "valombre"),
    ("allegeance_possible", "Peut prêter serment", ""),
];

fn decouper(condition: &str) -> (bool, String, String) {
    let (inverse, reste) = match condition.strip_prefix('!') {
        Some(reste) => (true, reste),
        None => (false, condition),
    };
    let (genre, argument) = reste.split_once(':').unwrap_or((reste, ""));
    (inverse, genre.to_string(), argument.to_string())
}

fn assembler(inverse: bool, genre: &str, argument: &str) -> String {
    let negation = if inverse { "!" } else { "" };
    if argument.is_empty() {
        format!("{negation}{genre}")
    } else {
        format!("{negation}{genre}:{argument}")
    }
}

fn sans_argument(genre: &str) -> bool {
    matches!(
        genre,
        "sans_metier"
            | "au_plafond"
            | "en_clan"
            | "chef_de_clan"
            | "clan_libre"
            | "allegeance_possible"
    )
}

fn argument_quete(genre: &str) -> bool {
    genre.starts_with("quete_")
}

#[derive(Default)]
struct Editeur {
    ouvert: bool,
    noms: Vec<String>,
    quetes: Vec<String>,
    pnjs: Vec<String>,
    selection: String,
    origine: String,
    brouillon: Option<Conversation>,
    etape: Option<String>,
    departs: bool,
    deplie: Option<usize>,
    tampon: String,
    nouveau_nom: String,
    nouvelle_etape: String,
    focus: Option<Champ>,
    liste: Option<Champ>,
    message: String,
    zones: Vec<([f32; 4], Action)>,
    defilement_noms: usize,
    defilement_etapes: usize,
    defilement_detail: f32,
    confirmation: bool,
    demandes: Vec<DemandeConversation>,
    image: u64,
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

pub fn demandes() -> Vec<DemandeConversation> {
    std::mem::take(&mut EDITEUR.lock().unwrap().demandes)
}

pub fn demander_ouverture(nom: &str) {
    EDITEUR.lock().unwrap().demandes.push(DemandeConversation {
        action: "ouvrir".to_string(),
        nom: nom.to_string(),
        contenu: Vec::new(),
    });
}

fn charger(editeur: &mut Editeur) {
    editeur.brouillon = serde_json::from_str(&editeur.origine).ok();
    editeur.etape = editeur
        .brouillon
        .as_ref()
        .map(|conversation| conversation.depart.clone());
    editeur.departs = false;
    editeur.deplie = None;
    editeur.focus = None;
    editeur.liste = None;
    editeur.confirmation = false;
    editeur.defilement_detail = 0.0;
}

pub fn recevoir_etat(valeur: EtatConversations, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut editeur = EDITEUR.lock().unwrap();
    editeur.noms = valeur.noms;
    editeur.quetes = valeur.quetes;
    if !valeur.nom.is_empty() {
        editeur.pnjs = valeur.pnjs;
    }
    editeur.message = valeur.message;
    let recharger = !valeur.nom.is_empty()
        && (editeur.selection != valeur.nom
            || editeur.brouillon.is_none()
            || editeur.message.starts_with("Enregistré")
            || editeur.message == "Conversation créée.");
    if !valeur.nom.is_empty() {
        editeur.selection = valeur.nom;
        editeur.origine = crate::recoller(&valeur.contenu);
    }
    if recharger {
        charger(&mut editeur);
    }
    if !editeur.noms.contains(&editeur.selection) {
        editeur.selection.clear();
        editeur.brouillon = None;
        editeur.etape = None;
    }
    if !editeur.ouvert {
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn demander(editeur: &mut Editeur, action: &str, nom: String, contenu: String) {
    editeur.demandes.push(DemandeConversation {
        action: action.to_string(),
        nom,
        contenu: crate::decouper(&contenu),
    });
}

fn choix_mut(editeur: &mut Editeur, rang: usize) -> Option<&mut Choix> {
    let id = editeur.etape.clone()?;
    editeur
        .brouillon
        .as_mut()?
        .etapes
        .get_mut(&id)?
        .choix
        .get_mut(rang)
}

fn conditions_mut(editeur: &mut Editeur, cible: Cible) -> Option<&mut Vec<String>> {
    match cible {
        Cible::Choix(rang) => choix_mut(editeur, rang).map(|choix| &mut choix.conditions),
        Cible::Depart(rang) => editeur
            .brouillon
            .as_mut()?
            .departs
            .get_mut(rang)
            .map(|depart| &mut depart.conditions),
    }
}

fn condition(editeur: &mut Editeur, cible: Cible, rang: usize) -> Option<(bool, String, String)> {
    conditions_mut(editeur, cible)?
        .get(rang)
        .map(|texte| decouper(texte))
}

fn changer_condition(
    editeur: &mut Editeur,
    cible: Cible,
    rang: usize,
    modifier: impl FnOnce(&mut bool, &mut String, &mut String),
) {
    if let Some(texte) = conditions_mut(editeur, cible).and_then(|liste| liste.get_mut(rang)) {
        let (mut inverse, mut genre, mut argument) = decouper(texte);
        modifier(&mut inverse, &mut genre, &mut argument);
        *texte = assembler(inverse, &genre, &argument);
    }
}

fn texte_de(editeur: &mut Editeur, champ: Champ) -> Option<&mut String> {
    match champ {
        Champ::NouveauNom => return Some(&mut editeur.nouveau_nom),
        Champ::NouvelleEtape => return Some(&mut editeur.nouvelle_etape),
        Champ::CondArg(..) => return Some(&mut editeur.tampon),
        Champ::Marqueur(ajouter, rang, item) => {
            let choix = choix_mut(editeur, rang)?;
            let liste = if ajouter {
                &mut choix.marqueurs_ajouter
            } else {
                &mut choix.marqueurs_retirer
            };
            return liste.get_mut(item);
        }
        Champ::Commande(rang, item) => return choix_mut(editeur, rang)?.commandes.get_mut(item),
        Champ::MessageVerrou(rang) => {
            return Some(
                choix_mut(editeur, rang)?
                    .message_verrouille
                    .get_or_insert_with(String::new),
            );
        }
        _ => {}
    }
    let id = editeur.etape.clone()?;
    let etape = editeur.brouillon.as_mut()?.etapes.get_mut(&id)?;
    match champ {
        Champ::Titre => Some(etape.titre.get_or_insert_with(String::new)),
        Champ::Ligne(rang) => etape.texte.get_mut(rang),
        Champ::ChoixTexte(rang) => etape.choix.get_mut(rang).map(|choix| &mut choix.texte),
        _ => None,
    }
}

fn apres_saisie(editeur: &mut Editeur) {
    if let Some(Champ::CondArg(cible, rang)) = editeur.focus {
        let valeur = editeur.tampon.clone();
        changer_condition(editeur, cible, rang, |_, _, argument| *argument = valeur);
    }
}

fn etapes_triees(conversation: &Conversation) -> Vec<String> {
    let mut ids: Vec<String> = conversation.etapes.keys().cloned().collect();
    ids.sort_by_key(|id| (*id != conversation.depart, id.clone()));
    ids
}

fn options(editeur: &Editeur, champ: Champ) -> Vec<(String, String)> {
    let etapes = || {
        editeur
            .brouillon
            .as_ref()
            .map(etapes_triees)
            .unwrap_or_default()
    };
    let quetes = |aucune: bool| {
        aucune
            .then(|| (String::new(), "(aucune)".to_string()))
            .into_iter()
            .chain(
                editeur
                    .quetes
                    .iter()
                    .map(|quete| (quete.clone(), quete.clone())),
            )
            .collect()
    };
    match champ {
        Champ::Couleur(_) => COULEURS
            .iter()
            .map(|(v, l)| (v.to_string(), l.to_string()))
            .collect(),
        Champ::Suite(_) => std::iter::once((String::new(), "(fin de la conversation)".to_string()))
            .chain(
                etapes()
                    .into_iter()
                    .map(|id| (id.clone(), format!("→ {id}"))),
            )
            .collect(),
        Champ::DepartEtape(_) => etapes()
            .into_iter()
            .map(|id| (id.clone(), format!("→ {id}")))
            .collect(),
        Champ::CondType(..) => TYPES
            .iter()
            .map(|(v, l, _)| (v.to_string(), l.to_string()))
            .collect(),
        Champ::CondQuete(..) => quetes(false),
        Champ::Demarrer(_) | Champ::Rendre(_) => quetes(true),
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
    haut: f32,
    bas: f32,
}

impl Cadre {
    fn voit(&self, y: f32, h: f32) -> bool {
        y >= self.haut && y + h <= self.bas
    }
}

fn deroulante(
    p: &mut Pinceau<Action>,
    listes: &mut Vec<([f32; 4], Champ)>,
    cadre: &Cadre,
    zone: [f32; 4],
    champ: Champ,
    texte: &str,
    teinte: u32,
) {
    p.cadre(
        zone,
        0xFF0B0B10,
        if cadre.liste == Some(champ) { OR } else { BORD },
    );
    let court = raccourcir(&*p.draw, texte, zone[2] - 16.0);
    p.texte(&court, [zone[0] + 4.0, zone[1] + 4.0], teinte);
    p.texte("v", [zone[0] + zone[2] - 9.0, zone[1] + 4.0], DOUX);
    p.zones.push((zone, Action::Liste(champ)));
    listes.push((zone, champ));
}

fn dessiner_conditions(
    p: &mut Pinceau<Action>,
    listes: &mut Vec<([f32; 4], Champ)>,
    cadre: &Cadre,
    cible: Cible,
    conditions: &[String],
    tampon: &str,
    x: f32,
    mut y: f32,
    large: f32,
) -> f32 {
    for (rang, texte) in conditions.iter().enumerate() {
        if cadre.voit(y, 16.0) {
            let (inverse, genre, argument) = decouper(texte);
            p.bouton(
                [x, y, 26.0, 16.0],
                "non",
                if inverse { 0xFF6A2A2A } else { 0xFF22222A },
                Action::CondInverser(cible, rang),
            );
            let libelle = TYPES
                .iter()
                .find(|(v, _, _)| *v == genre)
                .map_or(genre.clone(), |(_, l, _)| l.to_string());
            deroulante(
                p,
                listes,
                cadre,
                [x + 30.0, y, 120.0, 16.0],
                Champ::CondType(cible, rang),
                &libelle,
                TEXTE,
            );
            let reste = (large - 176.0).max(60.0);
            let zone = [x + 154.0, y, reste, 16.0];
            if argument_quete(&genre) {
                let affiche = if argument.is_empty() {
                    "(choisir une quête)".to_string()
                } else {
                    argument.clone()
                };
                deroulante(
                    p,
                    listes,
                    cadre,
                    zone,
                    Champ::CondQuete(cible, rang),
                    &affiche,
                    TEXTE,
                );
            } else if !sans_argument(&genre) {
                let champ = Champ::CondArg(cible, rang);
                let actif = cadre.focus == Some(champ);
                let valeur = if actif {
                    tampon.to_string()
                } else {
                    argument.clone()
                };
                let exemple = TYPES
                    .iter()
                    .find(|(v, _, _)| *v == genre)
                    .map_or("", |(_, _, e)| e);
                p.champ(
                    zone,
                    &valeur,
                    actif,
                    exemple,
                    Action::Focus(champ),
                    cadre.image,
                );
            }
            p.bouton(
                [x + large - 18.0, y + 1.0, 14.0, 14.0],
                "x",
                0xFF4A2424,
                Action::CondRetirer(cible, rang),
            );
        }
        y += 19.0;
    }
    if cadre.voit(y, 14.0) {
        p.bouton(
            [x, y, 90.0, 14.0],
            "+ Condition",
            0xFF2A2A33,
            Action::CondAjouter(cible),
        );
    }
    y + 18.0
}

fn dessiner_liste_texte(
    p: &mut Pinceau<Action>,
    cadre: &Cadre,
    elements: &[String],
    champ: impl Fn(usize) -> Champ,
    retirer: impl Fn(usize) -> Action,
    ajouter: Action,
    exemple: &str,
    x: f32,
    mut y: f32,
    large: f32,
) -> f32 {
    for (rang, texte) in elements.iter().enumerate() {
        if cadre.voit(y, 16.0) {
            let c = champ(rang);
            p.champ(
                [x, y, large - 22.0, 16.0],
                texte,
                cadre.focus == Some(c),
                exemple,
                Action::Focus(c),
                cadre.image,
            );
            p.bouton(
                [x + large - 18.0, y + 1.0, 14.0, 14.0],
                "x",
                0xFF4A2424,
                retirer(rang),
            );
        }
        y += 19.0;
    }
    if cadre.voit(y, 14.0) {
        p.bouton([x, y, 24.0, 14.0], "+", 0xFF2A2A33, ajouter);
    }
    y + 18.0
}

pub fn dessiner(event: &mut ScreenRenderPostEvent<'_>) {
    let mut editeur = EDITEUR.lock().unwrap();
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
    p.texte("Conversations", [10.0, 10.0], OR);
    let nouveau_nom = editeur.nouveau_nom.clone();
    p.champ(
        [8.0, 24.0, 96.0, 16.0],
        &nouveau_nom,
        focus == Some(Champ::NouveauNom),
        "nom",
        Action::Focus(Champ::NouveauNom),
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
    editeur.defilement_noms = editeur
        .defilement_noms
        .min(editeur.noms.len().saturating_sub(visibles));
    for (rang, nom) in editeur
        .noms
        .iter()
        .skip(editeur.defilement_noms)
        .take(visibles)
        .enumerate()
    {
        let zone = [4.0, 48.0 + rang as f32 * ligne, barre - 8.0, ligne - 1.0];
        let choisi = *nom == editeur.selection;
        if choisi {
            p.draw.fill(zone, 0xFF3A3020);
        } else if dans(zone, souris) {
            p.draw.fill(zone, 0xFF24242D);
        }
        p.texte(
            nom,
            [zone[0] + 6.0, zone[1] + 3.0],
            if choisi { OR } else { TEXTE },
        );
        p.zones.push((zone, Action::Selection(nom.clone())));
    }

    let Some(conversation) = editeur.brouillon.clone() else {
        p.texte(
            "Choisis une conversation à gauche, ou crée-en une nouvelle.",
            [barre + 14.0, 14.0],
            DOUX,
        );
        bas(&mut p, &editeur, largeur, hauteur, barre + 14.0, false);
        editeur.zones = p.zones;
        return;
    };

    let x1 = barre + 10.0;
    let colonne = 210.0;
    p.cadre([x1, 0.0, colonne, hauteur - 40.0], 0xFF141419, BORD);
    p.texte("Étapes", [x1 + 8.0, 10.0], OR);
    let nouvelle = editeur.nouvelle_etape.clone();
    p.champ(
        [x1 + 6.0, 24.0, 96.0, 16.0],
        &nouvelle,
        focus == Some(Champ::NouvelleEtape),
        "id d'étape",
        Action::Focus(Champ::NouvelleEtape),
        image,
    );
    p.bouton(
        [x1 + 106.0, 24.0, 46.0, 16.0],
        "Ajouter",
        0xFF24452B,
        Action::AjouterEtape,
    );
    p.bouton(
        [x1 + 156.0, 24.0, 48.0, 16.0],
        "Renommer",
        0xFF2A2A33,
        Action::RenommerEtape,
    );
    let zone_departs = [x1 + 6.0, 46.0, colonne - 12.0, 16.0];
    p.cadre(
        zone_departs,
        if editeur.departs {
            0xFF2A2516
        } else {
            0xFF1C1C23
        },
        if editeur.departs { OR } else { BORD },
    );
    p.texte(
        &format!("Départs conditionnels ({})", conversation.departs.len()),
        [zone_departs[0] + 5.0, zone_departs[1] + 4.0],
        if editeur.departs { OR } else { 0xFF7FA6C9 },
    );
    p.zones.push((zone_departs, Action::Departs));
    let carte = 40.0;
    let haut_cartes = 66.0;
    let ids = etapes_triees(&conversation);
    let places = ((hauteur - 40.0 - haut_cartes) / (carte + 4.0)).max(1.0) as usize;
    editeur.defilement_etapes = editeur
        .defilement_etapes
        .min(ids.len().saturating_sub(places));
    for (rang, id) in ids
        .iter()
        .skip(editeur.defilement_etapes)
        .take(places)
        .enumerate()
    {
        let zone = [
            x1 + 6.0,
            haut_cartes + rang as f32 * (carte + 4.0),
            colonne - 12.0,
            carte,
        ];
        let choisie = !editeur.departs && editeur.etape.as_deref() == Some(id.as_str());
        p.cadre(
            zone,
            if choisie { 0xFF2A2516 } else { 0xFF1C1C23 },
            if choisie { OR } else { BORD },
        );
        let etape = &conversation.etapes[id];
        let entete = if *id == conversation.depart {
            format!("★ {id}")
        } else {
            id.clone()
        };
        p.texte(
            &entete,
            [zone[0] + 5.0, zone[1] + 4.0],
            if choisie { OR } else { TEXTE },
        );
        let premiere = etape.texte.first().cloned().unwrap_or_default();
        let resume = raccourcir(&*p.draw, &premiere, zone[2] - 10.0);
        p.texte(&resume, [zone[0] + 5.0, zone[1] + 15.0], DOUX);
        let suites: Vec<String> = etape
            .choix
            .iter()
            .map(|choix| choix.suite.clone().unwrap_or_else(|| "fin".to_string()))
            .collect();
        let fleches = if suites.is_empty() {
            "→ (aucun choix)".to_string()
        } else {
            format!("→ {}", suites.join(", "))
        };
        let fleches = raccourcir(&*p.draw, &fleches, zone[2] - 10.0);
        p.texte(&fleches, [zone[0] + 5.0, zone[1] + 27.0], 0xFF7FA6C9);
        p.zones.push((zone, Action::Etape(id.clone())));
    }

    let x2 = x1 + colonne + 12.0;
    let large = largeur - x2 - 12.0;
    let mut listes: Vec<([f32; 4], Champ)> = Vec::new();
    let cadre = Cadre {
        focus,
        liste: editeur.liste,
        image,
        haut: 0.0,
        bas: hauteur - 44.0,
    };
    let tampon = editeur.tampon.clone();
    let mut y = 8.0 - editeur.defilement_detail;
    if cadre.voit(y, 14.0) {
        p.texte("Utilisée par :", [x2, y + 3.0], DOUX);
        let mut xp = x2 + p.draw.text_width("Utilisée par :") + 6.0;
        if editeur.pnjs.is_empty() {
            p.texte("aucun PNJ", [xp, y + 3.0], 0xFF60606B);
        }
        for pnj in editeur.pnjs.clone() {
            let w = p.draw.text_width(&pnj) + 12.0;
            p.bouton(
                [xp, y, w, 14.0],
                &pnj,
                0xFF24324A,
                Action::OuvrirPnj(pnj.clone()),
            );
            xp += w + 4.0;
        }
    }
    y += 22.0;
    let mut contenu = false;
    if editeur.departs {
        contenu = true;
        if cadre.voit(y, 10.0) {
            p.texte("Départs conditionnels", [x2, y], OR);
        }
        y += 12.0;
        if cadre.voit(y, 10.0) {
            p.texte(
                "Le premier départ dont les conditions sont remplies choisit l'étape d'ouverture.",
                [x2, y],
                0xFF60606B,
            );
        }
        y += 11.0;
        if cadre.voit(y, 10.0) {
            p.texte(
                &format!(
                    "Sinon, la conversation s'ouvre sur ★ {}.",
                    conversation.depart
                ),
                [x2, y],
                0xFF60606B,
            );
        }
        y += 16.0;
        for (rang, depart) in conversation.departs.iter().enumerate() {
            if cadre.voit(y, 16.0) {
                p.texte(&format!("{}.", rang + 1), [x2, y + 4.0], OR);
                let manquante = !conversation.etapes.contains_key(&depart.etape);
                deroulante(
                    &mut p,
                    &mut listes,
                    &cadre,
                    [x2 + 16.0, y, 160.0, 16.0],
                    Champ::DepartEtape(rang),
                    &format!("→ {}", depart.etape),
                    if manquante { 0xFFE05555 } else { TEXTE },
                );
                p.bouton(
                    [x2 + large - 35.0, y + 1.0, 14.0, 14.0],
                    "^",
                    0xFF2A2A33,
                    Action::DepartMonter(rang),
                );
                p.bouton(
                    [x2 + large - 18.0, y + 1.0, 14.0, 14.0],
                    "x",
                    0xFF4A2424,
                    Action::DepartRetirer(rang),
                );
            }
            y += 20.0;
            if cadre.voit(y, 10.0) {
                p.texte("si :", [x2 + 16.0, y], DOUX);
            }
            y += 11.0;
            y = dessiner_conditions(
                &mut p,
                &mut listes,
                &cadre,
                Cible::Depart(rang),
                &depart.conditions,
                &tampon,
                x2 + 16.0,
                y,
                large - 16.0,
            );
            y += 6.0;
        }
        if cadre.voit(y, 16.0) {
            p.bouton(
                [x2, y, 90.0, 16.0],
                "+ Départ",
                0xFF24452B,
                Action::DepartAjouter,
            );
        }
        y += 24.0;
    } else if let Some(id) = editeur.etape.clone()
        && let Some(etape) = conversation.etapes.get(&id)
    {
        contenu = true;
        if cadre.voit(y, 16.0) {
            p.texte(&format!("Étape : {id}"), [x2, y + 4.0], OR);
            if id != conversation.depart {
                p.bouton(
                    [x2 + large - 186.0, y, 90.0, 16.0],
                    "Étape de départ",
                    0xFF3A3020,
                    Action::Depart,
                );
            }
            p.bouton(
                [x2 + large - 90.0, y, 90.0, 16.0],
                "Supprimer l'étape",
                0xFF4A2424,
                Action::SupprimerEtape,
            );
        }
        y += 24.0;
        if cadre.voit(y, 16.0) {
            p.texte("Titre", [x2, y + 4.0], DOUX);
            let titre = etape.titre.clone().unwrap_or_default();
            p.champ(
                [x2 + 60.0, y, large - 60.0, 16.0],
                &titre,
                focus == Some(Champ::Titre),
                "(nom du PNJ)",
                Action::Focus(Champ::Titre),
                image,
            );
        }
        y += 24.0;
        if cadre.voit(y, 10.0) {
            p.texte("Texte du PNJ  ({prenom} = nom du joueur)", [x2, y], DOUX);
        }
        y += 12.0;
        for (rang, ligne) in etape.texte.iter().enumerate() {
            if cadre.voit(y, 16.0) {
                p.champ(
                    [x2, y, large - 20.0, 16.0],
                    ligne,
                    focus == Some(Champ::Ligne(rang)),
                    "",
                    Action::Focus(Champ::Ligne(rang)),
                    image,
                );
                p.bouton(
                    [x2 + large - 16.0, y + 1.0, 14.0, 14.0],
                    "x",
                    0xFF4A2424,
                    Action::RetirerLigne(rang),
                );
            }
            y += 19.0;
        }
        if cadre.voit(y, 16.0) {
            p.bouton(
                [x2, y, 80.0, 16.0],
                "+ Ligne",
                0xFF2A2A33,
                Action::AjouterLigne,
            );
        }
        y += 26.0;
        if cadre.voit(y, 10.0) {
            p.texte("Choix du joueur", [x2, y], DOUX);
        }
        y += 12.0;
        for (rang, choix) in etape.choix.iter().enumerate() {
            let bloc = 42.0;
            let deplie = editeur.deplie == Some(rang);
            if cadre.voit(y, bloc) {
                p.cadre(
                    [x2, y, large, bloc],
                    if deplie { 0xFF1B1912 } else { 0xFF15151B },
                    if deplie { OR } else { BORD },
                );
                p.texte(&format!("{}.", rang + 1), [x2 + 4.0, y + 7.0], OR);
                p.champ(
                    [x2 + 18.0, y + 3.0, large - 128.0, 16.0],
                    &choix.texte,
                    focus == Some(Champ::ChoixTexte(rang)),
                    "",
                    Action::Focus(Champ::ChoixTexte(rang)),
                    image,
                );
                let reglages = choix.conditions.len()
                    + choix.commandes.len()
                    + choix.marqueurs_ajouter.len()
                    + choix.marqueurs_retirer.len()
                    + usize::from(choix.demarrer_quete.is_some())
                    + usize::from(choix.rendre_quete.is_some());
                let libelle = if reglages > 0 {
                    format!("Détails ({reglages})")
                } else {
                    "Détails".to_string()
                };
                p.bouton(
                    [x2 + large - 106.0, y + 4.0, 52.0, 14.0],
                    &libelle,
                    if deplie { 0xFF3A3020 } else { 0xFF2A2A33 },
                    Action::Deplier(rang),
                );
                p.bouton(
                    [x2 + large - 52.0, y + 4.0, 14.0, 14.0],
                    "^",
                    0xFF2A2A33,
                    Action::Monter(rang),
                );
                p.bouton(
                    [x2 + large - 35.0, y + 4.0, 14.0, 14.0],
                    "v",
                    0xFF2A2A33,
                    Action::Descendre(rang),
                );
                p.bouton(
                    [x2 + large - 18.0, y + 4.0, 14.0, 14.0],
                    "x",
                    0xFF4A2424,
                    Action::RetirerChoix(rang),
                );
                let libelle = COULEURS
                    .iter()
                    .find(|(v, _)| *v == choix.couleur)
                    .map_or("Blanc", |(_, l)| l);
                deroulante(
                    &mut p,
                    &mut listes,
                    &cadre,
                    [x2 + 18.0, y + 23.0, 100.0, 16.0],
                    Champ::Couleur(rang),
                    libelle,
                    couleur(&choix.couleur),
                );
                let suite = choix.suite.clone().map_or_else(
                    || "(fin de la conversation)".to_string(),
                    |s| format!("→ {s}"),
                );
                let manquante = choix
                    .suite
                    .as_ref()
                    .is_some_and(|s| !conversation.etapes.contains_key(s));
                deroulante(
                    &mut p,
                    &mut listes,
                    &cadre,
                    [x2 + 124.0, y + 23.0, (large - 130.0).max(80.0), 16.0],
                    Champ::Suite(rang),
                    &suite,
                    if manquante { 0xFFE05555 } else { TEXTE },
                );
            }
            y += bloc + 4.0;
            if deplie {
                let x3 = x2 + 12.0;
                let l3 = large - 12.0;
                if cadre.voit(y, 10.0) {
                    p.texte("Conditions (toutes doivent être remplies)", [x3, y], DOUX);
                }
                y += 12.0;
                y = dessiner_conditions(
                    &mut p,
                    &mut listes,
                    &cadre,
                    Cible::Choix(rang),
                    &choix.conditions,
                    &tampon,
                    x3,
                    y,
                    l3,
                );
                if cadre.voit(y, 14.0) {
                    let zone = [x3, y, 12.0, 12.0];
                    p.cadre(
                        zone,
                        if choix.visible_si_verrouille {
                            OR
                        } else {
                            0xFF0B0B10
                        },
                        BORD,
                    );
                    p.zones.push((zone, Action::Verrou(rang)));
                    p.texte(
                        "Visible mais verrouillé si les conditions manquent",
                        [x3 + 18.0, y + 2.0],
                        TEXTE,
                    );
                }
                y += 18.0;
                if choix.visible_si_verrouille {
                    if cadre.voit(y, 16.0) {
                        let message = choix.message_verrouille.clone().unwrap_or_default();
                        p.champ(
                            [x3, y, l3, 16.0],
                            &message,
                            focus == Some(Champ::MessageVerrou(rang)),
                            "Message affiché au survol",
                            Action::Focus(Champ::MessageVerrou(rang)),
                            image,
                        );
                    }
                    y += 22.0;
                }
                if cadre.voit(y, 16.0) {
                    p.texte("Démarre", [x3, y + 4.0], DOUX);
                    let demarre = choix
                        .demarrer_quete
                        .clone()
                        .unwrap_or_else(|| "(aucune)".to_string());
                    let largeur_d = (l3 / 2.0 - 72.0).max(60.0);
                    deroulante(
                        &mut p,
                        &mut listes,
                        &cadre,
                        [x3 + 46.0, y, largeur_d, 16.0],
                        Champ::Demarrer(rang),
                        &demarre,
                        TEXTE,
                    );
                    if let Some(quete) = &choix.demarrer_quete {
                        p.bouton(
                            [x3 + 50.0 + largeur_d, y, 16.0, 16.0],
                            "→",
                            0xFF24324A,
                            Action::OuvrirQuete(quete.clone()),
                        );
                    }
                    let x4 = x3 + l3 / 2.0;
                    p.texte("Rend", [x4, y + 4.0], DOUX);
                    let rend = choix
                        .rendre_quete
                        .clone()
                        .unwrap_or_else(|| "(aucune)".to_string());
                    let largeur_r = (l3 / 2.0 - 52.0).max(60.0);
                    deroulante(
                        &mut p,
                        &mut listes,
                        &cadre,
                        [x4 + 30.0, y, largeur_r, 16.0],
                        Champ::Rendre(rang),
                        &rend,
                        TEXTE,
                    );
                    if let Some(quete) = &choix.rendre_quete {
                        p.bouton(
                            [x4 + 34.0 + largeur_r, y, 16.0, 16.0],
                            "→",
                            0xFF24324A,
                            Action::OuvrirQuete(quete.clone()),
                        );
                    }
                }
                y += 24.0;
                if cadre.voit(y, 14.0) {
                    let zone = [x3, y, 12.0, 12.0];
                    p.cadre(
                        zone,
                        if choix.ouvrir_boutique {
                            OR
                        } else {
                            0xFF0B0B10
                        },
                        BORD,
                    );
                    p.zones.push((zone, Action::Boutique(rang)));
                    p.texte(
                        "Ouvre la boutique du PNJ (au lieu de passer à la suite)",
                        [x3 + 18.0, y + 2.0],
                        TEXTE,
                    );
                }
                y += 18.0;
                for (ajouter, titre) in [(true, "Marqueurs ajoutés"), (false, "Marqueurs retirés")]
                {
                    if cadre.voit(y, 10.0) {
                        p.texte(titre, [x3, y], DOUX);
                    }
                    y += 12.0;
                    let elements = if ajouter {
                        &choix.marqueurs_ajouter
                    } else {
                        &choix.marqueurs_retirer
                    };
                    y = dessiner_liste_texte(
                        &mut p,
                        &cadre,
                        elements,
                        |item| Champ::Marqueur(ajouter, rang, item),
                        |item| Action::MarqueurRetirer(ajouter, rang, item),
                        Action::MarqueurAjouter(ajouter, rang),
                        "nom_du_marqueur",
                        x3,
                        y,
                        l3,
                    );
                }
                if cadre.voit(y, 10.0) {
                    p.texte("Commandes  (%joueur% = nom du joueur)", [x3, y], DOUX);
                }
                y += 12.0;
                y = dessiner_liste_texte(
                    &mut p,
                    &cadre,
                    &choix.commandes,
                    |item| Champ::Commande(rang, item),
                    |item| Action::CommandeRetirer(rang, item),
                    Action::CommandeAjouter(rang),
                    "give %joueur% minecraft:bread 3",
                    x3,
                    y,
                    l3,
                );
                y += 8.0;
            }
        }
        if cadre.voit(y, 16.0) {
            p.bouton(
                [x2, y, 80.0, 16.0],
                "+ Choix",
                0xFF24452B,
                Action::AjouterChoix,
            );
        }
        y += 24.0;
    }
    if contenu {
        let total = y + editeur.defilement_detail;
        editeur.defilement_detail = editeur.defilement_detail.min((total - cadre.bas).max(0.0));
    }

    bas(&mut p, &editeur, largeur, hauteur, x1, true);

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
            let teinte = if matches!(champ, Champ::Couleur(_)) {
                couleur(&valeur)
            } else {
                TEXTE
            };
            p.texte(&libelle, [ligne[0] + 4.0, ligne[1] + 3.0], teinte);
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
            [x, y, 80.0, 20.0],
            "Enregistrer",
            0xFF2C5A35,
            Action::Enregistrer,
        );
        x += 86.0;
        p.bouton([x, y, 60.0, 20.0], "Annuler", 0xFF2A2A33, Action::Annuler);
        x += 66.0;
        p.bouton([x, y, 60.0, 20.0], "Tester", 0xFF24324A, Action::Tester);
        x += 66.0;
        let libelle = if editeur.confirmation {
            "Confirmer ?"
        } else {
            "Supprimer"
        };
        p.bouton([x, y, 70.0, 20.0], libelle, 0xFF5A2626, Action::Supprimer);
        x += 76.0;
    }
    p.bouton([x, y, 56.0, 20.0], "Fermer", 0xFF2A2A33, Action::Fermer);
    x += 64.0;
    let message = raccourcir(&*p.draw, &editeur.message, (largeur - x - 10.0).max(40.0));
    p.texte(&message, [x, y + 6.0], OR);
}

fn modifier_etape(editeur: &mut Editeur, action: impl FnOnce(&mut Etape)) {
    let Some(id) = editeur.etape.clone() else {
        return;
    };
    if let Some(etape) = editeur
        .brouillon
        .as_mut()
        .and_then(|conversation| conversation.etapes.get_mut(&id))
    {
        action(etape);
    }
}

fn modifier_choix(editeur: &mut Editeur, rang: usize, action: impl FnOnce(&mut Choix)) {
    if let Some(choix) = choix_mut(editeur, rang) {
        action(choix);
    }
}

fn agir(editeur: &mut Editeur, action: Action) {
    editeur.focus = None;
    if !matches!(action, Action::Supprimer) {
        editeur.confirmation = false;
    }
    match action {
        Action::Selection(nom) => {
            editeur.liste = None;
            if nom != editeur.selection {
                demander(editeur, "ouvrir", nom, String::new());
            }
            return;
        }
        Action::Etape(id) => {
            if editeur.etape.as_deref() != Some(id.as_str()) {
                editeur.deplie = None;
            }
            editeur.etape = Some(id);
            editeur.departs = false;
            editeur.defilement_detail = 0.0;
        }
        Action::Departs => {
            editeur.departs = true;
            editeur.defilement_detail = 0.0;
        }
        Action::Focus(champ) => {
            if let Champ::CondArg(cible, rang) = champ {
                editeur.tampon = condition(editeur, cible, rang)
                    .map(|(_, _, argument)| argument)
                    .unwrap_or_default();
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
            Champ::Couleur(rang) => modifier_choix(editeur, rang, |choix| choix.couleur = valeur),
            Champ::Suite(rang) => modifier_choix(editeur, rang, |choix| {
                choix.suite = (!valeur.is_empty()).then_some(valeur)
            }),
            Champ::Demarrer(rang) => modifier_choix(editeur, rang, |choix| {
                choix.demarrer_quete = (!valeur.is_empty()).then_some(valeur)
            }),
            Champ::Rendre(rang) => modifier_choix(editeur, rang, |choix| {
                choix.rendre_quete = (!valeur.is_empty()).then_some(valeur)
            }),
            Champ::CondType(cible, rang) => {
                changer_condition(editeur, cible, rang, |_, genre, argument| {
                    if argument_quete(genre) != argument_quete(&valeur) || sans_argument(&valeur) {
                        argument.clear();
                    }
                    *genre = valeur;
                })
            }
            Champ::CondQuete(cible, rang) => {
                changer_condition(editeur, cible, rang, |_, _, argument| *argument = valeur)
            }
            Champ::DepartEtape(rang) => {
                if let Some(depart) = editeur
                    .brouillon
                    .as_mut()
                    .and_then(|c| c.departs.get_mut(rang))
                {
                    depart.etape = valeur;
                }
            }
            _ => {}
        },
        Action::Creer => {
            let nom = std::mem::take(&mut editeur.nouveau_nom);
            demander(editeur, "creer", nom, String::new());
        }
        Action::AjouterEtape => {
            let id = editeur.nouvelle_etape.trim().to_lowercase();
            let Some(conversation) = editeur.brouillon.as_mut() else {
                return;
            };
            if !valide(&id) {
                editeur.message = "Identifiant d'étape invalide.".to_string();
            } else if conversation.etapes.contains_key(&id) {
                editeur.message = format!("L'étape {id} existe déjà.");
            } else {
                conversation.etapes.insert(
                    id.clone(),
                    Etape {
                        texte: vec![String::new()],
                        ..Etape::default()
                    },
                );
                editeur.etape = Some(id);
                editeur.departs = false;
                editeur.deplie = None;
                editeur.nouvelle_etape.clear();
            }
        }
        Action::RenommerEtape => {
            let nouveau = editeur.nouvelle_etape.trim().to_lowercase();
            let (Some(ancien), Some(conversation)) =
                (editeur.etape.clone(), editeur.brouillon.as_mut())
            else {
                return;
            };
            if !valide(&nouveau) || conversation.etapes.contains_key(&nouveau) {
                editeur.message = "Nouvel identifiant invalide ou déjà utilisé.".to_string();
            } else if let Some(etape) = conversation.etapes.remove(&ancien) {
                conversation.etapes.insert(nouveau.clone(), etape);
                for etape in conversation.etapes.values_mut() {
                    for choix in &mut etape.choix {
                        if choix.suite.as_deref() == Some(ancien.as_str()) {
                            choix.suite = Some(nouveau.clone());
                        }
                    }
                }
                if conversation.depart == ancien {
                    conversation.depart = nouveau.clone();
                }
                for depart in &mut conversation.departs {
                    if depart.etape == ancien {
                        depart.etape = nouveau.clone();
                    }
                }
                editeur.etape = Some(nouveau);
                editeur.nouvelle_etape.clear();
            }
        }
        Action::SupprimerEtape => {
            let (Some(id), Some(conversation)) =
                (editeur.etape.clone(), editeur.brouillon.as_mut())
            else {
                return;
            };
            conversation.etapes.remove(&id);
            if conversation.depart == id {
                conversation.depart = etapes_triees(conversation)
                    .into_iter()
                    .next()
                    .unwrap_or_default();
            }
            editeur.etape = Some(conversation.depart.clone()).filter(|depart| !depart.is_empty());
            editeur.deplie = None;
        }
        Action::Depart => {
            if let (Some(id), Some(conversation)) =
                (editeur.etape.clone(), editeur.brouillon.as_mut())
            {
                conversation.depart = id;
            }
        }
        Action::AjouterLigne => modifier_etape(editeur, |etape| etape.texte.push(String::new())),
        Action::RetirerLigne(rang) => modifier_etape(editeur, |etape| {
            if rang < etape.texte.len() {
                etape.texte.remove(rang);
            }
        }),
        Action::AjouterChoix => modifier_etape(editeur, |etape| etape.choix.push(Choix::default())),
        Action::RetirerChoix(rang) => {
            modifier_etape(editeur, |etape| {
                if rang < etape.choix.len() {
                    etape.choix.remove(rang);
                }
            });
            editeur.deplie = None;
        }
        Action::Monter(rang) => {
            modifier_etape(editeur, |etape| {
                if rang > 0 && rang < etape.choix.len() {
                    etape.choix.swap(rang, rang - 1);
                }
            });
            editeur.deplie = None;
        }
        Action::Descendre(rang) => {
            modifier_etape(editeur, |etape| {
                if rang + 1 < etape.choix.len() {
                    etape.choix.swap(rang, rang + 1);
                }
            });
            editeur.deplie = None;
        }
        Action::Deplier(rang) => {
            editeur.deplie = if editeur.deplie == Some(rang) {
                None
            } else {
                Some(rang)
            };
        }
        Action::CondAjouter(cible) => {
            if let Some(liste) = conditions_mut(editeur, cible) {
                liste.push("marqueur:".to_string());
            }
        }
        Action::CondRetirer(cible, rang) => {
            if let Some(liste) = conditions_mut(editeur, cible)
                && rang < liste.len()
            {
                liste.remove(rang);
            }
        }
        Action::CondInverser(cible, rang) => {
            changer_condition(editeur, cible, rang, |inverse, _, _| *inverse = !*inverse)
        }
        Action::Verrou(rang) => modifier_choix(editeur, rang, |choix| {
            choix.visible_si_verrouille = !choix.visible_si_verrouille
        }),
        Action::Boutique(rang) => modifier_choix(editeur, rang, |choix| {
            choix.ouvrir_boutique = !choix.ouvrir_boutique
        }),
        Action::MarqueurAjouter(ajouter, rang) => modifier_choix(editeur, rang, |choix| {
            let liste = if ajouter {
                &mut choix.marqueurs_ajouter
            } else {
                &mut choix.marqueurs_retirer
            };
            liste.push(String::new());
        }),
        Action::MarqueurRetirer(ajouter, rang, item) => modifier_choix(editeur, rang, |choix| {
            let liste = if ajouter {
                &mut choix.marqueurs_ajouter
            } else {
                &mut choix.marqueurs_retirer
            };
            if item < liste.len() {
                liste.remove(item);
            }
        }),
        Action::CommandeAjouter(rang) => {
            modifier_choix(editeur, rang, |choix| choix.commandes.push(String::new()))
        }
        Action::CommandeRetirer(rang, item) => modifier_choix(editeur, rang, |choix| {
            if item < choix.commandes.len() {
                choix.commandes.remove(item);
            }
        }),
        Action::DepartAjouter => {
            if let Some(conversation) = editeur.brouillon.as_mut() {
                let etape = conversation.depart.clone();
                conversation.departs.push(crate::Depart {
                    conditions: vec!["marqueur:".to_string()],
                    etape,
                });
            }
        }
        Action::DepartRetirer(rang) => {
            if let Some(conversation) = editeur.brouillon.as_mut()
                && rang < conversation.departs.len()
            {
                conversation.departs.remove(rang);
            }
        }
        Action::DepartMonter(rang) => {
            if let Some(conversation) = editeur.brouillon.as_mut()
                && rang > 0
                && rang < conversation.departs.len()
            {
                conversation.departs.swap(rang, rang - 1);
            }
        }
        Action::Enregistrer => {
            if let Some(conversation) = editeur.brouillon.as_mut() {
                for etape in conversation.etapes.values_mut() {
                    for choix in &mut etape.choix {
                        choix.marqueurs_ajouter.retain(|m| !m.trim().is_empty());
                        choix.marqueurs_retirer.retain(|m| !m.trim().is_empty());
                        choix.commandes.retain(|c| !c.trim().is_empty());
                        if choix
                            .message_verrouille
                            .as_ref()
                            .is_some_and(|m| m.trim().is_empty())
                        {
                            choix.message_verrouille = None;
                        }
                    }
                    if etape.titre.as_ref().is_some_and(|t| t.trim().is_empty()) {
                        etape.titre = None;
                    }
                }
                let contenu = serde_json::to_string(conversation).unwrap_or_default();
                let nom = editeur.selection.clone();
                demander(editeur, "enregistrer", nom, contenu);
                editeur.message = "Enregistrement…".to_string();
            }
        }
        Action::Annuler => {
            charger(editeur);
            editeur.message = "Modifications annulées.".to_string();
        }
        Action::Tester => {
            if let Some(conversation) = &editeur.brouillon {
                let contenu = serde_json::to_string(conversation).unwrap_or_default();
                let nom = editeur.selection.clone();
                demander(editeur, "tester", nom, contenu);
            }
        }
        Action::Supprimer => {
            if editeur.confirmation {
                let nom = editeur.selection.clone();
                demander(editeur, "supprimer", nom, String::new());
                editeur.confirmation = false;
            } else {
                editeur.confirmation = true;
                editeur.message = "Clique à nouveau pour supprimer la conversation.".to_string();
            }
        }
        Action::OuvrirQuete(id) => crate::editeur_quetes::demander_ouverture(&id),
        Action::OuvrirPnj(id) => crate::editeur::demander_ouverture(&id),
        Action::Fermer => A_FERMER.store(true, Ordering::Relaxed),
        Action::Rien => {}
    }
    editeur.liste = None;
}

pub fn cliquer(event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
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
    agir(&mut editeur, action);
    Flow::Cancel
}

pub fn molette(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    let mut editeur = EDITEUR.lock().unwrap();
    let vers_haut = event.scroll[1] > 0.0;
    let x = event.screen.mouse[0];
    if x < 150.0 {
        editeur.defilement_noms = if vers_haut {
            editeur.defilement_noms.saturating_sub(2)
        } else {
            editeur.defilement_noms + 2
        };
    } else if x < 370.0 {
        editeur.defilement_etapes = if vers_haut {
            editeur.defilement_etapes.saturating_sub(1)
        } else {
            editeur.defilement_etapes + 1
        };
    } else {
        editeur.defilement_detail =
            (editeur.defilement_detail + if vers_haut { -30.0 } else { 30.0 }).max(0.0);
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
        "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
            if let Champ::Ligne(rang) = champ {
                modifier_etape(&mut editeur, |etape| {
                    etape.texte.insert(rang + 1, String::new())
                });
                editeur.focus = Some(Champ::Ligne(rang + 1));
            } else {
                editeur.focus = None;
            }
        }
        "key.keyboard.tab" => editeur.focus = None,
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
    let limite = match champ {
        Champ::Ligne(_) | Champ::Commande(..) => 400,
        _ => 120,
    };
    if let Some(texte) = texte_de(&mut editeur, champ)
        && texte.chars().count() < limite
    {
        texte.push(event.c);
    }
    apres_saisie(&mut editeur);
    Flow::Cancel
}
