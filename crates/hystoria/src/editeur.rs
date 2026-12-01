use crate::habitants::{self, Place};
use crate::{Horaire, Pnj, SKINS, dans};
use mod_api::{
    ClientHost, Flow, GuiEntity, GuiEntityLook, GuiEntityView, IPayloadContext, PlayerRef,
    ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ServerHost, Tag, ToClient, ToServer,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

#[derive(mod_api::Wire, Clone)]
pub struct DemandeEditeur {
    pub action: String,
    pub id: String,
    pub contenu: Vec<String>,
}

#[derive(mod_api::Wire, Clone)]
pub struct EtatEditeur {
    pub pnjs: Vec<String>,
    pub places: Vec<String>,
    pub conversations: Vec<String>,
    pub selection: String,
    pub message: String,
    pub heure: i32,
}

pub static VERS_CLIENT: OnceLock<ToClient<EtatEditeur>> = OnceLock::new();
pub static VERS_SERVEUR: OnceLock<ToServer<DemandeEditeur>> = OnceLock::new();
pub static A_OUVRIR: AtomicBool = AtomicBool::new(false);
pub static A_FERMER: AtomicBool = AtomicBool::new(false);





pub fn recevoir_demande(_: DemandeEditeur, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Champ {
    NouvelId,
    Nom,
    Titre,
    Vie,
    Main,
    Secondaire,
    Tete,
    Torse,
    Jambes,
    Pieds,
    Skin,
    SkinUrl,
    Modele,
    Pose,
    Conversation,
    OffreObjet(usize),
    OffrePrixObjet(usize),
    OffreLibelle(usize),
}

#[derive(Clone, Debug)]
enum Action {
    Selection(String),
    Onglet(usize),
    Focus(Champ),
    Liste(Champ),
    Choisir(Champ, String),
    Invulnerable,
    Regarde,
    Pivoter(f32),
    AngleHoraire(usize, f32),
    Creer,
    Enregistrer,
    Annuler,
    Supprimer,
    Poser,
    Teleporter,
    Retirer,
    Fermer,
    HeureMoins(usize),
    HeurePlus(usize),
    RetirerHoraire(usize),
    AjouterHoraire,
    EditerConversation,
    Ronde,
    AjouterOffre,
    RetirerOffre(usize),
    NombreOffre(usize, i32),
    PrixOffre(usize, i32),
    SensOffre(usize),
    DeplacerOffre(usize, bool),
    Parcourir(Champ),
    Rien,
}

#[derive(Default)]
struct Editeur {
    ouvert: bool,
    pnjs: Vec<Pnj>,
    places: BTreeMap<String, Place>,
    conversations: Vec<String>,
    selection: String,
    brouillon: Option<Pnj>,
    vie: String,
    nouvel_id: String,
    onglet: usize,
    focus: Option<Champ>,
    liste: Option<Champ>,
    message: String,
    zones: Vec<([f32; 4], Action)>,
    defilement: usize,
    confirmation: bool,
    demandes: Vec<DemandeEditeur>,
    rotation: f32,
    image: u64,
    heure: u32,
    heure_recue: Option<Instant>,
    attente: Option<Champ>,
}

static EDITEUR: LazyLock<Mutex<Editeur>> = LazyLock::new(|| Mutex::new(Editeur::default()));

const ONGLETS: [&str; 8] = [
    "Identité",
    "Apparence",
    "Combat",
    "Équipement",
    "Routine",
    "Conversation",
    "Boutique",
    "Placement",
];
pub(crate) const FOND: u32 = 0xF0101016;
pub(crate) const PANNEAU: u32 = 0xFF18181F;
pub(crate) const BORD: u32 = 0xFF34343F;
pub(crate) const OR: u32 = 0xFFD9A441;
pub(crate) const TEXTE: u32 = 0xFFE6E6EA;
pub(crate) const DOUX: u32 = 0xFF8C8C99;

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
    EDITEUR.lock().unwrap().demandes.push(DemandeEditeur {
        action: "ouvrir".to_string(),
        id: id.to_string(),
        contenu: Vec::new(),
    });
}

pub fn demandes() -> Vec<DemandeEditeur> {
    std::mem::take(&mut EDITEUR.lock().unwrap().demandes)
}

fn charger_brouillon(editeur: &mut Editeur) {
    editeur.brouillon = editeur
        .pnjs
        .iter()
        .find(|pnj| pnj.id == editeur.selection)
        .cloned();
    editeur.vie = editeur
        .brouillon
        .as_ref()
        .map_or_else(String::new, |pnj| pnj.vie.to_string());
    editeur.confirmation = false;
    editeur.focus = None;
    editeur.liste = None;
}

pub fn recevoir_etat(valeur: EtatEditeur, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let mut editeur = EDITEUR.lock().unwrap();
    editeur.pnjs = serde_json::from_str(&crate::recoller(&valeur.pnjs)).unwrap_or_default();
    editeur.places = serde_json::from_str(&crate::recoller(&valeur.places)).unwrap_or_default();
    editeur.conversations = valeur.conversations;
    editeur.message = valeur.message;
    editeur.heure = valeur.heure.clamp(0, 23) as u32;
    editeur.heure_recue = Some(Instant::now());
    let recharger = editeur.brouillon.is_none()
        || editeur.selection != valeur.selection
        || editeur.message == "Enregistré."
        || editeur.message == "PNJ créé.";
    editeur.selection = valeur.selection;
    if recharger || !editeur.pnjs.iter().any(|pnj| pnj.id == editeur.selection) {
        charger_brouillon(&mut editeur);
    }
    if !editeur.ouvert {
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn demander(editeur: &mut Editeur, action: &str, contenu: String) {
    let id = if action == "creer" {
        editeur.nouvel_id.clone()
    } else {
        editeur.selection.clone()
    };
    editeur.demandes.push(DemandeEditeur {
        action: action.to_string(),
        id,
        contenu: crate::decouper(&contenu),
    });
}

fn texte_de(editeur: &mut Editeur, champ: Champ) -> Option<&mut String> {
    if champ == Champ::NouvelId {
        return Some(&mut editeur.nouvel_id);
    }
    if champ == Champ::Vie {
        return Some(&mut editeur.vie);
    }
    let pnj = editeur.brouillon.as_mut()?;
    Some(match champ {
        Champ::Nom => &mut pnj.nom,
        Champ::Titre => &mut pnj.titre,
        Champ::SkinUrl => &mut pnj.skin_url,
        Champ::Main => &mut pnj.equipement.main,
        Champ::Secondaire => &mut pnj.equipement.secondaire,
        Champ::Tete => &mut pnj.equipement.tete,
        Champ::Torse => &mut pnj.equipement.torse,
        Champ::Jambes => &mut pnj.equipement.jambes,
        Champ::Pieds => &mut pnj.equipement.pieds,
        Champ::OffreObjet(rang) => &mut pnj.boutique.get_mut(rang)?.objet,
        Champ::OffrePrixObjet(rang) => &mut pnj.boutique.get_mut(rang)?.prix_objet,
        Champ::OffreLibelle(rang) => &mut pnj.boutique.get_mut(rang)?.libelle,
        _ => return None,
    })
}

fn options(editeur: &Editeur, champ: Champ) -> Vec<(String, String)> {
    let paires = |valeurs: &[(&str, &str)]| {
        valeurs
            .iter()
            .map(|(v, l)| (v.to_string(), l.to_string()))
            .collect()
    };
    match champ {
        Champ::Skin => SKINS
            .iter()
            .map(|skin| (skin.to_string(), skin.to_string()))
            .collect(),
        Champ::Modele => paires(&[("large", "Large (bras épais)"), ("fin", "Fin (bras fins)")]),
        Champ::Pose => paires(&crate::corps::POSES),
        Champ::Conversation => std::iter::once((String::new(), "(aucune)".to_string()))
            .chain(editeur.conversations.iter().map(|c| (c.clone(), c.clone())))
            .collect(),
        _ => Vec::new(),
    }
}

fn valeur_liste(pnj: &Pnj, champ: Champ) -> &str {
    match champ {
        Champ::Skin => &pnj.skin,
        Champ::Modele => &pnj.modele,
        Champ::Pose => &pnj.pose,
        Champ::Conversation => &pnj.conversation,
        _ => "",
    }
}

pub(crate) struct Pinceau<'a, A> {
    pub(crate) draw: &'a mut dyn mod_api::DrawContext,
    pub(crate) zones: Vec<([f32; 4], A)>,
    pub(crate) souris: [f32; 2],
}

impl<A> Pinceau<'_, A> {
    pub(crate) fn cadre(&mut self, zone: [f32; 4], fond: u32, bord: u32) {
        self.draw.fill(zone, bord);
        self.draw.fill(
            [zone[0] + 1.0, zone[1] + 1.0, zone[2] - 2.0, zone[3] - 2.0],
            fond,
        );
    }

    pub(crate) fn texte(&mut self, texte: &str, position: [f32; 2], couleur: u32) {
        self.draw.text(texte, position, couleur, false);
    }

    pub(crate) fn bouton(&mut self, zone: [f32; 4], libelle: &str, couleur: u32, action: A) {
        let survol = dans(zone, self.souris);
        let fond = if survol { eclaircir(couleur) } else { couleur };
        self.cadre(zone, fond, if survol { OR } else { BORD });
        let largeur = self.draw.text_width(libelle);
        self.texte(
            libelle,
            [
                zone[0] + (zone[2] - largeur) / 2.0,
                zone[1] + (zone[3] - 8.0) / 2.0,
            ],
            TEXTE,
        );
        self.zones.push((zone, action));
    }

    pub(crate) fn champ(
        &mut self,
        zone: [f32; 4],
        valeur: &str,
        actif: bool,
        exemple: &str,
        action: A,
        image: u64,
    ) {
        self.cadre(zone, 0xFF0B0B10, if actif { OR } else { BORD });
        let largeur = zone[2] - 8.0;
        let mut visible: String = valeur.to_string();
        while self.draw.text_width(&visible) > largeur && !visible.is_empty() {
            visible.remove(0);
        }
        if valeur.is_empty() && !actif {
            self.texte(
                exemple,
                [zone[0] + 4.0, zone[1] + (zone[3] - 8.0) / 2.0],
                0xFF55555F,
            );
        } else {
            let curseur = if actif && (image / 30).is_multiple_of(2) {
                "_"
            } else {
                ""
            };
            self.texte(
                &format!("{visible}{curseur}"),
                [zone[0] + 4.0, zone[1] + (zone[3] - 8.0) / 2.0],
                TEXTE,
            );
        }
        self.zones.push((zone, action));
    }
}

pub(crate) fn eclaircir(couleur: u32) -> u32 {
    let canal = |decalage: u32| (((couleur >> decalage) & 0xFF) + 0x18).min(0xFF) << decalage;
    (couleur & 0xFF00_0000) | canal(16) | canal(8) | canal(0)
}

pub fn dessiner(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let mut editeur = EDITEUR.lock().unwrap();
    editeur.image = editeur.image.wrapping_add(1);
    editeur.rotation = (editeur.rotation + 0.6) % 360.0;
    if let Some(champ) = editeur.attente
        && let Some(id) = crate::selecteur::resultat()
    {
        if let Some(texte) = texte_de(&mut editeur, champ) {
            *texte = id;
        }
        editeur.attente = None;
    }
    let image = editeur.image;
    let souris = event.screen.mouse;
    let draw = &mut *event.draw;
    let [largeur, hauteur] = draw.size();
    let mut p = Pinceau {
        draw,
        zones: Vec::new(),
        souris,
    };
    p.draw.fill([0.0, 0.0, largeur, hauteur], FOND);

    let barre = 150.0;
    p.cadre([0.0, 0.0, barre, hauteur], PANNEAU, BORD);
    p.texte("PNJ", [10.0, 10.0], OR);
    let actif = editeur.focus == Some(Champ::NouvelId);
    let nouvel_id = editeur.nouvel_id.clone();
    p.champ(
        [8.0, 24.0, 96.0, 16.0],
        &nouvel_id,
        actif,
        "nouvel_id",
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
    let haut_liste = 48.0;
    let visibles = ((hauteur - haut_liste - 8.0) / ligne).max(1.0) as usize;
    editeur.defilement = editeur
        .defilement
        .min(editeur.pnjs.len().saturating_sub(visibles));
    for (rang, pnj) in editeur
        .pnjs
        .iter()
        .skip(editeur.defilement)
        .take(visibles)
        .enumerate()
    {
        let zone = [
            4.0,
            haut_liste + rang as f32 * ligne,
            barre - 8.0,
            ligne - 1.0,
        ];
        let choisi = pnj.id == editeur.selection;
        if choisi {
            p.draw.fill(zone, 0xFF3A3020);
        } else if dans(zone, souris) {
            p.draw.fill(zone, 0xFF24242D);
        }
        let pose = editeur.places.contains_key(&pnj.id);
        p.draw.fill(
            [zone[0] + 3.0, zone[1] + 4.0, 4.0, 4.0],
            if pose { 0xFF4CC46A } else { 0xFF55555F },
        );
        p.texte(
            &pnj.id,
            [zone[0] + 11.0, zone[1] + 3.0],
            if choisi { OR } else { TEXTE },
        );
        p.zones.push((zone, Action::Selection(pnj.id.clone())));
    }

    let apercu = 160.0;
    let x0 = barre + 14.0;
    let droite = largeur - apercu - 14.0;
    let mut x = x0;
    for (numero, nom) in ONGLETS.iter().enumerate() {
        let w = p.draw.text_width(nom) + 14.0;
        let zone = [x, 8.0, w, 18.0];
        let actif = editeur.onglet == numero;
        if actif {
            p.draw.fill(zone, 0xFF22222B);
            p.draw
                .fill([zone[0], zone[1] + zone[3] - 2.0, zone[2], 2.0], OR);
        } else if dans(zone, souris) {
            p.draw.fill(zone, 0xFF1C1C24);
        }
        p.texte(
            nom,
            [zone[0] + 7.0, zone[1] + 5.0],
            if actif { OR } else { DOUX },
        );
        p.zones.push((zone, Action::Onglet(numero)));
        x += w + 2.0;
    }
    p.draw.fill([x0, 27.0, droite - x0, 1.0], BORD);

    let Some(brouillon) = editeur.brouillon.clone() else {
        p.texte(
            "Choisis un PNJ à gauche, ou crée-en un nouveau.",
            [x0, 44.0],
            DOUX,
        );
        bas(&mut p, &editeur, largeur, hauteur, x0, false);
        editeur.zones = p.zones;
        return;
    };

    let etiquette = x0;
    let valeur = x0 + 96.0;
    let large = (droite - valeur).clamp(80.0, 240.0);
    let mut y = 42.0;
    let mut listes: Vec<([f32; 4], Champ)> = Vec::new();
    let focus = editeur.focus;
    let ligne_texte = |p: &mut Pinceau<Action>,
                       y: &mut f32,
                       libelle: &str,
                       champ: Champ,
                       contenu: &str,
                       exemple: &str| {
        p.texte(libelle, [etiquette, *y + 4.0], DOUX);
        p.champ(
            [valeur, *y, large, 16.0],
            contenu,
            focus == Some(champ),
            exemple,
            Action::Focus(champ),
            image,
        );
        *y += 24.0;
    };
    match editeur.onglet {
        0 => {
            p.texte("Identifiant", [etiquette, y + 4.0], DOUX);
            p.texte(&brouillon.id, [valeur + 4.0, y + 4.0], OR);
            y += 24.0;
            ligne_texte(
                &mut p,
                &mut y,
                "Nom",
                Champ::Nom,
                &brouillon.nom,
                "Forgeron",
            );
            ligne_texte(
                &mut p,
                &mut y,
                "Titre",
                Champ::Titre,
                &brouillon.titre,
                "Forgeron de Valdheim",
            );
            p.texte(
                "Le titre s'affiche sous le nom. Vide = aucun.",
                [etiquette, y + 4.0],
                0xFF60606B,
            );
        }
        1 => {
            for (libelle, champ) in [
                ("Skin", Champ::Skin),
                ("Modèle", Champ::Modele),
                ("Pose", Champ::Pose),
            ] {
                p.texte(libelle, [etiquette, y + 4.0], DOUX);
                let zone = [valeur, y, large, 16.0];
                let actuelle = valeur_liste(&brouillon, champ).to_string();
                let affichee = options(&editeur, champ)
                    .into_iter()
                    .find(|(v, _)| *v == actuelle)
                    .map_or(actuelle.clone(), |(_, l)| l);
                p.cadre(
                    zone,
                    0xFF0B0B10,
                    if editeur.liste == Some(champ) {
                        OR
                    } else {
                        BORD
                    },
                );
                p.texte(&affichee, [zone[0] + 4.0, zone[1] + 4.0], TEXTE);
                p.texte("v", [zone[0] + zone[2] - 10.0, zone[1] + 4.0], DOUX);
                p.zones.push((zone, Action::Liste(champ)));
                listes.push((zone, champ));
                y += 24.0;
            }
            ligne_texte(
                &mut p,
                &mut y,
                "Skin du site",
                Champ::SkinUrl,
                &brouillon.skin_url,
                "forgeron",
            );
            p.texte(
                "Nom du fichier sur hystoria.fr/skins, sans .png. Remplace le skin du dossier.",
                [etiquette, y + 4.0],
                0xFF60606B,
            );
            y += 14.0;
            y += 20.0;
            let zone = [etiquette, y, 14.0, 14.0];
            p.cadre(zone, if brouillon.regarde { OR } else { 0xFF0B0B10 }, BORD);
            p.zones.push((zone, Action::Regarde));
            p.texte(
                "Regarde les joueurs (sinon il garde le regard fixe)",
                [etiquette + 20.0, y + 3.0],
                TEXTE,
            );
        }
        2 => {
            let vie = editeur.vie.clone();
            ligne_texte(&mut p, &mut y, "Points de vie", Champ::Vie, &vie, "20");
            p.texte("Invulnérable", [etiquette, y + 4.0], DOUX);
            let zone = [valeur, y + 1.0, 14.0, 14.0];
            p.cadre(
                zone,
                if brouillon.invulnerable {
                    OR
                } else {
                    0xFF0B0B10
                },
                BORD,
            );
            p.zones.push((zone, Action::Invulnerable));
            y += 24.0;
            p.texte(
                "Un PNJ vulnérable qui meurt revient tout seul à sa place.",
                [etiquette, y + 4.0],
                0xFF60606B,
            );
        }
        3 => {
            let e = brouillon.equipement.clone();
            for (libelle, champ, contenu) in [
                ("Main droite", Champ::Main, e.main),
                ("Main gauche", Champ::Secondaire, e.secondaire),
                ("Tête", Champ::Tete, e.tete),
                ("Torse", Champ::Torse, e.torse),
                ("Jambes", Champ::Jambes, e.jambes),
                ("Pieds", Champ::Pieds, e.pieds),
            ] {
                p.texte(libelle, [etiquette, y + 4.0], DOUX);
                p.champ(
                    [valeur, y, large - 22.0, 16.0],
                    &contenu,
                    focus == Some(champ),
                    "minecraft:iron_sword",
                    Action::Focus(champ),
                    image,
                );
                p.bouton(
                    [valeur + large - 18.0, y + 1.0, 18.0, 14.0],
                    "...",
                    0xFF24324A,
                    Action::Parcourir(champ),
                );
                y += 24.0;
            }
            p.texte("Identifiant d'objet. Vide = rien. Un identifiant faux empêche le PNJ d'apparaître.", [etiquette, y + 4.0], 0xFF60606B);
        }
        4 => {
            let ecoule = editeur
                .heure_recue
                .map_or(0, |recue| (recue.elapsed().as_secs() / 50) as u32);
            let heure = (editeur.heure + ecoule) % 24;
            let actif = habitants::horaire_actif(&brouillon.routine, heure);
            p.texte(
                &format!("Il est {heure:02}h dans le jeu."),
                [etiquette, y],
                OR,
            );
            y += 12.0;
            p.texte(
                "Le PNJ se rend à chaque position à l'heure indiquée.",
                [etiquette, y],
                0xFF60606B,
            );
            y += 16.0;
            for (rang, horaire) in brouillon.routine.iter().enumerate() {
                let (fond, bord) = if actif == Some(rang) {
                    (0xFF2A2516, OR)
                } else {
                    (0xFF15151B, BORD)
                };
                p.cadre([etiquette, y, droite - etiquette, 18.0], fond, bord);
                if actif == Some(rang) {
                    p.texte("en cours", [droite - 70.0, y + 5.0], OR);
                }
                p.bouton(
                    [etiquette + 4.0, y + 2.0, 14.0, 14.0],
                    "-",
                    0xFF2A2A33,
                    Action::HeureMoins(rang),
                );
                p.texte(
                    &format!("{:02}h", horaire.heure),
                    [etiquette + 24.0, y + 5.0],
                    OR,
                );
                p.bouton(
                    [etiquette + 46.0, y + 2.0, 14.0, 14.0],
                    "+",
                    0xFF2A2A33,
                    Action::HeurePlus(rang),
                );
                p.texte(
                    &format!("{:.0}  {:.0}  {:.0}", horaire.x, horaire.y, horaire.z),
                    [etiquette + 70.0, y + 5.0],
                    TEXTE,
                );
                let xa = etiquette + 190.0;
                p.bouton(
                    [xa, y + 2.0, 14.0, 14.0],
                    "<",
                    0xFF2A2A33,
                    Action::AngleHoraire(rang, -15.0),
                );
                p.texte(
                    &format!("{:.0}°", horaire.angle.rem_euclid(360.0)),
                    [xa + 18.0, y + 5.0],
                    OR,
                );
                p.bouton(
                    [xa + 46.0, y + 2.0, 14.0, 14.0],
                    ">",
                    0xFF2A2A33,
                    Action::AngleHoraire(rang, 15.0),
                );
                p.bouton(
                    [droite - 20.0, y + 2.0, 14.0, 14.0],
                    "x",
                    0xFF4A2424,
                    Action::RetirerHoraire(rang),
                );
                y += 21.0;
            }
            p.bouton(
                [etiquette, y + 4.0, 150.0, 18.0],
                "+ Ajouter ma position",
                0xFF24452B,
                Action::AjouterHoraire,
            );
            y += 28.0;
            let zone = [etiquette, y, 14.0, 14.0];
            p.cadre(zone, if brouillon.ronde { OR } else { 0xFF0B0B10 }, BORD);
            p.zones.push((zone, Action::Ronde));
            p.texte(
                "Ronde : parcourt les positions en boucle, sans tenir compte des heures",
                [etiquette + 20.0, y + 3.0],
                TEXTE,
            );
        }
        5 => {
            let champ = Champ::Conversation;
            p.texte("Conversation", [etiquette, y + 4.0], DOUX);
            let zone = [valeur, y, large, 16.0];
            let affichee = if brouillon.conversation.is_empty() {
                "(aucune)".to_string()
            } else {
                brouillon.conversation.clone()
            };
            p.cadre(
                zone,
                0xFF0B0B10,
                if editeur.liste == Some(champ) {
                    OR
                } else {
                    BORD
                },
            );
            p.texte(&affichee, [zone[0] + 4.0, zone[1] + 4.0], TEXTE);
            p.texte("v", [zone[0] + zone[2] - 10.0, zone[1] + 4.0], DOUX);
            p.zones.push((zone, Action::Liste(champ)));
            listes.push((zone, champ));
            y += 26.0;
            p.bouton(
                [etiquette, y, 160.0, 18.0],
                "Éditer la conversation",
                0xFF24324A,
                Action::EditerConversation,
            );
        }
        6 => {
            p.texte("Vend : le joueur paie « Prix » et reçoit l'objet. Achète : le joueur donne l'objet et reçoit « Prix ».", [etiquette, y], 0xFF60606B);
            y += 12.0;
            p.texte("Sans conversation, la boutique s'ouvre au clic. Sinon, coche « Ouvre la boutique » sur un choix.", [etiquette, y], 0xFF60606B);
            y += 16.0;
            let largeur_ligne = droite - etiquette;
            for (rang, offre) in brouillon.boutique.iter().enumerate() {
                p.cadre([etiquette, y, largeur_ligne, 42.0], 0xFF15151B, BORD);
                let (sens, teinte) = if offre.rachat {
                    ("Achète", 0xFF24324A)
                } else {
                    ("Vend", 0xFF24452B)
                };
                p.bouton(
                    [etiquette + 2.0, y + 3.0, 36.0, 14.0],
                    sens,
                    teinte,
                    Action::SensOffre(rang),
                );
                let large_objet = (largeur_ligne - 214.0).max(80.0);
                p.champ(
                    [etiquette + 40.0, y + 2.0, large_objet - 22.0, 16.0],
                    &offre.objet,
                    focus == Some(Champ::OffreObjet(rang)),
                    "minecraft:bread",
                    Action::Focus(Champ::OffreObjet(rang)),
                    image,
                );
                p.bouton(
                    [etiquette + 40.0 + large_objet - 18.0, y + 3.0, 18.0, 14.0],
                    "...",
                    0xFF24324A,
                    Action::Parcourir(Champ::OffreObjet(rang)),
                );
                let xn = etiquette + 44.0 + large_objet;
                p.bouton(
                    [xn, y + 3.0, 14.0, 14.0],
                    "-",
                    0xFF2A2A33,
                    Action::NombreOffre(rang, -1),
                );
                p.texte(&format!("x{}", offre.nombre), [xn + 18.0, y + 6.0], OR);
                p.bouton(
                    [xn + 42.0, y + 3.0, 14.0, 14.0],
                    "+",
                    0xFF2A2A33,
                    Action::NombreOffre(rang, 1),
                );
                p.bouton(
                    [xn + 58.0, y + 3.0, 22.0, 14.0],
                    "+10",
                    0xFF2A2A33,
                    Action::NombreOffre(rang, 10),
                );
                p.bouton(
                    [largeur_ligne + etiquette - 18.0, y + 3.0, 14.0, 14.0],
                    "x",
                    0xFF4A2424,
                    Action::RetirerOffre(rang),
                );
                p.bouton(
                    [largeur_ligne + etiquette - 36.0, y + 3.0, 14.0, 14.0],
                    "v",
                    0xFF2A2A33,
                    Action::DeplacerOffre(rang, false),
                );
                p.bouton(
                    [largeur_ligne + etiquette - 54.0, y + 3.0, 14.0, 14.0],
                    "^",
                    0xFF2A2A33,
                    Action::DeplacerOffre(rang, true),
                );
                let y2 = y + 22.0;
                p.texte("Prix", [etiquette + 4.0, y2 + 4.0], DOUX);
                p.champ(
                    [etiquette + 40.0, y2, large_objet - 22.0, 16.0],
                    &offre.prix_objet,
                    focus == Some(Champ::OffrePrixObjet(rang)),
                    "minecraft:emerald",
                    Action::Focus(Champ::OffrePrixObjet(rang)),
                    image,
                );
                p.bouton(
                    [etiquette + 40.0 + large_objet - 18.0, y2 + 1.0, 18.0, 14.0],
                    "...",
                    0xFF24324A,
                    Action::Parcourir(Champ::OffrePrixObjet(rang)),
                );
                p.bouton(
                    [xn, y2 + 1.0, 14.0, 14.0],
                    "-",
                    0xFF2A2A33,
                    Action::PrixOffre(rang, -1),
                );
                p.texte(&format!("x{}", offre.prix), [xn + 18.0, y2 + 4.0], OR);
                p.bouton(
                    [xn + 42.0, y2 + 1.0, 14.0, 14.0],
                    "+",
                    0xFF2A2A33,
                    Action::PrixOffre(rang, 1),
                );
                p.bouton(
                    [xn + 58.0, y2 + 1.0, 22.0, 14.0],
                    "+10",
                    0xFF2A2A33,
                    Action::PrixOffre(rang, 10),
                );
                p.champ(
                    [
                        xn + 84.0,
                        y2,
                        (largeur_ligne + etiquette - xn - 88.0).max(40.0),
                        16.0,
                    ],
                    &offre.libelle,
                    focus == Some(Champ::OffreLibelle(rang)),
                    "Nom affiché",
                    Action::Focus(Champ::OffreLibelle(rang)),
                    image,
                );
                y += 46.0;
            }
            p.bouton(
                [etiquette, y + 2.0, 110.0, 18.0],
                "+ Ajouter une offre",
                0xFF24452B,
                Action::AjouterOffre,
            );
        }
        _ => {
            let texte = match editeur.places.get(&brouillon.id) {
                Some(place) => format!(
                    "Posé : {}  {:.0} {:.0} {:.0}",
                    place.dimension, place.x, place.y, place.z
                ),
                None => "Pas encore posé dans le monde.".to_string(),
            };
            p.texte(&texte, [etiquette, y + 4.0], TEXTE);
            y += 22.0;
            if let Some(place) = editeur.places.get(&brouillon.id) {
                p.texte("Orientation", [etiquette, y + 4.0], DOUX);
                let mut x = etiquette + 70.0;
                for ecart in [-45.0, -15.0] {
                    p.bouton(
                        [x, y, 30.0, 16.0],
                        &format!("{ecart:.0}"),
                        0xFF2A2A33,
                        Action::Pivoter(ecart),
                    );
                    x += 34.0;
                }
                p.texte(
                    &format!("{:.0}°", place.angle.rem_euclid(360.0)),
                    [x + 4.0, y + 4.0],
                    OR,
                );
                x += 40.0;
                for ecart in [15.0, 45.0] {
                    p.bouton(
                        [x, y, 30.0, 16.0],
                        &format!("+{ecart:.0}"),
                        0xFF2A2A33,
                        Action::Pivoter(ecart),
                    );
                    x += 34.0;
                }
                y += 24.0;
            }
            p.bouton(
                [etiquette, y, 120.0, 18.0],
                "Poser ici",
                0xFF24452B,
                Action::Poser,
            );
            p.bouton(
                [etiquette + 126.0, y, 120.0, 18.0],
                "Me téléporter",
                0xFF24324A,
                Action::Teleporter,
            );
            p.bouton(
                [etiquette + 252.0, y, 120.0, 18.0],
                "Retirer du monde",
                0xFF4A2424,
                Action::Retirer,
            );
            y += 26.0;
            p.texte(
                "Poser utilise la version enregistrée du PNJ.",
                [etiquette, y],
                0xFF60606B,
            );
        }
    }

    let cadre = [largeur - apercu - 4.0, 34.0, apercu, hauteur - 76.0];
    p.cadre(cadre, PANNEAU, BORD);
    p.texte("Aperçu", [cadre[0] + 6.0, cadre[1] + 6.0], DOUX);
    if let Ok((Tag::Compound(donnees), _)) =
        sunrise_core::nbt::parse_snbt(&habitants::nbt(&brouillon, false))
    {
        let vue = GuiEntityView::new(
            [
                cadre[0] + 4.0,
                cadre[1] + 18.0,
                cadre[0] + cadre[2] - 4.0,
                cadre[1] + cadre[3] - 4.0,
            ],
            (cadre[3] - 30.0) / 2.6,
            0.0625,
            GuiEntityLook::Turned {
                yaw: editeur.rotation,
                pitch: 0.0,
            },
        );
        crate::corps::apercu(host, &brouillon);
        let _ = p
            .draw
            .entity(&GuiEntity::with_data(habitants::TYPE_VIVANT, donnees), vue);
    }

    bas(&mut p, &editeur, largeur, hauteur, x0, true);

    if let Some(champ) = editeur.liste
        && let Some((zone, _)) = listes.iter().find(|(_, c)| *c == champ)
    {
        let choix = options(&editeur, champ);
        let colonnes = choix.len().div_ceil(12).clamp(1, 3);
        let hauteur_liste = choix.len().min(12) as f32 * 14.0 + 2.0;
        p.cadre(
            [
                zone[0],
                zone[1] + zone[3],
                zone[2] * colonnes as f32,
                hauteur_liste,
            ],
            0xFF0F0F15,
            OR,
        );
        for (rang, (valeur, libelle)) in choix.into_iter().take(12 * colonnes).enumerate() {
            let colonne = (rang / 12) as f32;
            let ligne = [
                zone[0] + 1.0 + colonne * zone[2],
                zone[1] + zone[3] + 1.0 + (rang % 12) as f32 * 14.0,
                zone[2] - 2.0,
                14.0,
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
            [x, y, 90.0, 20.0],
            "Enregistrer",
            0xFF2C5A35,
            Action::Enregistrer,
        );
        x += 96.0;
        p.bouton([x, y, 70.0, 20.0], "Annuler", 0xFF2A2A33, Action::Annuler);
        x += 76.0;
        let libelle = if editeur.confirmation {
            "Confirmer ?"
        } else {
            "Supprimer"
        };
        p.bouton([x, y, 80.0, 20.0], libelle, 0xFF5A2626, Action::Supprimer);
        x += 86.0;
    }
    p.bouton([x, y, 60.0, 20.0], "Fermer", 0xFF2A2A33, Action::Fermer);
    x += 70.0;
    p.texte(&editeur.message, [x, y + 6.0], OR);
}

fn agir(host: &dyn ClientHost, editeur: &mut Editeur, action: Action) {
    editeur.focus = None;
    if !matches!(action, Action::Supprimer) {
        editeur.confirmation = false;
    }
    match action {
        Action::Selection(id) => {
            editeur.selection = id;
            charger_brouillon(editeur);
        }
        Action::Onglet(numero) => editeur.onglet = numero,
        Action::Focus(champ) => editeur.focus = Some(champ),
        Action::Liste(champ) => {
            editeur.liste = if editeur.liste == Some(champ) {
                None
            } else {
                Some(champ)
            };
            return;
        }
        Action::Choisir(champ, valeur) => {
            if let Some(pnj) = editeur.brouillon.as_mut() {
                match champ {
                    Champ::Skin => pnj.skin = valeur,
                    Champ::Modele => pnj.modele = valeur,
                    Champ::Pose => pnj.pose = valeur,
                    Champ::Conversation => pnj.conversation = valeur,
                    _ => {}
                }
            }
        }
        Action::Pivoter(ecart) => demander(editeur, "pivoter", ecart.to_string()),
        Action::AngleHoraire(rang, ecart) => {
            if let Some(horaire) = editeur
                .brouillon
                .as_mut()
                .and_then(|pnj| pnj.routine.get_mut(rang))
            {
                horaire.angle = (horaire.angle + ecart).rem_euclid(360.0);
            }
        }
        Action::Regarde => {
            if let Some(pnj) = editeur.brouillon.as_mut() {
                pnj.regarde = !pnj.regarde;
            }
        }
        Action::Invulnerable => {
            if let Some(pnj) = editeur.brouillon.as_mut() {
                pnj.invulnerable = !pnj.invulnerable;
            }
        }
        Action::Creer => {
            demander(editeur, "creer", String::new());
            editeur.nouvel_id.clear();
        }
        Action::Enregistrer => {
            let Some(mut pnj) = editeur.brouillon.clone() else {
                return;
            };
            match editeur.vie.trim().replace(',', ".").parse::<f32>() {
                Ok(vie) if vie > 0.0 && vie <= 1024.0 => pnj.vie = vie,
                _ => {
                    editeur.message = "Points de vie invalides (entre 1 et 1024).".to_string();
                    return;
                }
            }
            let contenu = serde_json::to_string(&pnj).unwrap_or_default();
            demander(editeur, "enregistrer", contenu);
            editeur.message = "Enregistrement…".to_string();
        }
        Action::Annuler => {
            charger_brouillon(editeur);
            editeur.message = "Modifications annulées.".to_string();
        }
        Action::Supprimer => {
            if editeur.confirmation {
                demander(editeur, "supprimer", String::new());
                editeur.confirmation = false;
            } else {
                editeur.confirmation = true;
                editeur.message = "Clique à nouveau pour confirmer la suppression.".to_string();
            }
        }
        Action::Poser => demander(editeur, "poser", String::new()),
        Action::Teleporter => demander(editeur, "teleporter", String::new()),
        Action::Retirer => demander(editeur, "retirer", String::new()),
        Action::Fermer => A_FERMER.store(true, Ordering::Relaxed),
        Action::HeureMoins(rang) => decaler(editeur, rang, 23),
        Action::HeurePlus(rang) => decaler(editeur, rang, 1),
        Action::RetirerHoraire(rang) => {
            if let Some(pnj) = editeur.brouillon.as_mut()
                && rang < pnj.routine.len()
            {
                pnj.routine.remove(rang);
            }
        }
        Action::AjouterHoraire => {
            let Some(joueur) = host.local_player() else {
                return;
            };
            let entite = joueur.entity();
            let (Some([x, y, z]), angle) = (
                entite.position(host),
                entite.rotation(host).map_or(0.0, |rotation| rotation[0]),
            ) else {
                return;
            };
            if let Some(pnj) = editeur.brouillon.as_mut() {
                let heure = pnj
                    .routine
                    .last()
                    .map_or(8, |horaire| (horaire.heure + 4) % 24);
                pnj.routine.push(Horaire {
                    heure,
                    x,
                    y,
                    z,
                    angle: angle + 180.0,
                });
            }
        }
        Action::Ronde => {
            if let Some(pnj) = editeur.brouillon.as_mut() {
                pnj.ronde = !pnj.ronde;
            }
        }
        Action::AjouterOffre => {
            if let Some(pnj) = editeur.brouillon.as_mut() {
                pnj.boutique.push(crate::boutique::Offre::default());
            }
        }
        Action::RetirerOffre(rang) => {
            if let Some(pnj) = editeur.brouillon.as_mut()
                && rang < pnj.boutique.len()
            {
                pnj.boutique.remove(rang);
            }
        }
        Action::Parcourir(champ) => {
            editeur.attente = Some(champ);
            editeur.focus = None;
            crate::selecteur::ouvrir(crate::selecteur::Genre::Objets);
        }
        Action::DeplacerOffre(rang, monter) => {
            if let Some(pnj) = editeur.brouillon.as_mut() {
                let autre = if monter {
                    rang.checked_sub(1)
                } else {
                    Some(rang + 1).filter(|&i| i < pnj.boutique.len())
                };
                if let Some(autre) = autre
                    && rang < pnj.boutique.len()
                {
                    pnj.boutique.swap(rang, autre);
                }
            }
        }
        Action::SensOffre(rang) => {
            if let Some(offre) = editeur
                .brouillon
                .as_mut()
                .and_then(|pnj| pnj.boutique.get_mut(rang))
            {
                offre.rachat = !offre.rachat;
            }
        }
        Action::NombreOffre(rang, pas) => {
            if let Some(offre) = editeur
                .brouillon
                .as_mut()
                .and_then(|pnj| pnj.boutique.get_mut(rang))
            {
                offre.nombre = (offre.nombre as i32 + pas).clamp(1, 64) as u32;
            }
        }
        Action::PrixOffre(rang, pas) => {
            if let Some(offre) = editeur
                .brouillon
                .as_mut()
                .and_then(|pnj| pnj.boutique.get_mut(rang))
            {
                offre.prix = (offre.prix as i32 + pas).clamp(1, 64 * 36) as u32;
            }
        }
        Action::EditerConversation => {
            let nom = editeur
                .brouillon
                .as_ref()
                .map(|pnj| pnj.conversation.clone())
                .unwrap_or_default();
            crate::conversations::demander_ouverture(&nom);
        }
        Action::Rien => {}
    }
    editeur.liste = None;
}

fn decaler(editeur: &mut Editeur, rang: usize, pas: u32) {
    if let Some(horaire) = editeur
        .brouillon
        .as_mut()
        .and_then(|pnj| pnj.routine.get_mut(rang))
    {
        horaire.heure = (horaire.heure + pas) % 24;
    }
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
    if event.screen.mouse[0] < 150.0 {
        if event.scroll[1] > 0.0 {
            editeur.defilement = editeur.defilement.saturating_sub(2);
        } else if event.scroll[1] < 0.0 {
            editeur.defilement += 2;
        }
    }
    Flow::Cancel
}

pub fn touche(host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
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
        }
        "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.tab" => {
            editeur.focus = None
        }
        "key.keyboard.v" if event.modifiers & 2 != 0 => {
            let colle = host.clipboard_text().unwrap_or_default();
            let max = limite(champ);
            if let Some(texte) = texte_de(&mut editeur, champ) {
                for c in colle.chars().filter(|c| !c.is_control()) {
                    if texte.chars().count() >= max {
                        break;
                    }
                    texte.push(c);
                }
            }
        }
        _ => {}
    }
    Flow::Cancel
}

fn limite(champ: Champ) -> usize {
    if champ == Champ::SkinUrl { 200 } else { 64 }
}

pub fn caractere(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    let mut editeur = EDITEUR.lock().unwrap();
    let Some(champ) = editeur.focus else {
        return Flow::Cancel;
    };
    if event.c.is_control() {
        return Flow::Cancel;
    }
    let max = limite(champ);
    if let Some(texte) = texte_de(&mut editeur, champ)
        && texte.chars().count() < max
    {
        texte.push(event.c);
    }
    Flow::Cancel
}
