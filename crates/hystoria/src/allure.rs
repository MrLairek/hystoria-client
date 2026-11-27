use mod_api::{
    BlockEntityDrawContext, CubeDeformation, CubeListBuilder, HumanoidPart, LayerDefinition, MeshDefinition, ModelPart,
    FrameModel, PartPose,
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
    pub armure: Vec<String>,
    #[serde(default)]
    pub ecu: String,
}

pub static VUS: LazyLock<Mutex<HashMap<u32, Vu>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static MODELES: LazyLock<Mutex<HashMap<(bool, u8, bool, bool), ModelPart>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static PIECES: LazyLock<Mutex<HashMap<String, (ModelPart, Vec<(String, f32)>)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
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
static ARMURES: LazyLock<Mutex<HashMap<(bool, bool), ModelPart>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
const PORTEES: [&[&str]; 4] = [&["head"], &["body", "right_arm", "left_arm"], &["body", "right_leg", "left_leg"], &["right_leg", "left_leg"]];
static APERCU: Mutex<Option<(Allure, f32, f32, bool)>> = Mutex::new(None);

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
    let mut tete_cubes = CubeListBuilder::create().tex_offs(0, 0).add_box_with([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], interne);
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
        CubeListBuilder::create().tex_offs(32, 0).add_box_with([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], CubeDeformation::new(0.5 + g)),
        PartPose::ZERO,
    );
    let corps = maillage.add_or_replace_child(
        racine,
        "body",
        CubeListBuilder::create().tex_offs(16, 16).add_box_with([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], interne),
        PartPose::ZERO,
    );
    if poitrine {
        maillage.add_or_replace_child(
            corps,
            "poitrine",
            CubeListBuilder::create().tex_offs(18, 18).add_box_with([-4.0, 0.0, -2.0], [8.0, 4.0, 2.0], interne),
            PartPose::offset_and_rotation(0.0, 2.0, -1.6, -0.3, 0.0, 0.0),
        );
    }
    maillage.add_or_replace_child(
        corps,
        "jacket",
        CubeListBuilder::create().tex_offs(16, 32).add_box_with([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], couche),
        PartPose::ZERO,
    );
    let (largeur, hauteur_bras, droite_x) = if fin { (3.0, 2.5, -2.0) } else { (4.0, 2.0, -3.0) };
    let bras_droit = maillage.add_or_replace_child(
        racine,
        "right_arm",
        CubeListBuilder::create().tex_offs(40, 16).add_box_with([droite_x, -2.0, -2.0], [largeur, 12.0, 4.0], interne),
        PartPose::offset(-5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        bras_droit,
        "right_sleeve",
        CubeListBuilder::create().tex_offs(40, 32).add_box_with([droite_x, -2.0, -2.0], [largeur, 12.0, 4.0], couche),
        PartPose::ZERO,
    );
    let bras_gauche = maillage.add_or_replace_child(
        racine,
        "left_arm",
        CubeListBuilder::create().tex_offs(32, 48).add_box_with([-1.0, -2.0, -2.0], [largeur, 12.0, 4.0], interne),
        PartPose::offset(5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        bras_gauche,
        "left_sleeve",
        CubeListBuilder::create().tex_offs(48, 48).add_box_with([-1.0, -2.0, -2.0], [largeur, 12.0, 4.0], couche),
        PartPose::ZERO,
    );
    let jambe_droite = maillage.add_or_replace_child(
        racine,
        "right_leg",
        CubeListBuilder::create().tex_offs(0, 16).add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], interne),
        PartPose::offset(-1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        jambe_droite,
        "right_pants",
        CubeListBuilder::create().tex_offs(0, 32).add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], couche),
        PartPose::ZERO,
    );
    let jambe_gauche = maillage.add_or_replace_child(
        racine,
        "left_leg",
        CubeListBuilder::create().tex_offs(16, 48).add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], interne),
        PartPose::offset(1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        jambe_gauche,
        "left_pants",
        CubeListBuilder::create().tex_offs(0, 48).add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], couche),
        PartPose::ZERO,
    );
    LayerDefinition::create(maillage, 64, 64).bake_root()
}

fn construire_armure(fin: bool, jambieres: bool) -> ModelPart {
    let d = CubeDeformation::new(if jambieres { 0.5 } else { 1.0 });
    let hauteur_bras = if fin { 2.5 } else { 2.0 };
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    maillage.add_or_replace_child(racine, "head", CubeListBuilder::create().tex_offs(0, 0).add_box_with([-4.0, -8.0, -4.0], [8.0, 8.0, 8.0], d), PartPose::ZERO);
    maillage.add_or_replace_child(racine, "body", CubeListBuilder::create().tex_offs(16, 16).add_box_with([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], d), PartPose::ZERO);
    maillage.add_or_replace_child(
        racine,
        "right_arm",
        CubeListBuilder::create().tex_offs(40, 16).add_box_with([-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], d),
        PartPose::offset(-5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "left_arm",
        CubeListBuilder::create().tex_offs(40, 16).mirror().add_box_with([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], d),
        PartPose::offset(5.0, hauteur_bras, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "right_leg",
        CubeListBuilder::create().tex_offs(0, 16).add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], d),
        PartPose::offset(-1.9, 12.0, 0.0),
    );
    maillage.add_or_replace_child(
        racine,
        "left_leg",
        CubeListBuilder::create().tex_offs(0, 16).mirror().add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], d),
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
    let attendu = [["helmet", "casque"], ["chestplate", "plastron"], ["leggings", "jambieres"], ["boots", "bottes"]][rang];
    if !attendu.contains(&piece) {
        return None;
    }
    let matiere = match (matiere, piece) {
        ("golden", _) => "gold",
        ("turtle", "helmet") => "turtle_scute",
        (m, _) => m,
    };
    let dossier = if rang == 2 { "humanoid_leggings" } else { "humanoid" };
    let teinte = if matiere == "leather" { 0xA06540 } else { 0xFFFFFF };
    Some((format!("{espace}:entity/equipment/{dossier}/{matiere}"), teinte))
}

fn dessiner_armure(draw: &mut dyn BlockEntityDrawContext, vu: &Vu, fin: bool, parties: Option<&dyn FrameModel>, temps: f32) {
    for (rang, id) in vu.armure.iter().enumerate().take(4) {
        let Some((texture, teinte)) = texture_armure(id, rang) else {
            continue;
        };
        let mut m = ARMURES.lock().unwrap().entry((fin, rang == 2)).or_insert_with(|| construire_armure(fin, rang == 2)).clone();
        match parties {
            Some(parties) => poser(&mut m, parties),
            None => repos(&mut m, temps),
        }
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

fn construire_pieces(cubes: &[Cube]) -> (ModelPart, Vec<(String, f32)>) {
    let mut maillage = MeshDefinition::new();
    let racine = maillage.root();
    let tete = maillage.add_or_replace_child(racine, "head", CubeListBuilder::create(), PartPose::ZERO);
    let mut balances = Vec::new();
    for (rang, cube) in cubes.iter().enumerate() {
        let nom = format!("p{rang}");
        let [x, y, z] = cube.de;
        let [l, h, p] = cube.taille;
        let pivot = [x + l / 2.0, y, z + p / 2.0];
        maillage.add_or_replace_child(
            tete,
            &nom,
            CubeListBuilder::create().tex_offs(0, 0).add_box([-l / 2.0, 0.0, -p / 2.0], [l, h, p]),
            PartPose::offset(pivot[0], pivot[1], pivot[2]),
        );
        if cube.balance != 0.0 {
            balances.push((nom, cube.balance));
        }
    }
    (LayerDefinition::create(maillage, 64, 64).bake_root(), balances)
}

fn pieces(cle: &str) -> Option<(ModelPart, Vec<(String, f32)>)> {
    let (_, cubes) = STYLES.get(cle)?;
    if cubes.is_empty() {
        return None;
    }
    Some(PIECES.lock().unwrap().entry(cle.to_string()).or_insert_with(|| construire_pieces(cubes)).clone())
}

fn peint(cle: &str) -> Option<String> {
    STYLES.get(cle).and_then(|(peint, _)| peint.clone())
}

pub fn couches(allure: &Allure) -> Vec<(String, u32)> {
    let mut liste = vec![
        ("hystoria:entity/corps/peau".to_string(), allure.peau),
        ("hystoria:entity/corps/visage".to_string(), 0xFFFFFF),
        ("hystoria:entity/corps/yeux".to_string(), allure.yeux),
        ("hystoria:entity/corps/sourcils".to_string(), allure.teinte_cheveux),
    ];
    liste.push((format!("hystoria:entity/corps/tenue/{}_bas", allure.tenue), allure.teinte_bas));
    liste.push((format!("hystoria:entity/corps/tenue/{}_details", allure.tenue), 0xFFFFFF));
    liste.push((format!("hystoria:entity/corps/tenue/{}", allure.tenue), allure.teinte_tenue));
    if let Some(texture) = peint(&format!("barbe/{}", allure.barbe)) {
        liste.push((format!("hystoria:entity/corps/barbe/{texture}"), allure.teinte_cheveux));
    }
    if let Some(texture) = peint(&format!("cheveux/{}", allure.cheveux)) {
        liste.push((format!("hystoria:entity/corps/cheveux/{texture}"), allure.teinte_cheveux));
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

fn repos(modele: &mut ModelPart, temps: f32) {
    let balance = (temps * 0.09).cos() * 0.05 + 0.05;
    let respire = (temps * 0.067).sin() * 0.05;
    if let Some(bras) = modele.get_child_mut("right_arm") {
        bras.x_rot = respire;
        bras.z_rot = balance;
    }
    if let Some(bras) = modele.get_child_mut("left_arm") {
        bras.x_rot = -respire;
        bras.z_rot = -balance;
    }
}

fn montrer(modele: &mut ModelPart, seul: Option<&str>) {
    for (_, nom) in PARTIES {
        if let Some(partie) = modele.get_child_mut(nom) {
            partie.visible = seul.is_none_or(|garde| garde == nom);
        }
    }
}

fn dessiner_pieces(draw: &mut dyn BlockEntityDrawContext, allure: &Allure, parties: Option<&dyn FrameModel>, mouvement: Mouvement) {
    let elan = mouvement.vitesse.min(1.0) * 0.5 * (mouvement.pas * 0.6662).sin().abs() + 0.06 * (mouvement.temps * 0.09).sin() + mouvement.vitesse.min(1.0) * 0.3;
    for cle in [format!("barbe/{}", allure.barbe), format!("cheveux/{}", allure.cheveux)] {
        let Some((mut m, balances)) = pieces(&cle) else {
            continue;
        };
        if let Some(parties) = parties {
            poser(&mut m, parties);
        }
        let tangage = m.get_child_mut("head").map_or(0.0, |tete| tete.x_rot);
        if let Some(tete) = m.get_child_mut("head") {
            for (nom, amplitude) in &balances {
                if let Some(piece) = tete.get_child_mut(nom) {
                    piece.x_rot = amplitude * elan - tangage * amplitude.abs().min(1.0);
                }
            }
        }
        draw.model_part(&m, "hystoria:entity/corps/meches", allure.teinte_cheveux);
    }
}

fn dessiner_couches(draw: &mut dyn BlockEntityDrawContext, allure: &Allure, oreilles: bool, parties: Option<&dyn FrameModel>, temps: f32, seul: Option<&str>) {
    for (niveau, (texture, teinte)) in couches(allure).into_iter().enumerate() {
        let mut m = modele(allure.fin, niveau as u8, oreilles, allure.poitrine && seul.is_none());
        match parties {
            Some(parties) => poser(&mut m, parties),
            None if seul.is_none() => repos(&mut m, temps),
            None => {}
        }
        montrer(&mut m, seul);
        if let Some(nom) = seul
            && let Some(bras) = m.get_child_mut(nom)
        {
            bras.z_rot = if nom == "left_arm" { -0.1 } else { 0.1 };
        }
        draw.model_part(&m, &texture, teinte);
    }
}

pub fn dessiner_joueur(draw: &mut dyn BlockEntityDrawContext, vu: &Vu, allure: &Allure, parties: Option<&dyn FrameModel>, mouvement: Mouvement) {
    let taille = if vu.taille > 0.0 { vu.taille } else { 1.0 };
    let largeur = if vu.largeur > 0.0 { vu.largeur } else { 1.0 };
    draw.push();
    draw.scale([largeur * taille, -taille, -largeur * taille]);
    draw.translate([0.0, -1.501, 0.0]);
    dessiner_couches(draw, allure, vu.oreilles, parties, mouvement.temps, None);
    dessiner_armure(draw, vu, allure.fin, parties, mouvement.temps);
    dessiner_pieces(draw, allure, parties, mouvement);
    draw.pop();
}

pub fn dessiner_bras(draw: &mut dyn BlockEntityDrawContext, allure: &Allure, gauche: bool) {
    let nom = if gauche { "left_arm" } else { "right_arm" };
    dessiner_couches(draw, allure, false, None, 0.0, Some(nom));
}

pub fn montrer_apercu(apercu: Option<(Allure, f32, f32, bool)>) {
    *APERCU.lock().unwrap() = apercu;
}

pub fn dessiner_apercu(draw: &mut dyn BlockEntityDrawContext, angle: f32, temps: f32) -> bool {
    let Some((allure, taille, largeur, oreilles)) = APERCU.lock().unwrap().clone() else {
        return false;
    };
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], 180.0 - angle, [0.0; 3]);
    draw.scale([-largeur * taille, -taille, largeur * taille]);
    draw.translate([0.0, -1.501, 0.0]);
    dessiner_couches(draw, &allure, oreilles, None, temps, None);
    dessiner_pieces(draw, &allure, None, Mouvement { temps, ..Mouvement::default() });
    draw.pop();
    true
}
