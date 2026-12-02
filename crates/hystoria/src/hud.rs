use crate::theme as t;
use mod_api::{ClientHost, DrawContext, ItemStack, LivingRef};

pub const COUCHES: [&str; 6] = [
    "minecraft:hotbar",
    "minecraft:player_health",
    "minecraft:armor_level",
    "minecraft:food_level",
    "minecraft:air_level",
    "minecraft:contextual_info_bar",
];

pub fn remplace(host: &dyn ClientHost, couche: &str) -> bool {
    if !COUCHES.contains(&couche) {
        return false;
    }
    if host
        .local_player()
        .and_then(|j| j.is_spectator(host))
        .unwrap_or(false)
    {
        return couche != "minecraft:hotbar" && couche != "minecraft:contextual_info_bar";
    }
    if couche == "minecraft:contextual_info_bar" {
        let monte = host
            .local_player()
            .and_then(|j| j.entity().is_passenger(host))
            .unwrap_or(false);
        return !monte;
    }
    true
}

const BRONZE: u32 = 0xFF8A6A3A;
const BRONZE_SOMBRE: u32 = 0xFF3A2A18;

fn cadre(draw: &mut dyn DrawContext, r: [f32; 4]) {
    draw.fill(r, BRONZE_SOMBRE);
    draw.fill([r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0], 0xB0140E0A);
    draw.fill([r[0] + 1.0, r[1], r[2] - 2.0, 1.0], BRONZE);
}

fn eclaircir(c: u32, f: f32) -> u32 {
    let canal = |d: u32| {
        let v = ((c >> d) & 0xFF) as f32;
        ((v + (255.0 - v) * f) as u32).min(255) << d
    };
    0xFF00_0000 | canal(16) | canal(8) | canal(0)
}

fn assombrir(c: u32, f: f32) -> u32 {
    let canal = |d: u32| ((((c >> d) & 0xFF) as f32 * f) as u32) << d;
    0xFF00_0000 | canal(16) | canal(8) | canal(0)
}

fn jauge(draw: &mut dyn DrawContext, icone: &str, [x, y]: [f32; 2], part: f32, couleur: u32) {
    draw.fill([x, y, 15.0, 15.0], BRONZE);
    draw.fill([x + 1.0, y + 1.0, 13.0, 13.0], 0xE0140E0A);
    t::icone(draw, icone, [x + 2.5, y + 2.5], 10.0, 255);
    let bx = x + 17.0;
    let segments = 10;
    let largeur = segments as f32 * 7.0 + 3.0;
    let rempli = part.clamp(0.0, 1.0) * segments as f32;
    if rempli > 0.0 {
        let halo = (couleur & 0x00FF_FFFF) | 0x38000000;
        draw.fill([bx - 1.0, y + 1.0, 4.0 + rempli * 7.0, 13.0], halo);
    }
    draw.fill([bx, y + 2.0, largeur, 11.0], BRONZE);
    draw.fill([bx + 1.0, y + 3.0, largeur - 2.0, 9.0], 0xF0080504);
    let bandes = [
        eclaircir(couleur, 0.55),
        eclaircir(couleur, 0.3),
        eclaircir(couleur, 0.1),
        couleur,
        couleur,
        assombrir(couleur, 0.78),
        assombrir(couleur, 0.58),
    ];
    for k in 0..segments {
        let sx = bx + 2.0 + k as f32 * 7.0;
        draw.fill([sx, y + 4.0, 6.0, 7.0], 0xFF1C1410);
        draw.fill([sx, y + 4.0, 6.0, 1.0], 0xFF2A2018);
        let f = (rempli - k as f32).clamp(0.0, 1.0);
        if f <= 0.0 {
            continue;
        }
        let w = (6.0 * f).round().max(1.0);
        for (dy, c) in bandes.iter().enumerate() {
            draw.fill([sx, y + 4.0 + dy as f32, w, 1.0], *c);
        }
        draw.fill([sx, y + 4.0, 1.0, 7.0], 0x30FFFFFF);
    }
}

fn objet(draw: &mut dyn DrawContext, pile: Option<(ItemStack, u32)>, [x, y]: [f32; 2]) {
    let Some((pile, nombre)) = pile else { return };
    draw.item_stack(&pile, [x, y], 16.0);
    if nombre > 1 {
        let s = nombre.to_string();
        let w = t::largeur(&*draw, &s, 7, true);
        t::texte_ombre(draw, &s, [x + 17.0 - w, y + 9.0], 7, true, t::TEXTE);
    }
}

pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    if host.mod_screen().is_some() {
        return;
    }
    let Some(joueur) = host.local_player() else {
        return;
    };
    if joueur.is_spectator(host).unwrap_or(false) {
        return;
    }
    let createur = joueur.is_creative(host).unwrap_or(false);
    t::echelle(host, draw);
    let [l, h] = draw.size();
    let vivant = LivingRef::new(joueur.entity());
    let choisie = joueur.selected_slot(host).unwrap_or(0);
    let mut piles: Vec<Option<(ItemStack, u32)>> = vec![None; 41];
    joueur.with_inventory(host, |vue| {
        for (i, place) in piles.iter_mut().enumerate() {
            if !(i < 9 || i == 40) {
                continue;
            }
            *place = vue
                .get(i as u32)
                .and_then(|p| Some((p.project()?, p.count())));
        }
    });

    let largeur = 9.0 * 19.0 + 9.0;
    let x0 = (l / 2.0 - largeur / 2.0).floor();
    let y0 = h - 26.0;
    cadre(draw, [x0, y0, largeur, 26.0]);
    for i in 0..9 {
        let p = [x0 + 5.0 + i as f32 * 19.0, y0 + 5.0];
        t::case(draw, p, i == choisie);
        if i == choisie {
            draw.fill([p[0], p[1], 16.0, 16.0], 0x22E8B44C);
        }
        objet(draw, piles[i].take(), p);
    }
    if let Some(second) = piles[40].take() {
        let r = [x0 - 27.0, y0 + 1.0, 25.0, 25.0];
        cadre(draw, r);
        let p = [r[0] + 4.0, r[1] + 4.0];
        t::case(draw, p, false);
        objet(draw, Some(second), p);
    }

    if createur {
        return;
    }
    if let Some(xp) = joueur.experience(host) {
        let r = [x0 + 1.0, y0 - 4.0, largeur - 2.0, 4.0];
        draw.fill(r, 0xE0120C08);
        let w = ((r[2] - 2.0) * xp.progress.clamp(0.0, 1.0)).round();
        draw.fill([r[0] + 1.0, r[1] + 1.0, w, 2.0], t::VERT);
        if xp.level > 0 {
            let s = xp.level.to_string();
            let w = t::largeur(&*draw, &s, 8, true);
            t::texte_ombre(
                draw,
                &s,
                [(l / 2.0 - w / 2.0).floor(), y0 - 13.0],
                8,
                true,
                t::VERT,
            );
        }
    }

    let gauche = x0 - 3.0 - 90.0;
    let droite = x0 + largeur + 3.0;
    let haut = y0 - 6.0;
    let vie = vivant.health(host).unwrap_or(0.0);
    let max = vivant.max_health(host).unwrap_or(20.0).max(1.0);
    let bouclier = vivant.absorption(host).unwrap_or(0.0);
    let couleur_vie = if bouclier > 0.0 {
        0xFFE0A030
    } else {
        0xFFD8382A
    };
    jauge(
        draw,
        "coeur",
        [gauche, haut],
        (vie + bouclier) / max,
        couleur_vie,
    );
    let (energie, essouffle) = crate::energie::affichage();
    jauge(
        draw,
        "eclair",
        [gauche, haut + 16.0],
        energie / 100.0,
        if essouffle { 0xFFE2652C } else { 0xFFE8C832 },
    );
    let faim = joueur.food(host).map_or(20, |f| f.level);
    jauge(
        draw,
        "pilon",
        [droite, haut],
        faim as f32 / 20.0,
        0xFFE58A2B,
    );
    let air = joueur.entity().air_supply(host).unwrap_or(300);
    let air_max = joueur.entity().max_air_supply(host).unwrap_or(300).max(1);
    if air < air_max {
        jauge(
            draw,
            "bulle",
            [droite, haut + 16.0],
            air.max(0) as f32 / air_max as f32,
            0xFF3D8FE0,
        );
    } else {
        let armure = vivant
            .attribute_value(host, "minecraft:armor")
            .unwrap_or(0.0) as f32;
        jauge(
            draw,
            "plastron",
            [droite, haut + 16.0],
            armure / 20.0,
            0xFFB8C0C8,
        );
    }
}
