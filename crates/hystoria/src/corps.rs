use crate::habitants;
use crate::{Pnj, SKINS};
use mod_api::{
    BlockEntityDrawContext, ClientHost, CubeDeformation, CubeListBuilder, EntityRenderState,
    EntityRenderer, IPayloadContext, Identifier, ItemDisplayContext, ItemStack, LayerDefinition,
    MeshDefinition, ModelPart, PartPose, ServerHost, ToClient,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{LazyLock, Mutex, OnceLock};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Apparence {
    pub entite: u32,
    pub skin: String,
    pub fin: bool,
    pub pose: String,
    pub equipement: [String; 6],
    pub regarde: bool,
    #[serde(default)]
    pub peuple: String,
    #[serde(default)]
    pub graine: u64,
    #[serde(default)]
    pub metier: String,
}

#[derive(Clone, Default)]
struct Tenue {
    mains: [Option<ItemStack>; 2],
    armure: [Option<(String, u32)>; 4],
}

#[derive(mod_api::Wire, Clone)]
pub struct ApparencesVersClient {
    pub liste: Vec<String>,
}

pub static VERS_CLIENT: OnceLock<ToClient<ApparencesVersClient>> = OnceLock::new();

pub fn adresse_skin(texte: &str) -> Option<String> {
    let texte = texte.trim();
    if texte.is_empty() {
        None
    } else if texte.starts_with("https://") || texte.starts_with("http://") {
        Some(texte.to_string())
    } else {
        let nom = texte.strip_suffix(".png").unwrap_or(texte);
        Some(format!("https://hystoria.fr/skins/{nom}.png"))
    }
}

fn skin_de(pnj: &Pnj) -> String {
    adresse_skin(&pnj.skin_url).unwrap_or_else(|| pnj.skin.clone())
}
static APPARENCES: LazyLock<Mutex<HashMap<u32, Apparence>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static MODELES: Mutex<Option<(ModelPart, ModelPart)>> = Mutex::new(None);
static ARMURES: Mutex<Option<(ModelPart, ModelPart)>> = Mutex::new(None);
static TENUES: LazyLock<Mutex<HashMap<u32, Tenue>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
pub static EN_PORTRAIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static REGARDS: LazyLock<Mutex<HashMap<u32, [f32; 2]>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn suivre_regards(host: &dyn ClientHost) {
    let cibles: Vec<u32> = APPARENCES
        .lock()
        .unwrap()
        .values()
        .filter(|a| a.regarde)
        .map(|a| a.entite)
        .collect();
    let oeil = host
        .local_player()
        .and_then(|joueur| joueur.entity().position(host))
        .map(|[x, y, z]| [x, y + 1.62, z]);
    let mut regards = REGARDS.lock().unwrap();
    regards.retain(|id, _| cibles.contains(id));
    for id in cibles {
        let voulu = oeil
            .zip(host.entity(id).and_then(|entite| entite.position(host)))
            .and_then(|(oeil, [x, y, z])| {
                let (dx, dy, dz) = (oeil[0] - x, oeil[1] - (y + 1.62), oeil[2] - z);
                let horizontal = (dx * dx + dz * dz).sqrt();
                (horizontal < 8.0 && dy.abs() < 6.0).then(|| {
                    [
                        (-dx).atan2(dz).to_degrees() as f32,
                        (-dy.atan2(horizontal)).to_degrees() as f32,
                    ]
                })
            });
        let actuel = regards.entry(id).or_insert([f32::NAN, 0.0]);
        match voulu {
            Some([lacet, tangage]) => {
                if actuel[0].is_nan() {
                    *actuel = [lacet, tangage];
                } else {
                    let ecart = (lacet - actuel[0] + 540.0).rem_euclid(360.0) - 180.0;
                    actuel[0] += ecart * 0.35;
                    actuel[1] += (tangage - actuel[1]) * 0.35;
                }
            }
            None => *actuel = [f32::NAN, 0.0],
        }
    }
}


fn tenue_de(host: Option<&dyn ClientHost>, apparence: &Apparence) -> Tenue {
    let mut tenue = Tenue::default();
    if let Some(host) = host {
        for (rang, id) in apparence.equipement.iter().take(2).enumerate() {
            tenue.mains[rang] = Identifier::parse(id.trim())
                .ok()
                .and_then(|identifiant| host.item_key(&identifiant))
                .map(ItemStack::of);
        }
    }
    for (rang, id) in apparence.equipement.iter().skip(2).enumerate() {
        let id = id.trim();
        let id = if id.contains(':') {
            id.to_string()
        } else {
            format!("minecraft:{id}")
        };
        tenue.armure[rang] = crate::allure::texture_armure(&id, rang);
    }
    tenue
}

pub fn recevoir(valeur: ApparencesVersClient, cx: &mut dyn IPayloadContext) -> Result<(), String> {
    let liste: Vec<Apparence> =
        serde_json::from_str(&crate::recoller(&valeur.liste)).unwrap_or_default();
    let host = cx.client_host().ok();
    let mut tenues = HashMap::new();
    for apparence in &liste {
        tenues.insert(apparence.entite, tenue_de(host.as_deref(), apparence));
    }
    *TENUES.lock().unwrap() = tenues;
    let mut apparences = APPARENCES.lock().unwrap();
    apparences.clear();
    for apparence in liste {
        apparences.insert(apparence.entite, apparence);
    }
    Ok(())
}

fn construire_armure(gonfle: f32) -> ModelPart {
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let g = CubeDeformation::new(gonfle);
    maillage.add_or_replace_child(
        racine,
        "head",
        CubeListBuilder::create().tex_offs(0, 0).add_box_with(
            [-4.0, -8.0, -4.0],
            [8.0, 8.0, 8.0],
            g,
        ),
        PartPose::ZERO,
    );
    maillage.add_or_replace_child(
        racine,
        "body",
        CubeListBuilder::create().tex_offs(16, 16).add_box_with(
            [-4.0, 0.0, -2.0],
            [8.0, 12.0, 4.0],
            g,
        ),
        PartPose::ZERO,
    );
    maillage.add_or_replace_child(
        racine,
        "right_arm",
        CubeListBuilder::create().tex_offs(40, 16).add_box_with(
            [-3.0, -2.0, -2.0],
            [4.0, 12.0, 4.0],
            g,
        ),
        PartPose::offset(-5.0, 2.0, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "left_arm",
        CubeListBuilder::create()
            .tex_offs(40, 16)
            .mirror()
            .add_box_with([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], g),
        PartPose::offset(5.0, 2.0, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "right_leg",
        CubeListBuilder::create().tex_offs(0, 16).add_box_with(
            [-2.0, 0.0, -2.0],
            [4.0, 12.0, 4.0],
            g,
        ),
        PartPose::offset(-1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "left_leg",
        CubeListBuilder::create()
            .tex_offs(0, 16)
            .mirror()
            .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], g),
        PartPose::offset(1.9, 12.0, 0.0),
    );
    LayerDefinition::create(maillage, 64, 32).bake_root()
}

fn armures() -> (ModelPart, ModelPart) {
    ARMURES
        .lock()
        .unwrap()
        .get_or_insert_with(|| (construire_armure(1.0), construire_armure(0.5)))
        .clone()
}

fn copier_pose(de: &mut ModelPart, vers: &mut ModelPart) {
    (vers.x, vers.y, vers.z, vers.x_rot, vers.y_rot, vers.z_rot) =
        (de.x, de.y, de.z, de.x_rot, de.y_rot, de.z_rot);
    for nom in [
        "head",
        "body",
        "right_arm",
        "left_arm",
        "right_leg",
        "left_leg",
    ] {
        let Some(source) = de.get_child_mut(nom).map(|partie| {
            (
                partie.x,
                partie.y,
                partie.z,
                partie.x_rot,
                partie.y_rot,
                partie.z_rot,
            )
        }) else {
            continue;
        };
        if let Some(partie) = vers.get_child_mut(nom) {
            (
                partie.x,
                partie.y,
                partie.z,
                partie.x_rot,
                partie.y_rot,
                partie.z_rot,
            ) = source;
        }
    }
}

fn montrer(modele: &mut ModelPart, visibles: &[&str]) {
    for nom in [
        "head",
        "body",
        "right_arm",
        "left_arm",
        "right_leg",
        "left_leg",
    ] {
        if let Some(partie) = modele.get_child_mut(nom) {
            partie.visible = visibles.contains(&nom);
        }
    }
}

fn dessiner_armure(modele: &mut ModelPart, tenue: &Tenue, draw: &mut dyn BlockEntityDrawContext) {
    let (mut externe, mut interne) = armures();
    copier_pose(modele, &mut externe);
    copier_pose(modele, &mut interne);
    let morceaux: [(&[&str], bool); 4] = [
        (&["head"], false),
        (&["body", "right_arm", "left_arm"], false),
        (&["body", "right_leg", "left_leg"], true),
        (&["right_leg", "left_leg"], false),
    ];
    for (rang, (parties, jambieres)) in morceaux.iter().enumerate() {
        let Some((texture, teinte)) = &tenue.armure[rang] else {
            continue;
        };
        let modele_armure = if *jambieres {
            &mut interne
        } else {
            &mut externe
        };
        montrer(modele_armure, parties);
        draw.model_part(modele_armure, texture, *teinte);
    }
}

fn dessiner_mains(modele: &mut ModelPart, tenue: &Tenue, draw: &mut dyn BlockEntityDrawContext) {
    for (rang, pile) in tenue.mains.iter().enumerate() {
        let Some(pile) = pile else {
            continue;
        };
        let gauche = rang == 1;
        let nom = if gauche { "left_arm" } else { "right_arm" };
        let Some(bras) = modele.get_child_mut(nom).map(|partie| {
            (
                partie.x,
                partie.y,
                partie.z,
                partie.x_rot,
                partie.y_rot,
                partie.z_rot,
            )
        }) else {
            continue;
        };
        draw.push();
        draw.translate([modele.x / 16.0, modele.y / 16.0, modele.z / 16.0]);
        draw.rotate_about([0.0, 0.0, 1.0], modele.z_rot.to_degrees(), [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], modele.y_rot.to_degrees(), [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], modele.x_rot.to_degrees(), [0.0; 3]);
        draw.translate([bras.0 / 16.0, bras.1 / 16.0, bras.2 / 16.0]);
        draw.rotate_about([0.0, 0.0, 1.0], bras.5.to_degrees(), [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], bras.4.to_degrees(), [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], bras.3.to_degrees(), [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        draw.translate([if gauche { -1.0 } else { 1.0 } / 16.0, 0.125, -0.625]);
        let contexte = if gauche {
            ItemDisplayContext::ThirdPersonLeftHand
        } else {
            ItemDisplayContext::ThirdPersonRightHand
        };
        let _ = draw.item(pile, contexte, None, rang as i32);
        draw.pop();
    }
}

fn construire(fin: bool) -> ModelPart {
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let couche = CubeDeformation::new(0.25);
    let tete = maillage.add_or_replace_child(
        racine,
        "head",
        CubeListBuilder::create()
            .tex_offs(0, 0)
            .add_box([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0]),
        PartPose::ZERO,
    );
    maillage.add_or_replace_child(
        tete,
        "hat",
        CubeListBuilder::create().tex_offs(32, 0).add_box_with(
            [-4.0, -8.0, -4.0],
            [8.0, 8.0, 8.0],
            CubeDeformation::new(0.5),
        ),
        PartPose::ZERO,
    );
    let corps = maillage.add_or_replace_child(
        racine,
        "body",
        CubeListBuilder::create()
            .tex_offs(16, 16)
            .add_box([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0]),
        PartPose::ZERO,
    );
    maillage.add_or_replace_child(
        corps,
        "jacket",
        CubeListBuilder::create().tex_offs(16, 32).add_box_with(
            [-4.0, 0.0, -2.0],
            [8.0, 12.0, 4.0],
            couche,
        ),
        PartPose::ZERO,
    );
    let (largeur, hauteur_bras, droite_x) = if fin {
        (3.0, 2.5, -2.0)
    } else {
        (4.0, 2.0, -3.0)
    };
    let bras_droit = maillage.add_or_replace_child(
        racine,
        "right_arm",
        CubeListBuilder::create()
            .tex_offs(40, 16)
            .add_box([droite_x, -2.0, -2.0], [largeur, 12.0, 4.0]),
        PartPose::offset(-5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        bras_droit,
        "right_sleeve",
        CubeListBuilder::create().tex_offs(40, 32).add_box_with(
            [droite_x, -2.0, -2.0],
            [largeur, 12.0, 4.0],
            couche,
        ),
        PartPose::ZERO,
    );
    let bras_gauche = maillage.add_or_replace_child(
        racine,
        "left_arm",
        CubeListBuilder::create()
            .tex_offs(32, 48)
            .add_box([-1.0, -2.0, -2.0], [largeur, 12.0, 4.0]),
        PartPose::offset(5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        bras_gauche,
        "left_sleeve",
        CubeListBuilder::create().tex_offs(48, 48).add_box_with(
            [-1.0, -2.0, -2.0],
            [largeur, 12.0, 4.0],
            couche,
        ),
        PartPose::ZERO,
    );
    let jambe_droite = maillage.add_or_replace_child(
        racine,
        "right_leg",
        CubeListBuilder::create()
            .tex_offs(0, 16)
            .add_box([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]),
        PartPose::offset(-1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        jambe_droite,
        "right_pants",
        CubeListBuilder::create().tex_offs(0, 32).add_box_with(
            [-2.0, 0.0, -2.0],
            [4.0, 12.0, 4.0],
            couche,
        ),
        PartPose::ZERO,
    );
    let jambe_gauche = maillage.add_or_replace_child(
        racine,
        "left_leg",
        CubeListBuilder::create()
            .tex_offs(16, 48)
            .add_box([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0]),
        PartPose::offset(1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        jambe_gauche,
        "left_pants",
        CubeListBuilder::create().tex_offs(0, 48).add_box_with(
            [-2.0, 0.0, -2.0],
            [4.0, 12.0, 4.0],
            couche,
        ),
        PartPose::ZERO,
    );
    LayerDefinition::create(maillage, 64, 64).bake_root()
}

fn modele(fin: bool) -> ModelPart {
    let mut modeles = MODELES.lock().unwrap();
    let (large, mince) = modeles.get_or_insert_with(|| (construire(false), construire(true)));
    if fin { mince.clone() } else { large.clone() }
}

pub const POSES: [(&str, &str); 21] = [
    ("debout", "Debout"),
    ("assis", "Assis"),
    ("accroupi", "Accroupi"),
    ("bras_croises", "Bras croisés"),
    ("salut", "Salut"),
    ("priere", "Prière"),
    ("priere_genoux", "Prière à genoux"),
    ("mains_dans_le_dos", "Mains dans le dos"),
    ("garde", "Garde"),
    ("pensif", "Pensif"),
    ("adosse", "Adossé"),
    ("allonge", "Allongé"),
    ("mort", "Mort"),
    ("mort_decapite", "Mort décapité"),
    ("mort_bras_arrache", "Mort bras arraché"),
    ("mort_demembre", "Mort démembré"),
    ("salut_anime", "Salut (animé)"),
    ("forgeron", "Forgeron (animé)"),
    ("balayer", "Balayer (animé)"),
    ("applaudir", "Applaudir (animé)"),
    ("parler", "Parler (animé)"),
];

static APERCU: Mutex<Option<(Apparence, Tenue)>> = Mutex::new(None);

pub fn apercu(host: &dyn ClientHost, pnj: &Pnj) {
    let apparence = Apparence {
        entite: u32::MAX,
        regarde: false,
        skin: skin_de(pnj),
        fin: pnj.modele == "fin",
        pose: pnj.pose.clone(),
        equipement: [
            pnj.equipement.main.clone(),
            pnj.equipement.secondaire.clone(),
            pnj.equipement.tete.clone(),
            pnj.equipement.torse.clone(),
            pnj.equipement.jambes.clone(),
            pnj.equipement.pieds.clone(),
        ],
        ..Apparence::default()
    };
    let tenue = tenue_de(Some(host), &apparence);
    *APERCU.lock().unwrap() = Some((apparence, tenue));
}

pub struct Corps;

fn rad(degres: f32) -> f32 {
    degres.to_radians()
}

fn partie<'a>(modele: &'a mut ModelPart, nom: &str) -> Option<&'a mut ModelPart> {
    modele.get_child_mut(nom)
}

fn tourner(modele: &mut ModelPart, nom: &str, [x, y, z]: [f32; 3]) {
    if let Some(p) = partie(modele, nom) {
        p.x_rot = rad(x);
        p.y_rot = rad(y);
        p.z_rot = rad(z);
    }
}

fn pencher_tete(modele: &mut ModelPart, degres: f32) {
    if let Some(p) = partie(modele, "head") {
        p.x_rot += rad(degres);
    }
}

fn decaler(modele: &mut ModelPart, nom: &str, [x, y, z]: [f32; 3]) {
    if let Some(p) = partie(modele, nom) {
        p.x += x;
        p.y += y;
        p.z += z;
    }
}

const PARTIES: [&str; 6] = [
    "head",
    "body",
    "right_arm",
    "left_arm",
    "right_leg",
    "left_leg",
];

fn descendre(modele: &mut ModelPart, pixels: f32) {
    for nom in PARTIES {
        decaler(modele, nom, [0.0, pixels, 0.0]);
    }
}

fn allonger(modele: &mut ModelPart) {
    modele.x_rot = rad(-90.0);
    modele.y += 21.0;
    modele.z += 8.0;
    if let Some(p) = partie(modele, "head") {
        p.x_rot = 0.0;
        p.y_rot = 0.0;
    }
}

fn vague(temps: f32, vitesse: f32) -> f32 {
    (temps * vitesse).sin()
}

fn melanger(debut: f32, fin: f32, avancement: f32) -> f32 {
    debut + (fin - debut) * avancement
}

fn tete_y(modele: &mut ModelPart, degres: f32) {
    if let Some(p) = partie(modele, "head") {
        p.y_rot = rad(degres);
    }
}

fn poser(m: &mut ModelPart, pose: &str, temps: f32) {
    match pose {
        "assis" => {
            descendre(m, 10.0);
            tourner(m, "right_leg", [-90.0, 8.0, 0.0]);
            tourner(m, "left_leg", [-90.0, -8.0, 0.0]);
            tourner(m, "right_arm", [-35.0, 0.0, 0.0]);
            tourner(m, "left_arm", [-35.0, 0.0, 0.0]);
        }
        "accroupi" => {
            if let Some(p) = partie(m, "body") {
                p.x_rot = rad(28.0);
                p.y += 3.2;
            }
            decaler(m, "head", [0.0, 4.2, 0.0]);
            for bras in ["right_arm", "left_arm"] {
                decaler(m, bras, [0.0, 3.2, 0.0]);
                if let Some(p) = partie(m, bras) {
                    p.x_rot += 0.4;
                }
            }
            for jambe in ["right_leg", "left_leg"] {
                decaler(m, jambe, [0.0, 0.2, 4.0]);
            }
        }
        "bras_croises" => {
            tourner(m, "right_arm", [-70.0, -40.0, 0.0]);
            tourner(m, "left_arm", [-70.0, 40.0, 0.0]);
        }
        "salut" => tourner(m, "right_arm", [-160.0, -10.0, -10.0]),
        "priere" => {
            tourner(m, "right_arm", [-55.0, -30.0, 0.0]);
            tourner(m, "left_arm", [-55.0, 30.0, 0.0]);
            pencher_tete(m, 20.0);
        }
        "priere_genoux" => {
            descendre(m, 10.0);
            tourner(m, "right_leg", [90.0, 0.0, 0.0]);
            tourner(m, "left_leg", [90.0, 0.0, 0.0]);
            tourner(m, "right_arm", [-55.0, -30.0, 0.0]);
            tourner(m, "left_arm", [-55.0, 30.0, 0.0]);
            pencher_tete(m, 25.0);
        }
        "mains_dans_le_dos" => {
            tourner(m, "right_arm", [30.0, 0.0, -12.0]);
            tourner(m, "left_arm", [30.0, 0.0, 12.0]);
        }
        "garde" => {
            tourner(m, "right_arm", [-85.0, 0.0, 0.0]);
            tourner(m, "left_arm", [-20.0, 10.0, 0.0]);
            tourner(m, "right_leg", [0.0, 0.0, 6.0]);
            tourner(m, "left_leg", [0.0, 0.0, -6.0]);
        }
        "pensif" => {
            tourner(m, "right_arm", [-130.0, -35.0, 0.0]);
            tourner(m, "left_arm", [-50.0, 35.0, 0.0]);
            pencher_tete(m, 10.0);
        }
        "adosse" => {
            tourner(m, "right_arm", [-70.0, -40.0, 0.0]);
            tourner(m, "left_arm", [-70.0, 40.0, 0.0]);
            tourner(m, "right_leg", [-10.0, 0.0, -8.0]);
            pencher_tete(m, -10.0);
        }
        "allonge" => allonger(m),
        "mort" => {
            allonger(m);
            tete_y(m, 50.0);
            tourner(m, "right_arm", [0.0, 0.0, 70.0]);
            tourner(m, "left_arm", [0.0, 0.0, -40.0]);
            tourner(m, "right_leg", [0.0, 0.0, 12.0]);
            tourner(m, "left_leg", [0.0, 0.0, -6.0]);
        }
        "mort_decapite" => {
            allonger(m);
            decaler(m, "head", [-14.0, 3.0, -1.0]);
            tete_y(m, 80.0);
            tourner(m, "right_arm", [0.0, 0.0, 30.0]);
            tourner(m, "left_arm", [0.0, 0.0, -30.0]);
        }
        "mort_bras_arrache" => {
            allonger(m);
            tete_y(m, -40.0);
            decaler(m, "right_arm", [-16.0, 6.0, 0.0]);
            tourner(m, "right_arm", [0.0, 0.0, 40.0]);
            tourner(m, "left_arm", [0.0, 0.0, -50.0]);
        }
        "mort_demembre" => {
            allonger(m);
            decaler(m, "head", [12.0, -4.0, -1.0]);
            tete_y(m, -80.0);
            decaler(m, "right_arm", [-16.0, 4.0, 0.0]);
            tourner(m, "right_arm", [0.0, 0.0, 60.0]);
            decaler(m, "left_leg", [10.0, 22.0, 0.0]);
            tourner(m, "left_leg", [0.0, 0.0, -35.0]);
        }
        "salut_anime" => tourner(
            m,
            "right_arm",
            [-150.0, 0.0, -(35.0 + 15.0 * vague(temps, 0.5))],
        ),
        "forgeron" => {
            let phase = (temps % 20.0) / 20.0;
            let angle = if phase < 0.75 {
                melanger(-40.0, -150.0, phase / 0.75)
            } else {
                melanger(-150.0, -40.0, (phase - 0.75) / 0.25)
            };
            tourner(m, "right_arm", [angle, 0.0, 0.0]);
            tourner(m, "left_arm", [-40.0, 10.0, 0.0]);
            pencher_tete(m, 20.0);
        }
        "balayer" => {
            let balancement = 30.0 * vague(temps, 0.15);
            tourner(m, "right_arm", [-50.0, balancement, 0.0]);
            tourner(m, "left_arm", [-50.0, balancement, 0.0]);
            pencher_tete(m, 15.0);
        }
        "applaudir" => {
            let rapprochement = 20.0 + 15.0 * vague(temps, 0.4).abs();
            tourner(m, "right_arm", [-70.0, -rapprochement, 0.0]);
            tourner(m, "left_arm", [-70.0, rapprochement, 0.0]);
        }
        "parler" => {
            tourner(
                m,
                "right_arm",
                [-30.0 + 15.0 * vague(temps, 0.12), 0.0, 10.0],
            );
            tourner(
                m,
                "left_arm",
                [-20.0 + 10.0 * vague(temps + 10.0, 0.09), 0.0, -8.0],
            );
            if let Some(p) = partie(m, "head") {
                p.y_rot += rad(8.0 * vague(temps, 0.07));
            }
        }
        _ => {}
    }
}

impl EntityRenderer for Corps {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(vivant) = &entity.living else {
            return Ok(());
        };
        let connue = APPARENCES.lock().unwrap().get(&entity.id).cloned();
        if let Some(a) = &connue
            && !a.peuple.is_empty()
            && crate::villageois::dessiner(
                draw,
                entity.id,
                (&a.peuple, a.graine, &a.metier),
                vivant.body_rot,
                (vivant.pose == mod_api::Pose::Sleeping)
                    .then_some(vivant.bed_orientation)
                    .flatten()
                    .map(|d| match d {
                        mod_api::Direction::South => 180.0,
                        mod_api::Direction::East => -90.0,
                        mod_api::Direction::West => 90.0,
                        _ => 0.0,
                    }),
                crate::allure::Mouvement {
                    temps: entity.age,
                    pas: vivant.walk_animation_pos,
                    vitesse: vivant.walk_animation_speed.min(1.0),
                    ..crate::allure::Mouvement::default()
                },
            )
        {
            return Ok(());
        }
        if connue.is_none()
            && sunrise_client::player_preview::drawing()
            && crate::allure::dessiner_moi(draw, vivant.body_rot, entity.age)
        {
            return Ok(());
        }
        if connue.is_none() && crate::allure::dessiner_apercu(draw, vivant.body_rot, entity.age) {
            return Ok(());
        }
        let (apparence, tenue) = match connue {
            Some(apparence) => {
                let tenue = TENUES
                    .lock()
                    .unwrap()
                    .get(&entity.id)
                    .cloned()
                    .unwrap_or_default();
                (apparence, tenue)
            }
            None => APERCU.lock().unwrap().clone().unwrap_or_else(|| {
                (
                    Apparence {
                        skin: SKINS
                            .first()
                            .map_or_else(String::new, |skin| skin.to_string()),
                        ..Apparence::default()
                    },
                    Tenue::default(),
                )
            }),
        };
        let mut modele = modele(apparence.fin);
        let pose = apparence.pose.as_str();
        let immobile = pose.starts_with("mort");
        let marche = vivant.walk_animation_pos;
        let vitesse = vivant.walk_animation_speed.min(1.0);
        let (balance, respire) = if immobile {
            (0.0, 0.0)
        } else {
            (
                (entity.age * 0.09).cos() * 0.05 + 0.05,
                (entity.age * 0.067).sin() * 0.05,
            )
        };
        let regard = REGARDS
            .lock()
            .unwrap()
            .get(&entity.id)
            .copied()
            .filter(|r| !r[0].is_nan() && !EN_PORTRAIT.load(std::sync::atomic::Ordering::Relaxed));
        let (lacet_tete, tangage_tete) = match regard {
            Some([lacet, tangage]) if apparence.regarde => {
                let relatif = ((lacet - vivant.body_rot + 540.0).rem_euclid(360.0) - 180.0)
                    .clamp(-75.0, 75.0);
                (relatif, tangage.clamp(-40.0, 40.0))
            }
            _ => (0.0, 0.0),
        };
        if let Some(p) = partie(&mut modele, "head") {
            p.x_rot = tangage_tete.to_radians();
            p.y_rot = lacet_tete.to_radians();
        }
        let angles = [
            (
                "right_arm",
                [
                    (marche * 0.6662 + PI).cos() * vitesse + respire,
                    0.0,
                    balance,
                ],
            ),
            (
                "left_arm",
                [(marche * 0.6662).cos() * vitesse - respire, 0.0, -balance],
            ),
            (
                "right_leg",
                [(marche * 0.6662).cos() * 1.4 * vitesse, 0.0, 0.0],
            ),
            (
                "left_leg",
                [(marche * 0.6662 + PI).cos() * 1.4 * vitesse, 0.0, 0.0],
            ),
        ];
        for (nom, [x, y, z]) in angles {
            if let Some(p) = partie(&mut modele, nom) {
                p.x_rot = x;
                p.y_rot = y;
                p.z_rot = z;
            }
        }
        poser(&mut modele, pose, entity.age);
        let echelle = if vivant.scale.is_finite() && vivant.scale > 0.0 {
            vivant.scale
        } else {
            1.0
        };
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - vivant.body_rot, [0.0; 3]);
        draw.scale([-echelle, -echelle, echelle]);
        draw.translate([0.0, -1.501, 0.0]);
        let texture = if apparence.skin.starts_with("http") {
            apparence.skin.clone()
        } else {
            format!("hystoria:entity/pnj/{}", apparence.skin)
        };
        draw.model_part(&modele, &texture, 0xFFFFFF);
        dessiner_armure(&mut modele, &tenue, draw);
        dessiner_mains(&mut modele, &tenue, draw);
        draw.pop();
        Ok(())
    }
}
