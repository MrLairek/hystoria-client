use crate::charte::ENCRE;
use mod_api::{
    ClientHost, DrawContext, IPayloadContext, Identifier, ItemStack, PlayerRef, ServerHost,
    ToClient,
};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::Instant;

const DUREE: f32 = 4.0;
const SORTIE: f32 = 0.5;
const MAXIMUM: usize = 6;
const OR: u32 = 0xFF7A4E0C;
const K: f32 = 0.5;

#[derive(mod_api::Wire, Clone)]
pub struct Ramasse {
    pub id: String,
    pub nombre: i32,
    pub rare: i32,
}

pub static VERS_CLIENT: OnceLock<ToClient<Ramasse>> = OnceLock::new();

struct Entree {
    id: String,
    nombre: u32,
    rare: bool,
    debut: Instant,
}

static LISTE: LazyLock<Mutex<Vec<Entree>>> = LazyLock::new(|| Mutex::new(Vec::new()));


pub fn recevoir(valeur: Ramasse, _: &mut dyn IPayloadContext) -> Result<(), String> {
    let nombre = valeur.nombre.max(0) as u32;
    let rare = valeur.rare != 0;
    let mut liste = LISTE.lock().unwrap();
    if let Some(i) = liste.iter().position(|e| {
        e.id == valeur.id && e.rare == rare && e.debut.elapsed().as_secs_f32() < DUREE - SORTIE
    }) {
        let mut entree = liste.remove(i);
        entree.nombre += nombre;
        entree.debut = Instant::now();
        liste.push(entree);
    } else {
        liste.push(Entree {
            id: valeur.id,
            nombre,
            rare,
            debut: Instant::now(),
        });
    }
    while liste.len() > MAXIMUM {
        liste.remove(0);
    }
    Ok(())
}

fn libre(host: &dyn ClientHost) -> bool {
    host.mod_screen().is_none()
        && host
            .observed_screen_id()
            .is_none_or(|ecran| ecran.id == "playing")
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let mut liste = LISTE.lock().unwrap();
    liste.retain(|e| e.debut.elapsed().as_secs_f32() < DUREE);
    if !crate::reglages::actif(host, crate::reglages::RAMASSAGE) {
        liste.clear();
        return;
    }
    if liste.is_empty() || !libre(host) {
        return;
    }
    let [ecran_l, ecran_h] = draw.size();
    let hauteur = (20.0 * K).round();
    let mut y = ecran_h - 4.0 - hauteur;
    for entree in liste.iter().rev() {
        let ecoule = entree.debut.elapsed().as_secs_f32();
        let fin = ((ecoule - (DUREE - SORTIE)) / SORTIE).clamp(0.0, 1.0);
        let entree_anim = (ecoule / 0.15).min(1.0);
        let opacite = (1.0 - fin) * entree_anim;
        let Some(cle) = Identifier::parse(&entree.id)
            .ok()
            .and_then(|i| host.item_key(&i))
        else {
            continue;
        };
        let nom = ItemStack::new(cle, 1)
            .and_then(|p| host.hover_name(&p).ok())
            .map(|t| host.text_string(&t))
            .unwrap_or_else(|| entree.id.clone());
        let texte = format!("+{} {}", entree.nombre, nom);
        let largeur = ((6.0 + 16.0 + 4.0 + draw.text_width(&texte) + 7.0) * K).round();
        let decalage = (fin * (largeur + 8.0)) + (1.0 - entree_anim) * 12.0;
        let x = (ecran_l - 4.0 - largeur + decalage).round();
        let a = ((opacite * 255.0) as u32).max(5);
        let fond = (((opacite * 0.92 * 255.0) as u32).max(5) << 24) | 0x00EADDC2;
        let bord = (((opacite * 255.0) as u32).max(5) << 24)
            | if entree.rare { 0x00B8892E } else { 0x008C7653 };
        draw.fill([x, y, largeur, hauteur], fond);
        draw.fill([x, y, largeur, 1.0], bord);
        draw.fill([x, y + hauteur - 1.0, largeur, 1.0], bord);
        draw.fill([x, y, 1.0, hauteur], bord);
        draw.fill([x + largeur - 1.0, y, 1.0, hauteur], bord);
        if opacite > 0.5 {
            draw.item(
                cle,
                [x + (5.0 * K).round(), y + (2.0 * K).round()],
                16.0 * K,
            );
        }
        let couleur = if entree.rare { OR } else { ENCRE };
        crate::charte::ecrire(
            draw,
            &texte,
            [x + (25.0 * K).round(), y + (6.0 * K).round()],
            (a << 24) | (couleur & 0x00FF_FFFF),
            K,
        );
        y -= hauteur + 1.0;
    }
}
