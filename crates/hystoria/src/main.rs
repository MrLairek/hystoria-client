#![allow(unused_imports, dead_code)]
use crate::stockage::{ConfigPath, Fichiers};
use mod_api::__private::native::BuiltMod;
use mod_api::{
    AnimalTameEvent, BabyEntitySpawnEvent, ClientHost, ClientTickPostEvent, Command,
    CommandArgumentValue, CommandInvocation, CommandSource, EntityInteractSpecificEvent,
    EntityJoinLevelEvent, EntityPlaceEvent, Flow, GuiEntity, GuiEntityLook, GuiEntityView,
    GuiLayerPreEvent, Hooks, HostSide, HumanoidPart, IPayloadContext,
    InteractionKeyMappingTriggeredEvent, ItemCraftedEvent, ItemFishedEvent, ItemSmeltedEvent,
    LivingDeathEvent, LivingEntityUseItemFinishEvent, ModEntry, PayloadId,
    PlayerDestroyedBlockEvent, PlayerLoggedInEvent, PlayerLoggedOutEvent, PlayerRef,
    RegisterCommandsEvent, RegisterEntityRenderersEvent, Registrar, RegistrationContext,
    RenderArmEvent, RenderGuiPostEvent, RenderLivingPostEvent, RenderNameTagCanRenderEvent,
    RenderNameTagDoRenderEvent, RenderPlayerPostEvent, RenderPlayerPreEvent,
    ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, ServerChatEvent, ServerHost,
    ServerStoppingEvent, ServerTickEvent, ServerTickPhase, Side, Text, ToClient, ToServer,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock, RwLock};
use std::time::Instant;

mod allure;
mod atelier;
mod bijoux;
mod biomes;
mod blason;
mod boutique;
mod breche;
mod carte;
mod charte;
mod choix_piece;
mod clans;
mod coffre;
mod conversations;
mod corps;
mod coup_d_oeil;
mod decors;
mod editeur;
mod editeur_quetes;
mod energie;
mod escalade;
mod etabli;
mod fenetre;
mod fiche;
mod forge;
mod gouffre;
mod habitants;
mod hud;
mod journal;
mod logique;
mod marqueurs;
mod metiers;
mod morts;
mod parure;
mod personnage;
mod phare;
mod ramassage;
mod ramper;
mod reglages;
mod regles;
mod rencontre;
mod resume;
mod royaumes;
mod selecteur;
mod stockage;
mod succes;
mod theme;
mod villageois;
mod voix;
mod volcan_carte;

const BUILT: &[BuiltMod] = &[
    BuiltMod {
        id: "hystoria",
        version: "0.1.0",
        side: Side::Both,
    },
    BuiltMod {
        id: "farmersdelight",
        version: "0.5.1",
        side: Side::Both,
    },
    BuiltMod {
        id: "curios",
        version: "0.1.2",
        side: Side::Both,
    },
    BuiltMod {
        id: "voice_chat",
        version: "1.0.3",
        side: Side::Client,
    },
];

const ID_MOD: &str = "hystoria";
const SKINS: &[&str] = include!(concat!(env!("OUT_DIR"), "/skins.rs"));

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Pnj {
    id: String,
    nom: String,
    titre: String,
    skin: String,
    skin_url: String,
    modele: String,
    pose: String,
    conversation: String,
    vie: f32,
    invulnerable: bool,
    equipement: Equipement,
    routine: Vec<Horaire>,
    regarde: bool,
    ronde: bool,
    boutique: Vec<boutique::Offre>,
}

impl Default for Pnj {
    fn default() -> Self {
        Pnj {
            id: String::new(),
            nom: "Nouveau PNJ".to_string(),
            titre: String::new(),
            skin: SKINS
                .first()
                .map_or_else(String::new, |skin| skin.to_string()),
            skin_url: String::new(),
            modele: "large".to_string(),
            pose: "debout".to_string(),
            conversation: String::new(),
            vie: 20.0,
            invulnerable: true,
            equipement: Equipement::default(),
            routine: Vec::new(),
            regarde: true,
            ronde: false,
            boutique: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Equipement {
    main: String,
    secondaire: String,
    tete: String,
    torse: String,
    jambes: String,
    pieds: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Horaire {
    heure: u32,
    x: f64,
    y: f64,
    z: f64,
    angle: f32,
}

#[derive(Serialize, Deserialize, Clone)]
struct Conversation {
    depart: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    departs: Vec<Depart>,
    etapes: HashMap<String, Etape>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Depart {
    #[serde(default)]
    conditions: Vec<String>,
    etape: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct Etape {
    #[serde(skip_serializing_if = "Option::is_none")]
    titre: Option<String>,
    #[serde(default)]
    texte: Vec<String>,
    #[serde(default)]
    choix: Vec<Choix>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Choix {
    texte: String,
    #[serde(default = "blanc")]
    couleur: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    conditions: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    commandes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    marqueurs_ajouter: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    marqueurs_retirer: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    suite: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    demarrer_quete: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rendre_quete: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    visible_si_verrouille: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_verrouille: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    ouvrir_boutique: bool,
}

impl Default for Choix {
    fn default() -> Self {
        Choix {
            texte: "...".to_string(),
            couleur: blanc(),
            conditions: Vec::new(),
            commandes: Vec::new(),
            marqueurs_ajouter: Vec::new(),
            marqueurs_retirer: Vec::new(),
            suite: None,
            demarrer_quete: None,
            rendre_quete: None,
            visible_si_verrouille: false,
            message_verrouille: None,
            ouvrir_boutique: false,
        }
    }
}

fn blanc() -> String {
    "white".to_string()
}























#[derive(mod_api::Wire, Clone)]
struct DialogueVersClient {
    pnj: String,
    etape: String,
    titre: String,
    lignes: Vec<String>,
    choix: Vec<String>,
    couleurs: Vec<String>,
    verrous: Vec<String>,
    numeros: Vec<i32>,
    quetes: Vec<i32>,
    sous_titre: String,
    entite: i32,
}

#[derive(mod_api::Wire, Clone)]
struct ChoixVersServeur {
    pnj: String,
    etape: String,
    numero: i32,
}

static VERS_CLIENT: OnceLock<ToClient<DialogueVersClient>> = OnceLock::new();
static VERS_SERVEUR: OnceLock<ToServer<ChoixVersServeur>> = OnceLock::new();
struct EtatClient {
    dialogue: Option<DialogueVersClient>,
    historique: Vec<(bool, String)>,
    nouveau: usize,
    debut: Option<Instant>,
    defilement: usize,
    taille: Option<f32>,
    zones_choix: Vec<[f32; 4]>,
    zones_taille: [[f32; 4]; 2],
    zone_fermer: [f32; 4],
    choix_a_envoyer: Option<ChoixVersServeur>,
}

static ETAT: Mutex<EtatClient> = Mutex::new(EtatClient {
    dialogue: None,
    historique: Vec::new(),
    nouveau: 0,
    debut: None,
    defilement: 0,
    taille: None,
    zones_choix: Vec::new(),
    zones_taille: [[0.0; 4]; 2],
    zone_fermer: [0.0; 4],
    choix_a_envoyer: None,
});
static A_OUVRIR: AtomicBool = AtomicBool::new(false);
static A_FERMER: AtomicBool = AtomicBool::new(false);
const LETTRES_PAR_SECONDE: f32 = 45.0;
const FICHIER_REGLAGES: &str = "dialogue.txt";



fn recevoir_choix(_: ChoixVersServeur, _: &mut dyn IPayloadContext) -> Result<(), String> {
    Ok(())
}

fn recevoir_dialogue(
    mut valeur: DialogueVersClient,
    _: &mut dyn IPayloadContext,
) -> Result<(), String> {
    let fermer = valeur.lignes.is_empty();
    let mut etat = ETAT.lock().unwrap();
    let meme_pnj = etat
        .dialogue
        .as_ref()
        .is_some_and(|actuel| actuel.pnj == valeur.pnj);
    if valeur.entite < 0
        && meme_pnj
        && let Some(actuel) = etat.dialogue.as_ref()
    {
        valeur.entite = actuel.entite;
    }
    if fermer || !meme_pnj {
        etat.historique.clear();
    }
    etat.defilement = 0;
    if fermer {
        etat.dialogue = None;
        A_FERMER.store(true, Ordering::Relaxed);
    } else {
        etat.nouveau = etat.historique.len();
        etat.historique
            .extend(valeur.lignes.iter().map(|ligne| (true, ligne.clone())));
        etat.debut = Some(Instant::now());
        etat.dialogue = Some(valeur);
        A_OUVRIR.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn lettres_visibles(etat: &mut EtatClient) -> Option<usize> {
    let debut = etat.debut?;
    let total: usize = etat.historique[etat.nouveau..]
        .iter()
        .map(|(_, texte)| texte.chars().count())
        .sum();
    let visibles = (debut.elapsed().as_secs_f32() * LETTRES_PAR_SECONDE) as usize;
    if visibles >= total {
        etat.debut = None;
        return None;
    }
    Some(visibles)
}

fn choisir(etat: &mut EtatClient, numero: usize) {
    let Some(dialogue) = etat.dialogue.as_ref() else {
        return;
    };
    let Some(texte) = dialogue.choix.get(numero).cloned() else {
        return;
    };
    if dialogue
        .verrous
        .get(numero)
        .is_some_and(|verrou| !verrou.is_empty())
    {
        return;
    }
    let Some(original) = dialogue.numeros.get(numero) else {
        return;
    };
    let envoi = ChoixVersServeur {
        pnj: dialogue.pnj.clone(),
        etape: dialogue.etape.clone(),
        numero: *original,
    };
    etat.historique.push((false, texte));
    etat.defilement = 0;
    etat.choix_a_envoyer = Some(envoi);
}

fn charger_taille(host: &dyn ClientHost) -> f32 {
    ConfigPath::new(FICHIER_REGLAGES)
        .ok()
        .and_then(|chemin| host.data_files().read(&chemin).ok())
        .and_then(|octets| String::from_utf8(octets).ok())
        .and_then(|texte| texte.trim().parse::<f32>().ok())
        .unwrap_or(1.0)
        .clamp(0.75, 2.0)
}

fn sauver_taille(host: &dyn ClientHost, taille: f32) {
    if let Ok(chemin) = ConfigPath::new(FICHIER_REGLAGES) {
        let _ = host
            .data_files()
            .write(&chemin, taille.to_string().as_bytes());
    }
}

fn dans(zone: [f32; 4], point: [f32; 2]) -> bool {
    point[0] >= zone[0]
        && point[0] <= zone[0] + zone[2]
        && point[1] >= zone[1]
        && point[1] <= zone[1] + zone[3]
}

fn couleur_sombre(nom: &str) -> u32 {
    match nom {
        "dark_red" | "red" => 0xFFE2552C,
        "gold" | "yellow" => theme::OR_CLAIR,
        "green" | "dark_green" => theme::VERT,
        "blue" | "dark_blue" | "aqua" | "dark_aqua" => 0xFF7AB0E0,
        "light_purple" | "dark_purple" => 0xFFB08AE8,
        "gray" | "dark_gray" => theme::DOUX,
        _ => theme::TEXTE,
    }
}

fn couleur(nom: &str) -> u32 {
    match nom {
        "black" => 0xFF000000,
        "dark_blue" => 0xFF0000AA,
        "dark_green" => 0xFF00AA00,
        "dark_aqua" => 0xFF00AAAA,
        "dark_red" => 0xFFAA0000,
        "dark_purple" => 0xFFAA00AA,
        "gold" => 0xFFFFAA00,
        "gray" => 0xFFAAAAAA,
        "dark_gray" => 0xFF555555,
        "blue" => 0xFF5555FF,
        "green" => 0xFF55FF55,
        "aqua" => 0xFF55FFFF,
        "red" => 0xFFFF5555,
        "light_purple" => 0xFFFF55FF,
        "yellow" => 0xFFFFFF55,
        _ => 0xFFFFFFFF,
    }
}

fn couper(draw: &dyn mod_api::DrawContext, texte: &str, largeur: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut courante = String::new();
    for mot in texte.split_whitespace() {
        let essai = if courante.is_empty() {
            mot.to_string()
        } else {
            format!("{courante} {mot}")
        };
        if draw.text_width(&essai) > largeur && !courante.is_empty() {
            lignes.push(std::mem::replace(&mut courante, mot.to_string()));
        } else {
            courante = essai;
        }
    }
    if !courante.is_empty() {
        lignes.push(courante);
    }
    lignes
}

pub fn decouper(texte: &str) -> Vec<String> {
    let mut morceaux = Vec::new();
    let mut courant = String::new();
    for c in texte.chars() {
        if courant.len() + c.len_utf8() > 4000 {
            morceaux.push(std::mem::take(&mut courant));
        }
        courant.push(c);
    }
    morceaux.push(courant);
    morceaux
}

pub fn recoller(morceaux: &[String]) -> String {
    morceaux.concat()
}

#[derive(Default)]
struct Hystoria;

#[mod_api::sunrise_mod]
impl Hooks for Hystoria {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        biomes::declarer(r);
        decors::enregistrer(r);
        if let Err(e) = r.declare_entity_attributes("pnj", "minecraft:wandering_trader", Vec::new())
        {
            log::error!("Hystoria: attributs du PNJ refusés : {e:?}");
        }
        let mut paquets = r.payload_handlers();
        let mut vue = paquets.registrar("1");
        voix::enregistrer(&mut vue);
        let vers_client = vue.play_to_client_typed::<DialogueVersClient>(
            PayloadId("hystoria:dialogue".into()),
            recevoir_dialogue,
        );
        let vers_serveur = vue.play_to_server_typed::<ChoixVersServeur>(
            PayloadId("hystoria:choix".into()),
            recevoir_choix,
        );
        let _ = VERS_CLIENT.set(vers_client);
        let _ = VERS_SERVEUR.set(vers_serveur);
        let etat_editeur = vue.play_to_client_typed::<editeur::EtatEditeur>(
            PayloadId("hystoria:editeur_etat".into()),
            editeur::recevoir_etat,
        );
        let demande_editeur = vue.play_to_server_typed::<editeur::DemandeEditeur>(
            PayloadId("hystoria:editeur_demande".into()),
            editeur::recevoir_demande,
        );
        let _ = editeur::VERS_CLIENT.set(etat_editeur);
        let _ = editeur::VERS_SERVEUR.set(demande_editeur);
        let etat_conversations = vue.play_to_client_typed::<conversations::EtatConversations>(
            PayloadId("hystoria:conversations_etat".into()),
            conversations::recevoir_etat,
        );
        let demande_conversation = vue.play_to_server_typed::<conversations::DemandeConversation>(
            PayloadId("hystoria:conversations_demande".into()),
            conversations::recevoir_demande,
        );
        let _ = conversations::VERS_CLIENT.set(etat_conversations);
        let _ = conversations::VERS_SERVEUR.set(demande_conversation);
        let etat_quetes = vue.play_to_client_typed::<editeur_quetes::EtatQuetes>(
            PayloadId("hystoria:quetes_etat".into()),
            editeur_quetes::recevoir_etat,
        );
        let demande_quete = vue.play_to_server_typed::<editeur_quetes::DemandeQuete>(
            PayloadId("hystoria:quetes_demande".into()),
            editeur_quetes::recevoir_demande,
        );
        let _ = editeur_quetes::VERS_CLIENT.set(etat_quetes);
        let _ = editeur_quetes::VERS_SERVEUR.set(demande_quete);
        let contenu_journal = vue.play_to_client_typed::<journal::ContenuJournal>(
            PayloadId("hystoria:journal_contenu".into()),
            journal::recevoir_contenu,
        );
        let demande_journal = vue.play_to_server_typed::<journal::DemandeJournal>(
            PayloadId("hystoria:journal_demande".into()),
            journal::recevoir_demande,
        );
        let _ = journal::VERS_CLIENT.set(contenu_journal);
        let _ = journal::VERS_SERVEUR.set(demande_journal);
        let contenu_fiche = vue.play_to_client_typed::<fiche::ContenuFiche>(
            PayloadId("hystoria:fiche_contenu".into()),
            fiche::recevoir_contenu,
        );
        let demande_fiche = vue.play_to_server_typed::<fiche::DemandeFiche>(
            PayloadId("hystoria:fiche_demande".into()),
            fiche::recevoir_demande,
        );
        let _ = fiche::VERS_CLIENT.set(contenu_fiche);
        let _ = fiche::VERS_SERVEUR.set(demande_fiche);
        let gain_metier = vue.play_to_client_typed::<metiers::GainVersClient>(
            PayloadId("hystoria:metier_gain".into()),
            metiers::recevoir,
        );
        let _ = metiers::VERS_CLIENT.set(gain_metier);
        let ramasse = vue.play_to_client_typed::<ramassage::Ramasse>(
            PayloadId("hystoria:ramasse".into()),
            ramassage::recevoir,
        );
        let _ = ramassage::VERS_CLIENT.set(ramasse);
        let contenu_boutique = vue.play_to_client_typed::<boutique::ContenuBoutique>(
            PayloadId("hystoria:boutique_contenu".into()),
            boutique::recevoir_contenu,
        );
        let achat_boutique = vue.play_to_server_typed::<boutique::AchatBoutique>(
            PayloadId("hystoria:boutique_achat".into()),
            boutique::recevoir_achat,
        );
        let _ = boutique::VERS_CLIENT.set(contenu_boutique);
        let apparences = vue.play_to_client_typed::<corps::ApparencesVersClient>(
            PayloadId("hystoria:apparences".into()),
            corps::recevoir,
        );
        let _ = corps::VERS_CLIENT.set(apparences);
        let marques = vue.play_to_client_typed::<marqueurs::MarqueursVersClient>(
            PayloadId("hystoria:marqueurs".into()),
            marqueurs::recevoir,
        );
        let _ = marqueurs::VERS_CLIENT.set(marques);
        let creation = vue.play_to_client_typed::<personnage::OuvrirCreation>(
            PayloadId("hystoria:creation".into()),
            personnage::recevoir_ouverture,
        );
        let fiche = vue.play_to_server_typed::<personnage::FicheVersServeur>(
            PayloadId("hystoria:fiche".into()),
            personnage::recevoir_fiche,
        );
        let noms = vue.play_to_client_typed::<personnage::NomsVersClient>(
            PayloadId("hystoria:noms".into()),
            personnage::recevoir_noms,
        );
        let _ = personnage::VERS_CLIENT.set(creation);
        let _ = personnage::VERS_SERVEUR.set(fiche);
        let _ = personnage::NOMS_VERS_CLIENT.set(noms);
        let rencontre_client = vue.play_to_client_typed::<rencontre::OuvrirRencontre>(
            PayloadId("hystoria:rencontre".into()),
            rencontre::recevoir_ouverture,
        );
        let rencontre_serveur = vue.play_to_server_typed::<rencontre::ActionRencontre>(
            PayloadId("hystoria:rencontre_action".into()),
            rencontre::recevoir_action,
        );
        let observation = vue.play_to_client_typed::<rencontre::Observation>(
            PayloadId("hystoria:observation".into()),
            rencontre::recevoir_observation,
        );
        let _ = rencontre::VERS_CLIENT.set(rencontre_client);
        let _ = rencontre::VERS_SERVEUR.set(rencontre_serveur);
        let _ = rencontre::OBSERVATION_VERS_CLIENT.set(observation);
        let demande = vue.play_to_server_typed::<rencontre::DemandeRencontre>(
            PayloadId("hystoria:rencontre_demande".into()),
            rencontre::recevoir_demande,
        );
        let _ = rencontre::DEMANDE_VERS_SERVEUR.set(demande);
        let choix_client = vue.play_to_client_typed::<choix_piece::OuvrirChoix>(
            PayloadId("hystoria:choix_piece".into()),
            choix_piece::recevoir,
        );
        let choix_serveur = vue.play_to_server_typed::<choix_piece::ChoixPiece>(
            PayloadId("hystoria:piece_choisie".into()),
            choix_piece::recevoir_choix,
        );
        let _ = choix_piece::VERS_CLIENT.set(choix_client);
        let _ = choix_piece::VERS_SERVEUR.set(choix_serveur);
        let rampe_client = vue.play_to_client_typed::<ramper::Rampe>(
            PayloadId("hystoria:rampe".into()),
            ramper::recevoir,
        );
        let rampe_serveur = vue.play_to_server_typed::<ramper::Rampe>(
            PayloadId("hystoria:rampe_demande".into()),
            ramper::recevoir_serveur,
        );
        let _ = ramper::VERS_CLIENT.set(rampe_client);
        let _ = ramper::VERS_SERVEUR.set(rampe_serveur);
        let _ = carte::VERS_CLIENT_TUILES.set(vue.play_to_client_typed::<carte::Tuiles>(
            PayloadId("hystoria:carte_tuiles".into()),
            carte::recevoir_tuiles,
        ));
        let _ = carte::VERS_CLIENT_LIEUX.set(vue.play_to_client_typed::<carte::Lieux>(
            PayloadId("hystoria:carte_lieux".into()),
            carte::recevoir_lieux,
        ));
        let _ = carte::VERS_CLIENT_REPERES.set(vue.play_to_client_typed::<carte::Reperes>(
            PayloadId("hystoria:carte_reperes".into()),
            carte::recevoir_reperes,
        ));
        let _ = breche::VERS_CLIENT.set(vue.play_to_client_typed::<breche::Maudit>(
            PayloadId("hystoria:maudit".into()),
            breche::recevoir,
        ));
        let _ = breche::VERS_CLIENT_FAILLE.set(vue.play_to_client_typed::<breche::Faille>(
            PayloadId("hystoria:faille".into()),
            breche::recevoir_faille,
        ));
        let _ = carte::VERS_SERVEUR.set(vue.play_to_server_typed::<carte::ActionCarte>(
            PayloadId("hystoria:carte_action".into()),
            carte::recevoir_action,
        ));
        let energie_client = vue.play_to_client_typed::<energie::Energie>(
            PayloadId("hystoria:energie".into()),
            energie::recevoir,
        );
        let energie_serveur = vue.play_to_server_typed::<energie::Effort>(
            PayloadId("hystoria:effort".into()),
            energie::recevoir_effort,
        );
        let _ = energie::VERS_CLIENT.set(energie_client);
        let _ = energie::VERS_SERVEUR.set(energie_serveur);
        let resume_client = vue.play_to_client_typed::<resume::ResumeVersClient>(
            PayloadId("hystoria:resume".into()),
            resume::recevoir,
        );
        let _ = resume::VERS_CLIENT.set(resume_client);
        let regard_serveur = vue.play_to_server_typed::<coup_d_oeil::RegardDemande>(
            PayloadId("hystoria:regard_demande".into()),
            coup_d_oeil::recevoir_demande,
        );
        let regard_client = vue.play_to_client_typed::<coup_d_oeil::RegardReponse>(
            PayloadId("hystoria:regard".into()),
            coup_d_oeil::recevoir_reponse,
        );
        let _ = coup_d_oeil::VERS_SERVEUR.set(regard_serveur);
        let _ = coup_d_oeil::VERS_CLIENT.set(regard_client);
        let _ = boutique::VERS_SERVEUR.set(achat_boutique);
        coup_d_oeil::enregistrer(r);
        ramper::enregistrer(r);
        let _ = metiers::PARTICULE_BLOC.set(r.particle_key("minecraft:block"));
        let _ = breche::PARTICULES.set([
            r.particle_key("minecraft:large_smoke"),
            r.particle_key("minecraft:squid_ink"),
            r.particle_key("minecraft:reverse_portal"),
            r.particle_key("minecraft:flame"),
            r.particle_key("minecraft:lava"),
            r.particle_key("minecraft:small_flame"),
            r.particle_key("minecraft:white_ash"),
        ]);
        let _ = forge::PARTICULES.set([
            r.particle_key("minecraft:campfire_signal_smoke"),
            r.particle_key("minecraft:lava"),
            r.particle_key("minecraft:flame"),
            r.particle_key("minecraft:large_smoke"),
        ]);
        forge::enregistrer(r);
    }



    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if !matches!(event.key, mod_api::InteractionKey::Use) {
            return Flow::Continue;
        }
        if carte::tient_carte(&*host) {
            let accroupi = host
                .local_player()
                .and_then(|j| j.entity().is_shift_key_down(&*host))
                .unwrap_or(false);
            if accroupi
                && matches!(
                    host.crosshair_target(),
                    Some(mod_api::CrosshairTarget::Entity { .. })
                )
            {
                return Flow::Continue;
            }
            if matches!(event.hand, mod_api::Hand::Main)
                && matches!(event.attempt, mod_api::InteractionAttempt::Press)
            {
                carte::ouvrir(&*host);
            }
            event.swing_hand = false;
            return Flow::Cancel;
        }
        let Some(mod_api::CrosshairTarget::Entity { entity, .. }) = host.crosshair_target() else {
            return Flow::Continue;
        };
        let id = entity.id();
        if allure::vu(id).is_none() {
            return Flow::Continue;
        }
        if matches!(event.hand, mod_api::Hand::Main)
            && matches!(event.attempt, mod_api::InteractionAttempt::Press)
            && let Some(jeton) = rencontre::DEMANDE_VERS_SERVEUR.get()
        {
            let _ = jeton.send(
                host,
                &rencontre::DemandeRencontre {
                    entite: (id as i32),
                },
            );
        }
        event.swing_hand = false;
        Flow::Cancel
    }














    fn render_living_post(&self, host: &dyn ClientHost, event: &mut RenderLivingPostEvent<'_>) {
        marqueurs::dessiner(host, event.entity.id, event.entity.body_yaw, event.draw);
        coup_d_oeil::retenir(
            event.entity.id,
            event.entity.kind,
            event.entity.custom_name,
            event.entity.baby,
        );
    }

    fn render_fog(&self, _: &dyn ClientHost, event: &mut mod_api::RenderFogEvent<'_>) {
        gouffre::brouillard(event.camera, event.fog_type, event.fog);
    }





    fn submit_custom_geometry(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::SubmitCustomGeometryEvent<'_>,
    ) {
        breche::geometrie(event.view, event.draw);
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        breche::dessiner(event.draw);
        fiche::dessiner_suivi(host, event.draw);
        coup_d_oeil::dessiner(host, event.draw);
        metiers::dessiner(host, event.draw);
        ramassage::dessiner(host, event.draw);
    }

    fn movement_input_update(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::MovementInputUpdateEvent<'_>,
    ) {
        ramper::ajuster_touches(host, &mut event.input.key_presses);
        escalade::touches(&event.input.key_presses);
    }

    fn living_travel(
        &self,
        context: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingTravelEvent<'_>,
    ) -> Flow {
        escalade::voyager(context, event);
        energie::freiner(context, event);
        ramper::glisser(context, event);
        Flow::Continue
    }

    fn entity_size(&self, _: &dyn mod_api::Host, event: &mut mod_api::EntitySizeEvent<'_>) {
        ramper::taille(event.entity.id(), event.pose, event.size);
    }




    fn living_jump(
        &self,
        context: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingJumpEvent<'_>,
    ) {
        energie::sauter(context, event.entity);
    }

    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>,
    ) {
        event.sources.register(
            vec![mod_api::VanillaTint::Water.into()],
            vec!["hystoria:bac_trempe".into()],
        );
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        event.renderers.register(
            habitants::TYPE_VIVANT.to_string(),
            std::sync::Arc::new(corps::Corps),
        );
    }





    fn register_entity_layers(
        &self,
        _: &RegistrationContext,
        event: &mut mod_api::RegisterEntityLayersEvent<'_>,
    ) {
        for modele in [mod_api::PlayerModel::Wide, mod_api::PlayerModel::Slim] {
            let cible = mod_api::LayerTarget::Player(modele);
            let armures: Vec<mod_api::StockLayer> = event
                .layers
                .stock_layers(&cible)
                .iter()
                .copied()
                .filter(|l| {
                    matches!(
                        l,
                        mod_api::StockLayer::Armor(..)
                            | mod_api::StockLayer::Wings
                            | mod_api::StockLayer::Cape
                    )
                })
                .collect();
            for l in &armures {
                let _ = event.layers.hide(cible.clone(), *l);
            }
            let _ = event
                .layers
                .add(cible, std::sync::Arc::new(allure::ArmureStock(armures)));
        }
    }

    fn render_player_pre(&self, _: &dyn ClientHost, event: &mut RenderPlayerPreEvent<'_>) -> Flow {
        if allure::vu(event.player.id).is_some_and(|vu| vu.allure.is_some()) {
            for partie in HumanoidPart::ALL {
                if let Some(index) = event.model.part(partie.model_name()).map(|p| p.index) {
                    event.model.hide(index);
                }
            }
        }
        Flow::Continue
    }

    fn render_player_post(&self, host: &dyn ClientHost, event: &mut RenderPlayerPostEvent<'_>) {
        let Some(vu) = allure::vu(event.player.id) else {
            return;
        };
        if let Some(apparence) = &vu.allure {
            let inclinaison = allure::inclinaison(host, event.player);
            let bascule = inclinaison.bascule;
            let gestes = if bascule == 0.0 {
                escalade::gestes(host, event.player.id, event.player.age)
            } else {
                escalade::Gestes {
                    grimpe: None,
                    rebond: None,
                    hisse: None,
                }
            };
            let mouvement = allure::Mouvement {
                temps: event.player.age,
                pas: event.player.walk_position,
                vitesse: event.player.walk_speed,
                bascule,
                rampe: inclinaison.rampe,
                vrille: inclinaison.vrille,
                lacet: inclinaison.lacet,
                pivot: inclinaison.pivot,
                grimpe: gestes.grimpe,
                rebond: gestes.rebond,
                hisse: gestes.hisse,
                plonge: ramper::plonge(event.player.id),
                ailes: host.entity(event.player.id).and_then(|e| e.pose(host))
                    == Some("fall_flying"),
                glisse: ramper::glisse(event.player.id),
                allonge: !ramper::glisse(event.player.id)
                    && ramper::rampe(event.player.id)
                    && host.entity(event.player.id).and_then(|e| e.pose(host)) == Some("crouching"),
            };
            allure::dessiner_joueur(event.draw, &vu, apparence, event.model, mouvement);
        }
    }

    fn render_arm(&self, _: &dyn ClientHost, event: &mut RenderArmEvent<'_>) -> Flow {
        let Some(apparence) = allure::vu(event.player_entity_id as u32).and_then(|vu| vu.allure)
        else {
            return Flow::Continue;
        };
        allure::dessiner_bras(event.draw, &apparence, event.left);
        Flow::Cancel
    }

    fn render_name_tag_can_render(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderNameTagCanRenderEvent<'_>,
    ) {
        if event.visible && cache_par_un_mur(host, event.entity_id) {
            event.visible = false;
            return;
        }
        if event.kind != "minecraft:player" {
            return;
        }
        match allure::vu(event.entity_id) {
            Some(vu) if vu.connu => *event.text = Some(vu.nom),
            _ => event.visible = false,
        }
    }

    fn render_name_tag_do_render(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderNameTagDoRenderEvent<'_>,
    ) -> Flow {
        if event.kind != "minecraft:player" || event.line != mod_api::NameTagLine::Name {
            return Flow::Continue;
        }
        if let Some(vu) = allure::vu(event.entity_id).filter(|vu| vu.connu && !vu.ecu.is_empty()) {
            let largeur = event.draw.text_width(&Text::literal(event.content));
            blason::ecu_au_pseudo(event.draw, &vu.ecu, event.attachment, largeur);
        }
        Flow::Continue
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if hud::remplace(host, event.layer) {
            if event.layer == "minecraft:hotbar" {
                hud::dessiner(host, event.draw);
            }
            return Flow::Cancel;
        }
        if event.layer != "minecraft:tab_list" {
            return Flow::Continue;
        }
        if host.mod_screen().is_none() && host.is_key_down("key.keyboard.tab") {
            rencontre::dessiner_liste(host, event.draw);
        }
        Flow::Cancel
    }





    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        escalade::tick_client(&*host);
        energie::tick_client(host);
        carte::tick_client(host);
        breche::tick_client(host);
        ramper::tick_client(host);
        coup_d_oeil::tick(host);
        corps::suivre_regards(&*host);
        fiche::tick_inventaire(host);
        allure::suivre_moi(&*host);
        if let Some(fiche) = personnage::envoi()
            && let Some(jeton) = personnage::VERS_SERVEUR.get()
        {
            let _ = jeton.send(host, &fiche);
        }
        if personnage::A_FERMER.swap(false, Ordering::Relaxed) {
            personnage::marquer(false);
            if host.mod_screen() == Some(ID_MOD) {
                host.mod_screen_close(ID_MOD);
            }
        }
        if personnage::A_OUVRIR.swap(false, Ordering::Relaxed)
            || personnage::ouvert() && host.mod_screen() != Some(ID_MOD)
        {
            ETAT.lock().unwrap().dialogue = None;
            selecteur::fermer();
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            personnage::marquer(true);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
            return;
        }
        if personnage::ouvert() {
            return;
        }
        if let Some(jeton) = carte::VERS_SERVEUR.get() {
            for action in carte::envois() {
                let _ = jeton.send(host, &action);
            }
        }
        if carte::A_FERMER.swap(false, Ordering::Relaxed) {
            carte::fermer();
            if host.mod_screen() == Some(ID_MOD) {
                host.mod_screen_close(ID_MOD);
            }
        }
        if carte::A_OUVRIR.swap(false, Ordering::Relaxed) && carte::ouvert() {
            ETAT.lock().unwrap().dialogue = None;
            rencontre::fermer();
            selecteur::fermer();
            choix_piece::fermer();
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
            return;
        }
        if carte::ouvert() {
            if host.mod_screen() != Some(ID_MOD) {
                carte::fermer();
            } else {
                return;
            }
        }
        if let Some(jeton) = choix_piece::VERS_SERVEUR.get() {
            for choix in choix_piece::envois() {
                let _ = jeton.send(host, &choix);
            }
        }
        if choix_piece::A_FERMER.swap(false, Ordering::Relaxed) {
            choix_piece::fermer();
            if host.mod_screen() == Some(ID_MOD) {
                host.mod_screen_close(ID_MOD);
            }
        }
        if choix_piece::A_OUVRIR.swap(false, Ordering::Relaxed) && choix_piece::ouvert() {
            ETAT.lock().unwrap().dialogue = None;
            rencontre::fermer();
            selecteur::fermer();
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
            return;
        }
        if choix_piece::ouvert() {
            if host.mod_screen() != Some(ID_MOD) {
                choix_piece::fermer();
            } else {
                return;
            }
        }
        rencontre::surveiller(&*host);
        if let Some(jeton) = rencontre::VERS_SERVEUR.get() {
            for action in rencontre::envois() {
                let _ = jeton.send(host, &action);
            }
        }
        if rencontre::A_FERMER.swap(false, Ordering::Relaxed) {
            rencontre::fermer();
            if host.mod_screen() == Some(ID_MOD) {
                host.mod_screen_close(ID_MOD);
            }
        }
        if rencontre::A_OUVRIR.swap(false, Ordering::Relaxed) && rencontre::ouvert() {
            ETAT.lock().unwrap().dialogue = None;
            selecteur::fermer();
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
            return;
        }
        if rencontre::ouvert() {
            if host.mod_screen() != Some(ID_MOD) {
                rencontre::fermer();
            } else {
                return;
            }
        }
        if reglages::A_FERMER.swap(false, Ordering::Relaxed) {
            reglages::marquer(false);
            if host.mod_screen() == Some(ID_MOD) {
                host.mod_screen_close(ID_MOD);
            }
        }
        if reglages::A_OUVRIR.swap(false, Ordering::Relaxed) && host.mod_screen().is_none() {
            reglages::marquer(true);
            host.mod_screen_open(ID_MOD);
        }
        if let Some(jeton) = fiche::VERS_SERVEUR.get() {
            for demande in fiche::envois() {
                let _ = jeton.send(host, &demande);
            }
        }
        if A_FERMER.swap(false, Ordering::Relaxed)
            | editeur::A_FERMER.swap(false, Ordering::Relaxed)
            | conversations::A_FERMER.swap(false, Ordering::Relaxed)
            | editeur_quetes::A_FERMER.swap(false, Ordering::Relaxed)
            | boutique::A_FERMER.swap(false, Ordering::Relaxed)
        {
            host.mod_screen_close(ID_MOD);
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
        }
        if boutique::A_OUVRIR.swap(false, Ordering::Relaxed) {
            ETAT.lock().unwrap().dialogue = None;
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            boutique::marquer(true);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
        }
        if editeur_quetes::A_OUVRIR.swap(false, Ordering::Relaxed) {
            boutique::marquer(false);
            ETAT.lock().unwrap().dialogue = None;
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(true);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
        }
        if conversations::A_OUVRIR.swap(false, Ordering::Relaxed) {
            boutique::marquer(false);
            ETAT.lock().unwrap().dialogue = None;
            editeur::marquer(false);
            editeur_quetes::marquer(false);
            conversations::marquer(true);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
        }
        if editeur::A_OUVRIR.swap(false, Ordering::Relaxed) {
            boutique::marquer(false);
            ETAT.lock().unwrap().dialogue = None;
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            editeur::marquer(true);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
        }
        if A_OUVRIR.swap(false, Ordering::Relaxed) {
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
            if host.mod_screen() != Some(ID_MOD) {
                host.mod_screen_open(ID_MOD);
            }
        }
        if host.mod_screen() != Some(ID_MOD) {
            selecteur::fermer();
            reglages::marquer(false);
            boutique::marquer(false);
            editeur::marquer(false);
            conversations::marquer(false);
            editeur_quetes::marquer(false);
        }
        if let Some(demande) = journal::demande_a_envoyer()
            && let Some(jeton) = journal::VERS_SERVEUR.get()
        {
            let _ = jeton.send(host, &demande);
        }
        if let Some(jeton) = boutique::VERS_SERVEUR.get() {
            for achat in boutique::achats() {
                let _ = jeton.send(host, &achat);
            }
        }
        if let Some(jeton) = editeur_quetes::VERS_SERVEUR.get() {
            for demande in editeur_quetes::demandes() {
                let _ = jeton.send(host, &demande);
            }
        }
        if let Some(jeton) = conversations::VERS_SERVEUR.get() {
            for demande in conversations::demandes() {
                let _ = jeton.send(host, &demande);
            }
        }
        if let Some(jeton) = editeur::VERS_SERVEUR.get() {
            for demande in editeur::demandes() {
                let _ = jeton.send(host, &demande);
            }
        }
        let mut etat = ETAT.lock().unwrap();
        if host.mod_screen() != Some(ID_MOD) {
            etat.dialogue = None;
            etat.historique.clear();
        }
        if let Some(choix) = etat.choix_a_envoyer.take()
            && let Some(jeton) = VERS_SERVEUR.get()
        {
            let _ = jeton.send(host, &choix);
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        bijoux::infobulle(host, event);
    }

    fn screen_render_background(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderBackgroundEvent<'_>,
    ) {
        if inventaire_joueur(host, event.screen) {
            fiche::dessiner_inventaire(host, event.draw, event.screen.rect, event.screen.mouse);
        }
        if host.mod_screen().is_none() && coffre::concerne(event.screen) {
            coffre::dessiner(host, event.draw, event.screen);
        }
        if host.mod_screen().is_none() && atelier::concerne(event.screen) {
            atelier::dessiner(host, event.draw, event.screen);
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if inventaire_joueur(host, event.screen) || event.screen.menu == Some("curios:curios") {
            fiche::dessiner_bulle(&mut *event.draw);
        }
        if event.screen.id == "title" {
            let [_, h] = event.draw.size();
            event.draw.text(
                &format!("Hystoria {VERSION} · par MrLairek"),
                [12.0, h - 11.0],
                0xFFB4A48C,
                false,
            );
            return;
        }
        if host.mod_screen() != Some(ID_MOD) {
            return;
        }
        if reglages::ouvert() {
            reglages::dessiner(host, event);
            return;
        }
        if personnage::ouvert() {
            personnage::dessiner(host, event);
            return;
        }
        if rencontre::ouvert() {
            rencontre::dessiner(event);
            return;
        }
        if choix_piece::ouvert() {
            let souris = event.screen.mouse;
            choix_piece::dessiner(host, &mut *event.draw, souris);
            return;
        }
        if carte::ouvert() {
            let souris = event.screen.mouse;
            carte::dessiner(host, &mut *event.draw, souris);
            return;
        }
        if editeur_quetes::ouvert() {
            editeur_quetes::dessiner(event);
            selecteur::dessiner(host, &mut *event.draw, event.screen.mouse);
            return;
        }
        if boutique::ouvert() {
            boutique::dessiner(host, event);
            return;
        }
        if conversations::ouvert() {
            conversations::dessiner(event);
            return;
        }
        if editeur::ouvert() {
            editeur::dessiner(host, event);
            selecteur::dessiner(host, &mut *event.draw, event.screen.mouse);
            return;
        }
        let mut etat = ETAT.lock().unwrap();
        if etat.dialogue.is_none() {
            return;
        }
        let taille = *etat.taille.get_or_insert_with(|| charger_taille(host));
        let visibles = lettres_visibles(&mut etat);
        let draw = &mut *event.draw;
        theme::echelle(host, &*draw);
        let souris = event.screen.mouse;
        let [largeur, hauteur] = draw.size();
        draw.fill([0.0, 0.0, largeur, hauteur], 0x66060A0D);
        let dialogue = etat.dialogue.clone().unwrap();
        let police = ((8.0 * taille).round() as u8).clamp(6, 12);
        let interligne = police as f32 + 3.0;
        let nombre_choix = if visibles.is_some() {
            0
        } else {
            dialogue.choix.len()
        };
        let rangs = nombre_choix.div_ceil(2);
        let haut_choix = rangs as f32 * 16.0;
        let l = (largeur - 24.0).min(500.0).round();
        let haut_texte = (interligne * 5.0 + 12.0).max(64.0);
        let h = (8.0 + 12.0 + haut_texte + if rangs > 0 { 5.0 + haut_choix } else { 0.0 } + 8.0)
            .max(116.0);
        let x0 = ((largeur - l) / 2.0).round();
        let y0 = (hauteur - h - 10.0).round();
        theme::panneau(draw, [x0, y0, l, h]);

        let portrait = [x0 + 8.0, y0 + 8.0, 60.0, 72.0];
        draw.fill(
            [
                portrait[0] - 1.0,
                portrait[1] - 1.0,
                portrait[2] + 2.0,
                portrait[3] + 2.0,
            ],
            theme::OR_FONCE,
        );
        draw.fill(portrait, 0xFF161210);
        draw.fill(
            [portrait[0] + 6.0, portrait[1] + 12.0, 48.0, 56.0],
            0xFF2A2018,
        );
        static DEPART: LazyLock<Instant> = LazyLock::new(Instant::now);
        let temps = DEPART.elapsed().as_secs_f32();
        let lacet =
            9.0 * (temps * 0.45).sin() * (temps * 0.13).sin().powi(3) + 2.0 * (temps * 0.9).sin();
        let tangage = 3.0 * (temps * 0.31).sin() + 1.5 * (temps * 0.77).sin();
        let vue = GuiEntityView::new(
            [
                portrait[0] + 2.0,
                portrait[1] + 2.0,
                portrait[0] + portrait[2] - 2.0,
                portrait[1] + portrait[3] - 2.0,
            ],
            (portrait[3] - 4.0) * 0.66,
            0.38,
            GuiEntityLook::Turned {
                yaw: lacet - 28.0,
                pitch: tangage,
            },
        );
        let modele = host
            .entity(dialogue.entite.max(0) as u32)
            .filter(|_| dialogue.entite >= 0)
            .map_or_else(
                || GuiEntity::kind("minecraft:mannequin"),
                GuiEntity::existing,
            );
        corps::EN_PORTRAIT.store(true, Ordering::Relaxed);
        let _ = draw.entity(&modele, vue);
        corps::EN_PORTRAIT.store(false, Ordering::Relaxed);
        let centre = [portrait[0] - 4.0, 0.0, portrait[2] + 8.0, 8.0];
        let mut yf = portrait[1] + portrait[3] + 4.0;
        for ligne in theme::couper(&*draw, &dialogue.titre, 8, true, centre[2])
            .iter()
            .take(2)
        {
            theme::texte_centre(
                draw,
                ligne,
                [centre[0], yf, centre[2], 8.0],
                8,
                true,
                theme::OR,
            );
            yf += 10.0;
        }
        for ligne in theme::couper(&*draw, &dialogue.sous_titre, 6, false, centre[2])
            .iter()
            .take(2)
        {
            theme::texte_centre(
                draw,
                ligne,
                [centre[0], yf, centre[2], 6.0],
                6,
                false,
                theme::PALE,
            );
            yf += 8.0;
        }
        if dialogue.entite >= 0
            && let Some(statut) = marqueurs::statut(dialogue.entite as u32)
        {
            let couleur = if statut == "Marchand" {
                theme::VERT
            } else {
                theme::BRAISE
            };
            let w = theme::largeur(&*draw, statut, 6, false) + 6.0;
            let x = (portrait[0] + portrait[2] / 2.0 - w / 2.0).round();
            theme::puce(draw, [x, yf + 2.0], couleur, theme::NOIR);
            theme::texte(draw, statut, [x + 6.0, yf + 1.0], 6, false, theme::DOUX);
        }

        let xr = x0 + 76.0;
        let lr = x0 + l - 8.0 - xr;
        let fermer = [x0 + l - 20.0, y0 + 5.0, 12.0, 11.0];
        theme::bouton(draw, fermer, "x", theme::Style::Brun, dans(fermer, souris));
        let mut zones_taille = [[0.0; 4]; 2];
        for (numero, libelle) in ["A-", "A+"].iter().enumerate() {
            let zone = [
                fermer[0] - 34.0 + numero as f32 * 16.0,
                y0 + 5.0,
                15.0,
                11.0,
            ];
            theme::bouton(draw, zone, libelle, theme::Style::Brun, dans(zone, souris));
            zones_taille[numero] = zone;
        }
        let histoire = [xr, y0 + 20.0, lr, haut_texte];
        theme::parchemin(draw, histoire);
        let largeur_texte = lr - 14.0;
        let mut restantes = visibles;
        let mut lignes: Vec<(u32, f32, String)> = Vec::new();
        for (position, (pnj, texte)) in etat.historique.iter().enumerate() {
            let recent = position >= etat.nouveau;
            if recent && position == etat.nouveau && position > 0 {
                lignes.push((1, 0.0, String::new()));
            }
            let (teinte, retrait, mut texte) = match (*pnj, recent) {
                (true, true) => (theme::ENCRE_PARCHEMIN, 0.0, texte.clone()),
                (true, false) => (0xFF7A6A52, 0.0, texte.clone()),
                (false, _) => (theme::ROUGE_FONCE, 8.0, format!("> {texte}")),
            };
            if recent && let Some(reste) = restantes.as_mut() {
                if *reste == 0 {
                    break;
                }
                let longueur = texte.chars().count();
                if *reste < longueur {
                    texte = texte.chars().take(*reste).collect();
                }
                *reste = reste.saturating_sub(longueur);
            }
            for morceau in
                theme::couper(&*draw, &texte, police, false, largeur_texte - retrait).iter()
            {
                lignes.push((teinte, retrait, morceau.clone()));
            }
            lignes.push((0, 0.0, String::new()));
        }
        while lignes.last().is_some_and(|l| l.0 == 0) {
            lignes.pop();
        }
        let place = ((histoire[3] - 10.0) / interligne).max(1.0) as usize;
        let maximum = lignes.len().saturating_sub(place);
        etat.defilement = etat.defilement.min(maximum);
        let fin = lignes.len() - etat.defilement;
        let debut = fin.saturating_sub(place);
        let mut y = histoire[1] + 6.0;
        for (teinte, retrait, ligne) in &lignes[debut..fin] {
            match teinte {
                0 => y += 3.0,
                1 => {
                    draw.fill([xr + 7.0, y + 1.0, lr - 14.0, 1.0], 0xFFA8875A);
                    y += 5.0;
                }
                _ => {
                    theme::texte(draw, ligne, [xr + 7.0 + retrait, y], police, false, *teinte);
                    y += interligne;
                }
            }
        }

        let mut zones = Vec::new();
        let mut bulle = None;
        let lc = ((lr - 3.0) / 2.0).floor();
        for (numero, texte) in dialogue.choix.iter().take(nombre_choix).enumerate() {
            let verrou = dialogue.verrous.get(numero).filter(|v| !v.is_empty());
            let zone = [
                xr + (numero % 2) as f32 * (lc + 3.0),
                histoire[1] + histoire[3] + 5.0 + (numero / 2) as f32 * 16.0,
                lc,
                15.0,
            ];
            let survol = dans(zone, souris);
            if survol && let Some(message) = verrou {
                bulle = Some(message.clone());
            }
            if survol && verrou.is_none() {
                draw.fill(zone, theme::ACTIF);
                draw.fill([zone[0], zone[1], 2.0, zone[3]], theme::OR);
            }
            theme::touche(
                draw,
                [zone[0] + 4.0, zone[1] + 2.0],
                &(numero + 1).to_string(),
            );
            let etiquette = match (
                verrou.is_some(),
                dialogue.quetes.get(numero).map_or(0, |v| *v),
            ) {
                (true, _) => "verrouillé",
                (false, 1) => "Quête",
                (false, 2) => "Rendre",
                _ => "",
            };
            let we = if etiquette.is_empty() {
                0.0
            } else {
                theme::largeur(&*draw, etiquette, 6, false) + 6.0
            };
            let couleur = match verrou {
                Some(_) => theme::SOMBRE,
                None => dialogue
                    .couleurs
                    .get(numero)
                    .map_or(theme::TEXTE, |nom| couleur_sombre(nom)),
            };
            let couleur = if survol && verrou.is_none() && couleur == theme::TEXTE {
                theme::OR_CLAIR
            } else {
                couleur
            };
            theme::texte_court(
                draw,
                texte,
                [zone[0] + 19.0, zone[1] + 4.0],
                7,
                false,
                couleur,
                zone[2] - 24.0 - we,
            );
            if !etiquette.is_empty() {
                let c = if verrou.is_some() {
                    theme::SOMBRE
                } else if etiquette == "Rendre" {
                    theme::VERT
                } else {
                    theme::OR
                };
                theme::texte_droite(
                    draw,
                    etiquette,
                    [zone[0] + zone[2] - 4.0, zone[1] + 5.0],
                    6,
                    false,
                    c,
                );
            }
            zones.push(zone);
        }
        if let Some(message) = bulle {
            let _ = draw.gui_tooltip(&[Text::literal(message)], souris);
        }
        etat.zones_choix = zones;
        etat.zones_taille = zones_taille;
        etat.zone_fermer = fermer;
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if inventaire_joueur(host, event.screen) {
            return fiche::cliquer_inventaire(event);
        }
        if event.screen.menu == Some("curios:curios") {
            return fiche::cliquer_parure(event);
        }
        if host.mod_screen() != Some(ID_MOD) {
            return Flow::Continue;
        }
        if reglages::ouvert() {
            return reglages::cliquer(host, event);
        }
        if personnage::ouvert() {
            return personnage::cliquer(event);
        }
        if rencontre::ouvert() {
            return rencontre::cliquer_ecran(event);
        }
        if choix_piece::ouvert() {
            return choix_piece::cliquer(event);
        }
        if carte::ouvert() {
            return carte::cliquer(event);
        }
        if selecteur::ouvert() {
            return selecteur::cliquer(event);
        }
        if editeur_quetes::ouvert() {
            return editeur_quetes::cliquer(host, event);
        }
        if boutique::ouvert() {
            return boutique::cliquer(event);
        }
        if conversations::ouvert() {
            return conversations::cliquer(event);
        }
        if editeur::ouvert() {
            return editeur::cliquer(host, event);
        }
        if event.button != 0 {
            return Flow::Continue;
        }
        let souris = event.screen.mouse;
        let mut etat = ETAT.lock().unwrap();
        if dans(etat.zone_fermer, souris) {
            etat.dialogue = None;
            etat.historique.clear();
            A_FERMER.store(true, Ordering::Relaxed);
            return Flow::Cancel;
        }
        for (numero, zone) in etat.zones_taille.into_iter().enumerate() {
            if dans(zone, souris) {
                let actuelle = etat.taille.unwrap_or(1.0);
                let nouvelle = (actuelle + if numero == 0 { -0.25 } else { 0.25 }).clamp(0.75, 2.0);
                etat.taille = Some(nouvelle);
                sauver_taille(host, nouvelle);
                return Flow::Cancel;
            }
        }
        if etat.debut.is_some() {
            etat.debut = None;
            return Flow::Cancel;
        }
        if let Some(numero) = etat.zones_choix.iter().position(|zone| dans(*zone, souris)) {
            choisir(&mut etat, numero);
        }
        Flow::Cancel
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(ID_MOD) && carte::ouvert() {
            return carte::glisser(event);
        }
        if host.mod_screen() == Some(ID_MOD) && personnage::ouvert() {
            return personnage::glisser(event);
        }
        Flow::Continue
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        _: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(ID_MOD) && personnage::ouvert() {
            return personnage::relacher();
        }
        Flow::Continue
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if inventaire_joueur(host, event.screen) {
            return fiche::molette_inventaire(event);
        }
        if host.mod_screen() != Some(ID_MOD) {
            return Flow::Continue;
        }
        if personnage::ouvert() || rencontre::ouvert() || choix_piece::ouvert() {
            return Flow::Cancel;
        }
        if carte::ouvert() {
            return carte::molette(event);
        }
        if selecteur::ouvert() {
            return selecteur::molette(event);
        }
        if editeur_quetes::ouvert() {
            return editeur_quetes::molette(event);
        }
        if boutique::ouvert() {
            return boutique::molette(event);
        }
        if conversations::ouvert() {
            return conversations::molette(event);
        }
        if editeur::ouvert() {
            return editeur::molette(event);
        }
        let mut etat = ETAT.lock().unwrap();
        if event.scroll[1] > 0.0 {
            etat.defilement += 3;
        } else if event.scroll[1] < 0.0 {
            etat.defilement = etat.defilement.saturating_sub(3);
        }
        Flow::Cancel
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if inventaire_joueur(host, event.screen) {
            return fiche::caractere_inventaire(event);
        }
        if host.mod_screen() != Some(ID_MOD) {
            return Flow::Continue;
        }
        if personnage::ouvert() {
            return personnage::caractere(event);
        }
        if rencontre::ouvert() || choix_piece::ouvert() {
            return Flow::Cancel;
        }
        if carte::ouvert() {
            return carte::caractere(event);
        }
        if selecteur::ouvert() {
            return selecteur::caractere(event);
        }
        if editeur_quetes::ouvert() {
            return editeur_quetes::caractere(event);
        }
        if conversations::ouvert() {
            return conversations::caractere(event);
        }
        if !editeur::ouvert() {
            return Flow::Continue;
        }
        editeur::caractere(event)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if inventaire_joueur(host, event.screen) {
            return fiche::touche_inventaire(event);
        }
        if host.mod_screen() != Some(ID_MOD) {
            return Flow::Continue;
        }
        if reglages::ouvert() {
            return reglages::touche(event);
        }
        if personnage::ouvert() {
            return personnage::touche(event);
        }
        if rencontre::ouvert() {
            return rencontre::touche(event);
        }
        if choix_piece::ouvert() {
            return choix_piece::touche(event);
        }
        if carte::ouvert() {
            return carte::touche(event);
        }
        if selecteur::ouvert() {
            return selecteur::touche(event);
        }
        if editeur_quetes::ouvert() {
            return editeur_quetes::touche(event);
        }
        if boutique::ouvert() {
            return boutique::touche(event);
        }
        if conversations::ouvert() {
            return conversations::touche(event);
        }
        if editeur::ouvert() {
            return editeur::touche(host, event);
        }
        if event.repeat {
            return Flow::Continue;
        }
        let chiffre = event
            .key
            .strip_prefix("key.keyboard.keypad.")
            .or_else(|| event.key.strip_prefix("key.keyboard."))
            .and_then(|reste| reste.parse::<usize>().ok())
            .filter(|chiffre| (1..=9).contains(chiffre));
        let Some(chiffre) = chiffre else {
            return Flow::Continue;
        };
        let mut etat = ETAT.lock().unwrap();
        if etat.debut.is_some() {
            etat.debut = None;
        } else {
            choisir(&mut etat, chiffre - 1);
        }
        Flow::Cancel
    }
}



const VERSION: &str = match option_env!("HYSTORIA_VERSION") {
    Some(version) => version,
    None => include_str!("../version.txt").trim_ascii(),
};

fn inventaire_joueur(host: &dyn ClientHost, ecran: &mod_api::ScreenView<'_>) -> bool {
    ecran.id == "inventory"
        && ecran.menu.is_none()
        && ecran.title.is_none()
        && ecran.slots == 46
        && host.mod_screen().is_none()
}

fn main() {
    fenetre::installer();
    fiche::disposer(false);
    coffre::disposer();
    atelier::disposer();
    parure::installer();
    sunrise_client::player_preview::set_kind(Some(habitants::TYPE_VIVANT.to_string()));
    sunrise_client::window::set_icon_png(include_bytes!("../icone.png"));
    sunrise_client::title::interdire_solo();
    let startup = sunrise_client::entry::prepare();
    sunrise_mod_host::main_with(
        vec![
            ModEntry::new("hystoria", Box::<Hystoria>::default()),
            ModEntry::new("farmersdelight", Box::<mod_farmersdelight::Mod>::default()),
            ModEntry::new("curios", Box::<mod_curios::Mod>::default()),
            ModEntry::new("voice_chat", Box::<voice_chat::VoiceChat>::default()),
        ],
        BUILT,
        startup,
    );
}

fn cache_par_un_mur(host: &dyn ClientHost, id: u32) -> bool {
    let (Some(camera), Some(entite)) = (host.camera(), host.entity(id)) else {
        return false;
    };
    let (Some(p), Some(niveau)) = (entite.position(host), host.level(host.dimension())) else {
        return false;
    };
    let hauteur = entite.dimensions(host).map_or(1.8, |d| d[1]);
    let oeil = camera.position;
    [hauteur + 0.3, hauteur * 0.55].into_iter().all(|h| {
        matches!(
            niveau.clip(
                host,
                oeil,
                [p[0], p[1] + h, p[2]],
                mod_api::ClipBlock::Visual,
                mod_api::ClipFluid::None,
                mod_api::CollisionContext::Empty
            ),
            Ok(mod_api::ClipOutcome::Hit(_))
        )
    })
}
