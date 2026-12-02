use mod_api::{
    BlockEntityDrawContext, CubeDeformation, CubeListBuilder, FrameModel, HumanoidPart,
    LayerDefinition, MeshDefinition, ModelPart, PartPose,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Allure {
    pub fin: bool,
    pub peau: u32,
    pub yeux: u32,
    pub cheveux: String,
    pub teinte_cheveux: u32,
    pub barbe: String,
    pub tenue: String,
    pub teinte_tenue: u32,
    pub teinte_bas: u32,
    pub poitrine: bool,
    pub pointes: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
pub struct Cube {
    pub de: [f32; 3],
    pub taille: [f32; 3],
    #[serde(default)]
    pub balance: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Mouvement {
    pub temps: f32,
    pub pas: f32,
    pub vitesse: f32,
    pub bascule: f32,
    pub rampe: f32,
    pub vrille: f32,
    pub lacet: f32,
    pub pivot: f32,
    pub grimpe: Option<f32>,
    pub rebond: Option<f32>,
    pub hisse: Option<f32>,
    pub allonge: bool,
    pub plonge: bool,
    pub ailes: bool,
    pub glisse: bool,
}

impl Default for Allure {
    fn default() -> Self {
        Allure {
            fin: false,
            peau: 0xE8B892,
            yeux: 0x6B4A2B,
            cheveux: "courts".to_string(),
            teinte_cheveux: 0x3B2A1E,
            barbe: "aucune".to_string(),
            tenue: "paysan".to_string(),
            teinte_tenue: 0xB89A5E,
            teinte_bas: 0x5A3A28,
            poitrine: false,
            pointes: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Vu {
    pub entite: u32,
    #[serde(default)]
    pub uuid: String,
    pub nom: String,
    #[serde(default)]
    pub connu: bool,
    pub allure: Option<Allure>,
    pub taille: f32,
    pub largeur: f32,
    pub oreilles: bool,
    #[serde(default)]
    pub visage: String,
    #[serde(default)]
    pub armure: Vec<String>,
    #[serde(default)]
    pub ecu: String,
}

pub static VUS: LazyLock<Mutex<HashMap<u32, Vu>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static MODELES: LazyLock<Mutex<HashMap<(bool, u8, bool, bool), ModelPart>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static PIECES: LazyLock<Mutex<HashMap<(String, bool), (ModelPart, Vec<(String, f32)>)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static STYLES: LazyLock<HashMap<String, (Option<String>, Vec<Cube>)>> = LazyLock::new(|| {
    let donnees = crate::personnage::donnees();
    let mut styles = HashMap::new();
    for (genre, liste) in [("cheveux", donnees.cheveux), ("barbe", donnees.barbes)] {
        for choix in liste {
            styles.insert(format!("{genre}/{}", choix.id), (choix.peint, choix.cubes));
        }
    }
    styles
});
static ARMURES: LazyLock<Mutex<HashMap<(bool, bool, bool), ModelPart>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
const PORTEES: [&[&str]; 4] = [
    &["head"],
    &["body", "right_arm", "left_arm"],
    &["body", "right_leg", "left_leg"],
    &["right_leg", "left_leg"],
];
static APERCU: Mutex<Option<(Allure, f32, f32, bool, String)>> = Mutex::new(None);

pub fn vu(entite: u32) -> Option<Vu> {
    VUS.lock().unwrap().get(&entite).cloned()
}

pub fn couleur(texte: &str) -> u32 {
    u32::from_str_radix(texte.trim_start_matches('#'), 16).unwrap_or(0xFFFFFF)
}

const PARTIES: [(HumanoidPart, &str); 6] = [
    (HumanoidPart::Head, "head"),
    (HumanoidPart::Body, "body"),
    (HumanoidPart::RightArm, "right_arm"),
    (HumanoidPart::LeftArm, "left_arm"),
    (HumanoidPart::RightLeg, "right_leg"),
    (HumanoidPart::LeftLeg, "left_leg"),
];

fn construire(fin: bool, niveau: u8, oreilles: bool, poitrine: bool) -> ModelPart {
    let g = f32::from(niveau) * 0.03;
    let interne = CubeDeformation::new(g);
    let couche = CubeDeformation::new(0.25 + g);
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let mut tete_cubes = CubeListBuilder::create().tex_offs(0, 0).add_box_with(
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        interne,
    );
    if oreilles {
        tete_cubes = tete_cubes
            .tex_offs(56, 16)
            .add_box_with([-5.0, -6.0, -0.5], [1.0, 3.0, 1.0], interne)
            .tex_offs(56, 20)
            .add_box_with([-5.5, -7.0, -0.5], [1.0, 1.0, 1.0], interne)
            .tex_offs(56, 16)
            .mirror()
            .add_box_with([4.0, -6.0, -0.5], [1.0, 3.0, 1.0], interne)
            .tex_offs(56, 20)
            .add_box_with([4.5, -7.0, -0.5], [1.0, 1.0, 1.0], interne);
    }
    let tete = maillage.add_or_replace_child(racine, "head", tete_cubes, PartPose::ZERO);
    maillage.add_or_replace_child(
        tete,
        "hat",
        CubeListBuilder::create().tex_offs(32, 0).add_box_with(
            [-4.0, -8.0, -4.0],
            [8.0, 8.0, 8.0],
            CubeDeformation::new(0.5 + g),
        ),
        PartPose::ZERO,
    );
    let corps = maillage.add_or_replace_child(
        racine,
        "body",
        CubeListBuilder::create().tex_offs(16, 16).add_box_with(
            [-4.0, 0.0, -2.0],
            [8.0, 12.0, 4.0],
            interne,
        ),
        PartPose::ZERO,
    );
    if poitrine {
        maillage.add_or_replace_child(
            corps,
            "poitrine",
            CubeListBuilder::create().tex_offs(18, 18).add_box_with(
                [-4.0, 0.0, -2.0],
                [8.0, 4.0, 2.0],
                interne,
            ),
            PartPose::offset_and_rotation(0.0, 2.0, -1.6, -0.3, 0.0, 0.0),
        );
    }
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
        CubeListBuilder::create().tex_offs(40, 16).add_box_with(
            [droite_x, -2.0, -2.0],
            [largeur, 12.0, 4.0],
            interne,
        ),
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
        CubeListBuilder::create().tex_offs(32, 48).add_box_with(
            [-1.0, -2.0, -2.0],
            [largeur, 12.0, 4.0],
            interne,
        ),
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
        CubeListBuilder::create().tex_offs(0, 16).add_box_with(
            [-2.0, 0.0, -2.0],
            [4.0, 12.0, 4.0],
            interne,
        ),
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
        CubeListBuilder::create().tex_offs(16, 48).add_box_with(
            [-2.0, 0.0, -2.0],
            [4.0, 12.0, 4.0],
            interne,
        ),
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

fn construire_armure(fin: bool, jambieres: bool, poitrine: bool) -> ModelPart {
    let d = CubeDeformation::new(if jambieres { 0.5 } else { 1.0 });
    let hauteur_bras = if fin { 2.5 } else { 2.0 };
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    maillage.add_or_replace_child(
        racine,
        "head",
        CubeListBuilder::create().tex_offs(0, 0).add_box_with(
            [-4.0, -8.0, -4.0],
            [8.0, 8.0, 8.0],
            d,
        ),
        PartPose::ZERO,
    );
    let corps = maillage.add_or_replace_child(
        racine,
        "body",
        CubeListBuilder::create().tex_offs(16, 16).add_box_with(
            [-4.0, 0.0, -2.0],
            [8.0, 12.0, 4.0],
            d,
        ),
        PartPose::ZERO,
    );
    if poitrine && !jambieres {
        maillage.add_or_replace_child(
            corps,
            "poitrine",
            CubeListBuilder::create().tex_offs(20, 20).add_box_with(
                [-4.0, 0.0, -2.0],
                [8.0, 4.0, 2.0],
                d,
            ),
            PartPose::offset_and_rotation(0.0, 2.0, -1.6, -0.3, 0.0, 0.0),
        );
    }
    let (largeur, droite_x) = if fin { (3.0, -2.0) } else { (4.0, -3.0) };
    maillage.add_or_replace_child(
        racine,
        "right_arm",
        CubeListBuilder::create().tex_offs(40, 16).add_box_with(
            [droite_x, -2.0, -2.0],
            [largeur, 12.0, 4.0],
            d,
        ),
        PartPose::offset(-5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "left_arm",
        CubeListBuilder::create()
            .tex_offs(40, 16)
            .mirror()
            .add_box_with([-1.0, -2.0, -2.0], [largeur, 12.0, 4.0], d),
        PartPose::offset(5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "right_leg",
        CubeListBuilder::create().tex_offs(0, 16).add_box_with(
            [-2.0, 0.0, -2.0],
            [4.0, 12.0, 4.0],
            d,
        ),
        PartPose::offset(-1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "left_leg",
        CubeListBuilder::create()
            .tex_offs(0, 16)
            .mirror()
            .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], d),
        PartPose::offset(1.9, 12.0, 0.0),
    );
    LayerDefinition::create(maillage, 64, 32).bake_root()
}

pub(crate) fn texture_armure(id: &str, rang: usize) -> Option<(String, u32)> {
    let (espace, nom) = id.split_once(':')?;
    let (matiere, piece) = if espace == "hystoria" {
        let (p, m) = nom.split_once('_')?;
        (m, p)
    } else {
        nom.rsplit_once('_')?
    };
    let attendu = [
        ["helmet", "casque"],
        ["chestplate", "plastron"],
        ["leggings", "jambieres"],
        ["boots", "bottes"],
    ][rang];
    if !attendu.contains(&piece) {
        return None;
    }
    let matiere = match (matiere, piece) {
        ("golden", _) => "gold",
        ("turtle", "helmet") => "turtle_scute",
        (m, _) => m,
    };
    let dossier = if rang == 2 {
        "humanoid_leggings"
    } else {
        "humanoid"
    };
    let teinte = if matiere == "leather" {
        0xA06540
    } else {
        0xFFFFFF
    };
    let chemin = format!("entity/equipment/{dossier}/{matiere}");
    Some((
        if espace == "minecraft" {
            chemin
        } else {
            format!("{espace}:{chemin}")
        },
        teinte,
    ))
}

fn casque(vu: &Vu) -> bool {
    vu.armure
        .first()
        .is_some_and(|id| !id.is_empty() && texture_armure(id, 0).is_some())
}

fn dessiner_armure(
    draw: &mut dyn BlockEntityDrawContext,
    vu: &Vu,
    fin: bool,
    poitrine: bool,
    parties: Option<&dyn FrameModel>,
    temps: f32,
    g: Option<Geste>,
) {
    for (rang, id) in vu.armure.iter().enumerate().take(4) {
        let Some((texture, teinte)) = texture_armure(id, rang) else {
            continue;
        };
        let mut m = ARMURES
            .lock()
            .unwrap()
            .entry((fin, rang == 2, poitrine))
            .or_insert_with(|| construire_armure(fin, rang == 2, poitrine))
            .clone();
        match parties {
            Some(parties) => poser(&mut m, parties),
            None => repos(&mut m, temps),
        }
        geste(&mut m, g);
        for (_, nom) in PARTIES {
            if let Some(partie) = m.get_child_mut(nom) {
                partie.visible = PORTEES[rang].contains(&nom);
            }
        }
        draw.model_part(&m, &texture, teinte);
    }
}

fn modele(fin: bool, niveau: u8, oreilles: bool, poitrine: bool) -> ModelPart {
    MODELES
        .lock()
        .unwrap()
        .entry((fin, niveau, oreilles, poitrine))
        .or_insert_with(|| construire(fin, niveau, oreilles, poitrine))
        .clone()
}

fn construire_pieces(cubes: &[Cube], casque: bool) -> (ModelPart, Vec<(String, f32)>) {
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let tete =
        maillage.add_or_replace_child(racine, "head", CubeListBuilder::create(), PartPose::ZERO);
    let mut balances = Vec::new();
    for (rang, cube) in cubes.iter().enumerate() {
        let nom = format!("p{rang}");
        let [x, mut y, z] = cube.de;
        let [l, mut h, p] = cube.taille;
        if casque && y < 1.0 {
            if y + h <= 1.0 {
                continue;
            }
            h -= 1.0 - y;
            y = 1.0;
        }
        let pivot = [x + l / 2.0, y, z + p / 2.0];
        maillage.add_or_replace_child(
            tete,
            &nom,
            CubeListBuilder::create()
                .tex_offs(0, 0)
                .add_box([-l / 2.0, 0.0, -p / 2.0], [l, h, p]),
            PartPose::offset(pivot[0], pivot[1], pivot[2]),
        );
        if cube.balance != 0.0 {
            balances.push((nom, cube.balance));
        }
    }
    (
        LayerDefinition::create(maillage, 64, 64).bake_root(),
        balances,
    )
}

fn pieces(cle: &str, casque: bool) -> Option<(ModelPart, Vec<(String, f32)>)> {
    let (_, cubes) = STYLES.get(cle)?;
    if cubes.is_empty() {
        return None;
    }
    Some(
        PIECES
            .lock()
            .unwrap()
            .entry((cle.to_string(), casque))
            .or_insert_with(|| construire_pieces(cubes, casque))
            .clone(),
    )
}

fn peint(cle: &str) -> Option<String> {
    STYLES.get(cle).and_then(|(peint, _)| peint.clone())
}

pub fn couches(allure: &Allure) -> Vec<(String, u32)> {
    let mut liste = vec![
        ("hystoria:entity/corps/peau".to_string(), allure.peau),
        ("hystoria:entity/corps/visage".to_string(), 0xFFFFFF),
        ("hystoria:entity/corps/yeux".to_string(), allure.yeux),
        (
            "hystoria:entity/corps/sourcils".to_string(),
            allure.teinte_cheveux,
        ),
    ];
    liste.push((
        format!("hystoria:entity/corps/tenue/{}_bas", allure.tenue),
        allure.teinte_bas,
    ));
    liste.push((
        format!("hystoria:entity/corps/tenue/{}_details", allure.tenue),
        0xFFFFFF,
    ));
    liste.push((
        format!("hystoria:entity/corps/tenue/{}", allure.tenue),
        allure.teinte_tenue,
    ));
    for genre in ["barbe", "cheveux"] {
        let style = if genre == "barbe" {
            &allure.barbe
        } else {
            &allure.cheveux
        };
        if let Some(texture) = peint(&format!("{genre}/{style}")) {
            liste.push((
                format!("hystoria:entity/corps/{genre}/{texture}"),
                allure.teinte_cheveux,
            ));
            if let Some(pointes) = allure.pointes {
                liste.push((
                    format!("hystoria:entity/corps/{genre}/{texture}_degrade"),
                    pointes,
                ));
            }
        }
    }
    liste
}

fn poser(modele: &mut ModelPart, parties: &dyn FrameModel) {
    for (_, nom) in PARTIES {
        let (Some(source), Some(cible)) = (parties.part(nom), modele.get_child_mut(nom)) else {
            continue;
        };
        let [x, y, z, xr, yr, zr, xs, ys, zs] = *source.local_pose;
        (cible.x, cible.y, cible.z) = (x, y, z);
        (cible.x_rot, cible.y_rot, cible.z_rot) = (xr, yr, zr);
        (cible.x_scale, cible.y_scale, cible.z_scale) = (xs, ys, zs);
    }
}

fn agripper(modele: &mut ModelPart, phase: f32) {
    let o = phase.sin();
    for (nom, x, z) in [
        ("right_arm", -2.75 + 0.45 * o, 0.12),
        ("left_arm", -2.75 - 0.45 * o, -0.12),
        ("right_leg", -0.35 - 0.4 * o, 0.0),
        ("left_leg", -0.35 + 0.4 * o, 0.0),
    ] {
        if let Some(p) = modele.get_child_mut(nom) {
            p.x_rot = x;
            p.y_rot = 0.0;
            p.z_rot = z;
        }
    }
}

#[derive(Clone, Copy)]
enum Geste {
    Plonge,
    Glisse,
    Hisse(f32),
    Rampe(f32),
    Grimpe(f32),
    Rebond(f32),
}

fn geste(modele: &mut ModelPart, g: Option<Geste>) {
    match g {
        Some(Geste::Grimpe(phase)) => agripper(modele, phase),
        Some(Geste::Glisse) => {
            for (nom, x, z) in [
                ("right_leg", -1.35, 0.1),
                ("left_leg", -0.55, -0.05),
                ("right_arm", 0.55, 0.45),
                ("left_arm", -1.1, -0.35),
                ("body", 0.0, 0.0),
                ("head", 0.5, 0.0),
            ] {
                if let Some(p) = modele.get_child_mut(nom) {
                    p.x_rot = x;
                    p.y_rot = 0.0;
                    p.z_rot = z;
                    if matches!(nom, "right_leg" | "left_leg") {
                        (p.y, p.z) = (12.0, 0.1);
                    } else if nom == "head" || nom == "body" {
                        p.y = 0.0;
                    } else {
                        p.y = 2.0;
                    }
                }
            }
        }
        Some(Geste::Plonge) => {
            for (nom, x, z) in [
                ("right_arm", -3.05, 0.12),
                ("left_arm", -3.05, -0.12),
                ("right_leg", 0.05, 0.02),
                ("left_leg", 0.05, -0.02),
                ("body", 0.0, 0.0),
                ("head", -0.25, 0.0),
            ] {
                if let Some(p) = modele.get_child_mut(nom) {
                    p.x_rot = x;
                    p.y_rot = 0.0;
                    p.z_rot = z;
                }
            }
        }
        Some(Geste::Hisse(t)) => {
            let (bras, ouvert, jambe_d, jambe_g, buste) = if t < 0.3 {
                let k = t / 0.3;
                (-3.0 * k, 0.25 * k, 0.0, 0.0, 0.0)
            } else if t < 0.75 {
                let u = (t - 0.3) / 0.45;
                (-3.0 + 2.6 * u, 0.25 + 0.2 * u, -1.3 * u, 0.3 * u, 0.3 * u)
            } else {
                let w = (t - 0.75) / 0.25;
                (
                    -0.4 + 0.4 * w,
                    0.45 * (1.0 - w),
                    -1.3 * (1.0 - w),
                    0.3 * (1.0 - w),
                    0.3 * (1.0 - w),
                )
            };
            for (nom, x, z) in [
                ("right_arm", bras, ouvert),
                ("left_arm", bras, -ouvert),
                ("right_leg", jambe_d, 0.0),
                ("left_leg", jambe_g, 0.0),
                ("body", buste, 0.0),
            ] {
                if let Some(p) = modele.get_child_mut(nom) {
                    p.x_rot = x;
                    p.y_rot = 0.0;
                    p.z_rot = z;
                }
            }
        }
        Some(Geste::Rampe(pas)) => {
            let o = (pas * 0.6).sin();
            for (nom, y, z, xr, zr) in [
                ("head", 0.0, 0.0, -0.9, 0.0),
                ("body", 0.0, 0.0, 0.0, 0.0),
                ("right_arm", 2.0, 0.0, -2.9 + 0.35 * o, 0.2),
                ("left_arm", 2.0, 0.0, -2.9 - 0.35 * o, -0.2),
                ("right_leg", 12.0, 0.1, 0.25 * o, 0.05),
                ("left_leg", 12.0, 0.1, -0.25 * o, -0.05),
            ] {
                if let Some(p) = modele.get_child_mut(nom) {
                    (p.y, p.z, p.x_rot, p.z_rot) = (y, z, xr, zr);
                    if nom != "head" {
                        p.y_rot = 0.0;
                    }
                }
            }
        }
        Some(Geste::Rebond(t)) => {
            let k = (t * std::f32::consts::PI).sin();
            for (nom, x, z) in [
                ("right_arm", -1.9 * k, 0.9 * k),
                ("left_arm", -1.9 * k, -0.9 * k),
                ("right_leg", 1.0 * k, 0.15 * k),
                ("left_leg", -0.9 * k, -0.15 * k),
            ] {
                if let Some(p) = modele.get_child_mut(nom) {
                    p.x_rot = x;
                    p.z_rot = z;
                }
            }
        }
        None => {}
    }
}

thread_local! {
    pub static MARCHE: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

fn repos(modele: &mut ModelPart, temps: f32) {
    let balance = (temps * 0.09).cos() * 0.05 + 0.05;
    let respire = (temps * 0.067).sin() * 0.05;
    let (pas, vitesse) = MARCHE.get().unwrap_or((0.0, 0.0));
    let phase = pas * 0.6662;
    let bras_d = phase.cos() * -vitesse;
    let jambe = phase.cos() * 1.4 * vitesse;
    if let Some(bras) = modele.get_child_mut("right_arm") {
        bras.x_rot = respire + bras_d;
        bras.z_rot = balance;
    }
    if let Some(bras) = modele.get_child_mut("left_arm") {
        bras.x_rot = -respire - bras_d;
        bras.z_rot = -balance;
    }
    if let Some(p) = modele.get_child_mut("right_leg") {
        p.x_rot = jambe;
    }
    if let Some(p) = modele.get_child_mut("left_leg") {
        p.x_rot = -jambe;
    }
}

fn montrer(modele: &mut ModelPart, seul: Option<&str>) {
    for (_, nom) in PARTIES {
        if let Some(partie) = modele.get_child_mut(nom) {
            partie.visible = seul.is_none_or(|garde| garde == nom);
        }
    }
}

pub struct Trait {
    pub texture: &'static str,
    pub taille: [u32; 2],
    pub cubes: &'static [([i32; 2], [f32; 3], [f32; 3])],
}

pub const TRAIT_ORC: Trait = Trait {
    texture: "hystoria:entity/corps/defenses",
    taille: [16, 16],
    cubes: &[
        ([0, 0], [-2.6, -2.6, -4.7], [1.0, 2.0, 1.0]),
        ([4, 0], [1.6, -2.6, -4.7], [1.0, 2.0, 1.0]),
        ([0, 3], [-2.4, -3.4, -4.55], [0.6, 0.8, 0.6]),
        ([4, 3], [1.8, -3.4, -4.55], [0.6, 0.8, 0.6]),
    ],
};

pub const TRAIT_NAIN: Trait = Trait {
    texture: "hystoria:entity/corps/peau",
    taille: [64, 64],
    cubes: &[
        ([11, 12], [-1.0, -4.0, -4.9], [2.0, 2.0, 1.0]),
        ([11, 12], [-0.5, -4.6, -4.6], [1.0, 1.0, 0.6]),
    ],
};

pub fn trait_de(visage: &str) -> Option<&'static Trait> {
    match visage {
        "orc" => Some(&TRAIT_ORC),
        "nain" => Some(&TRAIT_NAIN),
        _ => None,
    }
}

fn construire_trait(t: &Trait) -> ModelPart {
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let mut cubes = CubeListBuilder::create();
    for (uv, de, taille) in t.cubes {
        cubes = cubes.tex_offs(uv[0], uv[1]).add_box(*de, *taille);
    }
    maillage.add_or_replace_child(racine, "head", cubes, PartPose::ZERO);
    LayerDefinition::create(maillage, t.taille[0], t.taille[1]).bake_root()
}

static DEFENSES: LazyLock<ModelPart> = LazyLock::new(|| construire_trait(&TRAIT_ORC));

static ELYTRES: LazyLock<ModelPart> = LazyLock::new(|| {
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let d = CubeDeformation::new(1.0);
    maillage.add_or_replace_child(
        racine,
        "left_wing",
        CubeListBuilder::create().tex_offs(22, 0).add_box_with(
            [-10.0, 0.0, 0.0],
            [10.0, 20.0, 2.0],
            d,
        ),
        PartPose::offset(5.0, 0.0, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "right_wing",
        CubeListBuilder::create()
            .tex_offs(22, 0)
            .mirror()
            .add_box_with([0.0, 0.0, 0.0], [10.0, 20.0, 2.0], d),
        PartPose::offset(-5.0, 0.0, 0.0),
    );
    LayerDefinition::create(maillage, 64, 32).bake_root()
});

fn dessiner_elytres(draw: &mut dyn BlockEntityDrawContext, ouvertes: bool) {
    let mut m = ELYTRES.clone();
    let (x, z) = if ouvertes {
        (0.349_065_84, -std::f32::consts::FRAC_PI_2)
    } else {
        (0.261_799_4, -0.261_799_4)
    };
    for (nom, signe) in [("left_wing", 1.0), ("right_wing", -1.0)] {
        if let Some(aile) = m.get_child_mut(nom) {
            aile.z = 2.0;
            aile.x_rot = x;
            aile.z_rot = z * signe;
        }
    }
    draw.model_part(&m, "entity/equipment/wings/elytra", 0xFFFFFF);
}

static NEZ_NAIN: LazyLock<ModelPart> = LazyLock::new(|| construire_trait(&TRAIT_NAIN));

fn dessiner_traits(
    draw: &mut dyn BlockEntityDrawContext,
    allure: &Allure,
    visage: &str,
    parties: Option<&dyn FrameModel>,
    g: Option<Geste>,
) {
    let (modele, texture, teinte) = match visage {
        "orc" => (&*DEFENSES, TRAIT_ORC.texture, 0xFFFFFF),
        "nain" => (&*NEZ_NAIN, TRAIT_NAIN.texture, allure.peau),
        _ => return,
    };
    let mut m = modele.clone();
    if let Some(parties) = parties {
        poser(&mut m, parties);
    }
    geste(&mut m, g);
    draw.model_part(&m, texture, teinte);
}

fn dessiner_pieces(
    draw: &mut dyn BlockEntityDrawContext,
    allure: &Allure,
    parties: Option<&dyn FrameModel>,
    mouvement: Mouvement,
    casque: bool,
    g: Option<Geste>,
) {
    let elan = mouvement.vitesse.min(1.0) * 0.5 * (mouvement.pas * 0.6662).sin().abs()
        + 0.06 * (mouvement.temps * 0.09).sin()
        + mouvement.vitesse.min(1.0) * 0.3;
    for cle in [
        format!("barbe/{}", allure.barbe),
        format!("cheveux/{}", allure.cheveux),
    ] {
        let Some((mut m, balances)) = pieces(&cle, casque && cle.starts_with("cheveux/")) else {
            continue;
        };
        if let Some(parties) = parties {
            poser(&mut m, parties);
        }
        geste(&mut m, g);
        let tangage = m.get_child_mut("head").map_or(0.0, |tete| tete.x_rot);
        if let Some(tete) = m.get_child_mut("head") {
            for (nom, amplitude) in &balances {
                if let Some(piece) = tete.get_child_mut(nom) {
                    piece.x_rot = amplitude * elan - tangage * amplitude.abs().min(1.0);
                }
            }
        }
        draw.model_part(&m, "hystoria:entity/corps/meches", allure.teinte_cheveux);
        if let Some(pointes) = allure.pointes {
            draw.push();
            draw.scale([1.004, 1.004, 1.004]);
            draw.model_part(&m, "hystoria:entity/corps/meches_degrade", pointes);
            draw.pop();
        }
    }
}

pub fn couches_visage(allure: &Allure, visage: &str) -> Vec<(String, u32)> {
    couches(allure)
        .into_iter()
        .map(|(mut texture, teinte)| {
            if !visage.is_empty() && texture == "hystoria:entity/corps/visage" {
                texture = format!("hystoria:entity/corps/visage_{visage}");
            }
            if matches!(visage, "nain" | "elfe") && texture == "hystoria:entity/corps/sourcils" {
                texture = format!("hystoria:entity/corps/sourcils_{visage}");
            }
            (texture, teinte)
        })
        .collect()
}

fn dessiner_couches(
    draw: &mut dyn BlockEntityDrawContext,
    allure: &Allure,
    oreilles: bool,
    visage: &str,
    parties: Option<&dyn FrameModel>,
    temps: f32,
    seul: Option<&str>,
    g: Option<Geste>,
) {
    for (niveau, (texture, teinte)) in couches_visage(allure, visage).into_iter().enumerate() {
        let mut m = modele(
            allure.fin,
            niveau as u8,
            oreilles,
            allure.poitrine && seul.is_none(),
        );
        match parties {
            Some(parties) => poser(&mut m, parties),
            None if seul.is_none() => repos(&mut m, temps),
            None => {}
        }
        geste(&mut m, g);
        montrer(&mut m, seul);
        if let Some(nom) = seul
            && let Some(bras) = m.get_child_mut(nom)
        {
            bras.z_rot = if nom == "left_arm" { -0.1 } else { 0.1 };
        }
        draw.model_part(&m, &texture, teinte);
    }
}

static POSTURES: LazyLock<Mutex<HashMap<u32, glam::Mat4>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn posture(mouvement: &Mouvement, taille: f32, largeur: f32) -> glam::Mat4 {
    let echelle = glam::Mat4::from_scale(glam::Vec3::new(largeur, taille, largeur));
    if mouvement.bascule == 0.0
        && mouvement.vrille == 0.0
        && mouvement.rampe == 0.0
        && mouvement.lacet == 0.0
    {
        return echelle;
    }
    let demi = glam::Mat4::from_rotation_y(std::f32::consts::PI);
    let pivot = glam::Vec3::new(0.0, mouvement.pivot, 0.0);
    demi * glam::Mat4::from_rotation_y(mouvement.lacet.to_radians())
        * glam::Mat4::from_translation(pivot)
        * glam::Mat4::from_rotation_x(mouvement.bascule.to_radians())
        * glam::Mat4::from_translation(-pivot)
        * glam::Mat4::from_rotation_y(mouvement.vrille.to_radians())
        * glam::Mat4::from_translation(glam::Vec3::new(
            0.0,
            -mouvement.rampe,
            0.3 * mouvement.rampe,
        ))
        * echelle
        * demi.inverse()
}

pub fn dessiner_joueur(
    draw: &mut dyn BlockEntityDrawContext,
    vu: &Vu,
    allure: &Allure,
    parties: Option<&dyn FrameModel>,
    mouvement: Mouvement,
) {
    let taille = if vu.taille > 0.0 { vu.taille } else { 1.0 };
    let largeur = if vu.largeur > 0.0 { vu.largeur } else { 1.0 };
    POSTURES
        .lock()
        .unwrap()
        .insert(vu.entite, posture(&mouvement, taille, largeur));
    draw.push();
    if mouvement.bascule != 0.0
        || mouvement.vrille != 0.0
        || mouvement.rampe != 0.0
        || mouvement.lacet != 0.0
    {
        draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], mouvement.lacet, [0.0; 3]);
        draw.rotate_about(
            [1.0, 0.0, 0.0],
            mouvement.bascule,
            [0.0, mouvement.pivot, 0.0],
        );
        draw.rotate_about([0.0, 1.0, 0.0], mouvement.vrille, [0.0; 3]);
        draw.translate([0.0, -mouvement.rampe, 0.3 * mouvement.rampe]);
        draw.scale([-largeur * taille, -taille, largeur * taille]);
    } else {
        draw.scale([largeur * taille, -taille, -largeur * taille]);
    }
    draw.translate([0.0, -1.501, 0.0]);
    let g = if mouvement.plonge {
        Some(Geste::Plonge)
    } else if mouvement.glisse {
        Some(Geste::Glisse)
    } else if mouvement.allonge {
        Some(Geste::Rampe(mouvement.pas))
    } else {
        mouvement
            .hisse
            .map(Geste::Hisse)
            .or(mouvement.rebond.map(Geste::Rebond))
            .or(mouvement.grimpe.map(Geste::Grimpe))
    };
    let casque = casque(vu);
    dessiner_couches(
        draw,
        allure,
        vu.oreilles && !casque,
        &vu.visage,
        parties,
        mouvement.temps,
        None,
        g,
    );
    if !casque || vu.visage == "orc" {
        dessiner_traits(draw, allure, &vu.visage, parties, g);
    }
    if vu.armure.get(1).is_some_and(|id| id == "minecraft:elytra") {
        dessiner_elytres(draw, mouvement.ailes);
    }
    dessiner_armure(
        draw,
        vu,
        allure.fin,
        allure.poitrine,
        parties,
        mouvement.temps,
        g,
    );
    dessiner_pieces(draw, allure, parties, mouvement, casque, g);
    draw.pop();
}

pub fn dessiner_bras(draw: &mut dyn BlockEntityDrawContext, allure: &Allure, gauche: bool) {
    let nom = if gauche { "left_arm" } else { "right_arm" };
    dessiner_couches(draw, allure, false, "", None, 0.0, Some(nom), None);
}

static MOI: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

pub fn suivre_moi(host: &dyn mod_api::ClientHost) {
    let id = host.local_player().map_or(u32::MAX, |j| j.entity().id());
    MOI.store(id, std::sync::atomic::Ordering::Relaxed);
}

pub fn dessiner_moi(draw: &mut dyn BlockEntityDrawContext, angle: f32, temps: f32) -> bool {
    let Some(vu) = vu(MOI.load(std::sync::atomic::Ordering::Relaxed)) else {
        return false;
    };
    let Some(allure) = vu.allure.clone() else {
        return false;
    };
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], -angle, [0.0; 3]);
    dessiner_joueur(
        draw,
        &vu,
        &allure,
        None,
        Mouvement {
            temps,
            ..Mouvement::default()
        },
    );
    draw.pop();
    true
}

pub fn montrer_apercu(apercu: Option<(Allure, f32, f32, bool, String)>) {
    *APERCU.lock().unwrap() = apercu;
}

pub fn dessiner_apercu(draw: &mut dyn BlockEntityDrawContext, angle: f32, temps: f32) -> bool {
    let Some((allure, taille, largeur, oreilles, visage)) = APERCU.lock().unwrap().clone() else {
        return false;
    };
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], 180.0 - angle, [0.0; 3]);
    draw.scale([-largeur * taille, -taille, largeur * taille]);
    draw.translate([0.0, -1.501, 0.0]);
    dessiner_couches(draw, &allure, oreilles, &visage, None, temps, None, None);
    dessiner_traits(draw, &allure, &visage, None, None);
    dessiner_pieces(
        draw,
        &allure,
        None,
        Mouvement {
            temps,
            ..Mouvement::default()
        },
        false,
        None,
    );
    draw.pop();
    true
}

#[derive(Default)]
struct Bascule {
    age: f32,
    plonge: Option<f32>,
    dernier: f32,
    sortie: Option<(f32, f32)>,
    glisse: f32,
    vol: f32,
    elan: f32,
    nage: f32,
    rampe: f32,
}

static BASCULES: LazyLock<Mutex<HashMap<u32, Bascule>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Clone, Copy, Default)]
pub struct Inclinaison {
    pub bascule: f32,
    pub rampe: f32,
    pub vrille: f32,
    pub lacet: f32,
    pub pivot: f32,
}

fn lisser(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn inclinaison(host: &dyn mod_api::ClientHost, joueur: &mod_api::MobRender<'_>) -> Inclinaison {
    let entite = host.entity(joueur.id);
    let pose = entite.and_then(|e| e.pose(host)).unwrap_or("standing");
    let dans_eau = entite.and_then(|e| e.is_in_water(host)).unwrap_or(false);
    let mut bascules = BASCULES.lock().unwrap();
    if bascules.len() > 128 {
        bascules.clear();
    }
    let b = bascules.entry(joueur.id).or_default();
    let dt = if b.age > 0.0 {
        (joueur.age - b.age).clamp(0.0, 2.0)
    } else {
        0.0
    };
    b.age = joueur.age;
    if crate::ramper::plonge(joueur.id) {
        let debut = *b.plonge.get_or_insert(joueur.age);
        b.dernier = -(15.0 + 165.0 * lisser((joueur.age - debut) / 16.0));
        b.elan = 0.0;
        b.nage = 0.0;
        b.sortie = None;
        return Inclinaison {
            bascule: b.dernier,
            pivot: 0.9,
            ..Default::default()
        };
    }
    if b.plonge.take().is_some() {
        b.sortie = Some((joueur.age, b.dernier));
    }
    let glisse = crate::ramper::glisse(joueur.id);
    b.glisse += ((if glisse { 1.0 } else { 0.0 }) - b.glisse).clamp(-0.25 * dt, 0.35 * dt);
    let vole = pose == "fall_flying";
    if vole {
        b.vol += dt;
        b.elan = (b.vol * b.vol / 100.0).min(1.0);
    } else {
        b.vol = 0.0;
        b.elan = (b.elan - 0.15 * dt).max(0.0);
    }
    let nage = if pose == "swimming"
        || (pose == "crouching" && crate::ramper::rampe(joueur.id) && !glisse)
    {
        1.0
    } else {
        0.0
    };
    b.nage += (nage - b.nage).clamp(-0.09 * dt, 0.09 * dt);
    b.rampe += (nage - b.rampe).clamp(-0.15 * dt, 0.15 * dt);
    let mut r = Inclinaison::default();
    if b.elan > 0.0 {
        let mut vrille = 0.0;
        if let Some(e) = entite
            && let (Some(v), Some(o)) = (e.velocity(host), e.view_vector(host))
        {
            let d = v[0] * v[0] + v[2] * v[2];
            let q = o[0] * o[0] + o[2] * o[2];
            if d > 0.0 && q > 0.0 {
                let l = ((v[0] * o[0] + v[2] * o[2]) / (d * q).sqrt()).clamp(-1.0, 1.0);
                let m = v[0] * o[2] - v[2] * o[0];
                vrille = (m.signum() * l.acos()).to_degrees() as f32;
            }
        }
        r = Inclinaison {
            bascule: b.elan * (-90.0 - joueur.pitch),
            vrille: if vole { vrille } else { 0.0 },
            ..Default::default()
        };
    } else if b.glisse > 0.0 {
        let g = lisser(b.glisse);
        r = Inclinaison {
            bascule: 68.0 * g,
            lacet: 28.0 * g,
            ..Default::default()
        };
    } else if b.nage > 0.0 {
        let cible = if dans_eau {
            -90.0 - joueur.pitch
        } else {
            -90.0
        };
        r = Inclinaison {
            bascule: b.nage * cible,
            rampe: b.rampe,
            ..Default::default()
        };
    }
    if let Some((debut, angle)) = b.sortie {
        let t = (joueur.age - debut) / 18.0;
        if t >= 1.0 {
            b.sortie = None;
        } else {
            let s = lisser(t);
            r.bascule = angle + (r.bascule - angle) * s;
            r.pivot = 0.9 * (1.0 - s);
            r.rampe *= s;
        }
    }
    r
}

pub struct ArmureStock(pub Vec<mod_api::StockLayer>);

impl mod_api::EntityRenderLayer for ArmureStock {
    fn submit(
        &self,
        entite: &mod_api::EntityRenderState,
        _: Option<&dyn FrameModel>,
        _: &mut dyn BlockEntityDrawContext,
        stock: &mut dyn mod_api::StockLayerDraw,
    ) -> Result<(), String> {
        let v = vu(entite.id).filter(|v| v.allure.is_some());
        for l in &self.0 {
            if matches!(l, mod_api::StockLayer::Cape) && v.is_some() {
                let m = POSTURES
                    .lock()
                    .unwrap()
                    .get(&entite.id)
                    .copied()
                    .unwrap_or(glam::Mat4::IDENTITY);
                let _ = stock.draw_stock_layer_transformed(*l, m.to_cols_array_2d());
                continue;
            }
            let mod_api::StockLayer::Armor(emplacement, _) = l else {
                if v.is_none() {
                    let _ = stock.draw_stock_layer(*l);
                }
                continue;
            };
            let rang = match emplacement {
                mod_api::ArmorLayerSlot::Head => 0,
                mod_api::ArmorLayerSlot::Chest => 1,
                mod_api::ArmorLayerSlot::Legs => 2,
                _ => 3,
            };
            let propre = v.as_ref().is_some_and(|v| {
                v.armure
                    .get(rang)
                    .is_none_or(|id| id.is_empty() || texture_armure(id, rang).is_some())
            });
            if !propre {
                let _ = stock.draw_stock_layer(*l);
            }
        }
        Ok(())
    }
}
