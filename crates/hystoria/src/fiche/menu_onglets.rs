fn champ_texte(
    draw: &mut dyn DrawContext,
    r: [f32; 4],
    valeur: &str,
    vide: &str,
    actif: bool,
    image: u64,
) {
    t::cadre(draw, r, t::CASE, if actif { t::OR_FONCE } else { t::BORD });
    draw.fill([r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, 1.0], t::NOIR);
    let max = r[2] - 10.0;
    let y = r[1] + (r[3] - 7.0) / 2.0;
    if valeur.is_empty() && !actif {
        t::texte_court(draw, vide, [r[0] + 4.0, y], 7, false, t::SOMBRE, max);
        return;
    }
    let mut v = valeur.to_string();
    while !v.is_empty() && t::largeur(&*draw, &v, 7, false) > max {
        v.remove(0);
    }
    let w = t::texte(draw, &v, [r[0] + 4.0, y], 7, false, t::TEXTE);
    if actif && (image / 30).is_multiple_of(2) {
        draw.fill([r[0] + 5.0 + w, y, 1.0, 8.0], t::OR);
    }
}

fn bouton_action(
    zones: &mut Vec<([f32; 4], Action)>,
    draw: &mut dyn DrawContext,
    r: [f32; 4],
    s: &str,
    style: Style,
    souris: [f32; 2],
    action: Action,
) {
    t::bouton(draw, r, s, style, t::dans(r, souris));
    zones.push((r, action));
}

fn confirme(fiche: &Fiche, verbe: &str, arg: &str) -> bool {
    fiche
        .confirmation
        .as_ref()
        .is_some_and(|(v, a)| v == verbe && a == arg)
}

fn personnage(
    fiche: &mut Fiche,
    draw: &mut dyn DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [cx, cy]: [f32; 2],
    souris: [f32; 2],
) {
    let d = fiche.donnees.clone();
    t::encart(draw, [cx, cy, 172.0, 212.0]);
    let p = [cx + 8.0, cy + 8.0, 60.0, 96.0];
    t::cadre(draw, p, 0xFF161210, t::BORD);
    draw.fill([p[0] + 8.0, p[1] + 20.0, 44.0, 70.0], 0xFF1D1713);
    draw.fill([p[0] + 14.0, p[1] + 36.0, 32.0, 50.0], 0xFF241C16);
    let x2 = cx + 76.0;
    t::texte_court(draw, &d.prenom, [x2, cy + 9.0], 14, true, t::TEXTE, 88.0);
    t::texte_court(draw, &d.nom, [x2, cy + 24.0], 14, true, t::TEXTE, 88.0);
    t::texte(draw, &format!("{} · {}", d.peuple, d.genre), [x2, cy + 41.0], 7, false, t::DOUX);
    if d.creation != 0 {
        let arrive = if d.genre == "Femme" { "Arrivée" } else { "Arrivé" };
        let s = format!("{arrive} {}", duree(d.maintenant.saturating_sub(d.creation)));
        let w = t::largeur(&*draw, &s, 6, false) + 8.0;
        t::cadre(draw, [x2, cy + 52.0, w, 12.0], 0xFF5A1D17, t::ROUGE);
        t::texte(draw, &s, [x2 + 4.0, cy + 55.0], 6, false, t::TEXTE);
    }
    let royaume = d
        .royaume
        .as_ref()
        .map(|r| r.nom.clone())
        .or_else(|| d.clan.as_ref().and_then(|c| c.royaume.as_ref().map(|r| r.1.clone())))
        .unwrap_or_else(|| "Aucun".to_string());
    let clan = d.clan.as_ref().map_or("Aucun".to_string(), |c| c.nom.clone());
    petite_ligne(draw, "Origine", &d.origine, [x2, cy + 70.0, 88.0], t::TEXTE);
    petite_ligne(draw, "Royaume", &royaume, [x2, cy + 83.0, 88.0], t::TEXTE);
    petite_ligne(draw, "Clan", &clan, [x2, cy + 96.0, 88.0], t::OR);
    t::titre(draw, "Histoire", [cx + 8.0, cy + 110.0, 156.0]);
    let parchemin = [cx + 8.0, cy + 121.0, 156.0, 47.0];
    t::parchemin(draw, parchemin);
    let lignes = t::couper(&*draw, &d.histoire, 7, false, 144.0);
    let places = 4;
    fiche.defilement_histoire = fiche.defilement_histoire.min(lignes.len().saturating_sub(places));
    for (i, l) in lignes.iter().skip(fiche.defilement_histoire).take(places).enumerate() {
        t::texte(draw, l, [cx + 14.0, cy + 126.0 + i as f32 * 9.5], 7, false, t::ENCRE_PARCHEMIN);
    }
    defilable(parchemin, 1);
    let stats = [
        (d.finies.to_string(), "quêtes finies", t::VERT),
        (d.en_cours.to_string(), "en cours", t::OR),
        (d.gens.len().to_string(), "connaissances", t::TEXTE),
    ];
    for (i, (n, l, c)) in stats.iter().enumerate() {
        let r = [cx + 8.0 + i as f32 * 53.0, cy + 174.0, 50.0, 30.0];
        t::cadre(draw, r, t::FOND, t::BORD);
        t::texte_centre(draw, n, [r[0], r[1] + 4.0, r[2], 11.0], 11, true, *c);
        t::texte_centre(draw, l, [r[0], r[1] + 19.0, r[2], 6.0], 6, false, t::DOUX);
    }

    let x = cx + 180.0;
    t::encart(draw, [x, cy, 208.0, 212.0]);
    t::titre(draw, &format!("Connaissances · {}", d.gens.len()), [x + 8.0, cy + 7.0, 192.0]);
    let recherche = [x + 8.0, cy + 20.0, 100.0, 17.0];
    let actif = fiche.focus == Some(Champ::Recherche);
    t::cadre(draw, recherche, t::CASE, if actif { t::OR_FONCE } else { t::BORD });
    t::icone(draw, "loupe", [recherche[0] + 4.0, recherche[1] + 4.0], 8.0, 255);
    champ_texte(
        draw,
        [recherche[0] + 13.0, recherche[1], recherche[2] - 13.0, recherche[3]],
        &fiche.recherche,
        "Chercher un nom…",
        actif,
        fiche.image,
    );
    zone(zones, recherche, Action::Focus(Champ::Recherche));
    let liste = [x + 8.0, cy + 40.0, 100.0, 147.0];
    t::cadre(draw, liste, t::ENCART, t::LIGNE);
    let filtre = fiche.recherche.to_lowercase();
    let gens: Vec<&Personne> = d
        .gens
        .iter()
        .filter(|g| filtre.is_empty() || g.nom.to_lowercase().contains(&filtre))
        .collect();
    let places = 6;
    fiche.defilement = fiche.defilement.min(gens.len().saturating_sub(places));
    for (i, g) in gens.iter().skip(fiche.defilement).take(places).enumerate() {
        let r = [liste[0] + 1.0, liste[1] + 1.0 + i as f32 * 24.0, liste[2] - 2.0, 23.0];
        let choisie = g.cle == fiche.selection;
        if choisie {
            draw.fill(r, t::ACTIF);
            draw.fill([r[0], r[1], 2.0, r[3]], t::OR);
        } else if t::dans(r, souris) {
            draw.fill(r, 0xFF1F1813);
        }
        tete(draw, &g.couches, [r[0] + 5.0, r[1] + 4.0], 14);
        let nom = t::court(&*draw, &g.nom, 7, false, 72.0);
        t::texte(draw, &nom, [r[0] + 24.0, r[1] + 3.0], 7, false, if choisie { t::OR_CLAIR } else { t::TEXTE });
        t::texte_court(draw, &g.peuple, [r[0] + 24.0, r[1] + 13.0], 6, false, t::PALE, 72.0);
        draw.fill([r[0], r[1] + 23.0, r[2], 1.0], t::FOND);
        zone(zones, r, Action::Personne(g.cle.clone()));
    }
    if gens.is_empty() {
        t::texte(draw, "Aucun résultat.", [liste[0] + 6.0, liste[1] + 6.0], 7, false, t::DOUX);
    }
    defilable(liste, 0);
    let dx = x + 116.0;
    let lr = 84.0;
    let Some(p) = d.gens.iter().find(|g| g.cle == fiche.selection) else {
        t::texte(draw, "Choisis une personne.", [dx, cy + 22.0], 7, false, t::DOUX);
        return;
    };
    tete(draw, &p.couches, [dx + 1.0, cy + 21.0], 26);
    let nom = t::couper(&*draw, &p.nom, 9, true, lr - 34.0);
    for (i, l) in nom.iter().take(2).enumerate() {
        t::texte(draw, l, [dx + 33.0, cy + 20.0 + i as f32 * 10.0], 9, true, t::OR_CLAIR);
    }
    t::texte_court(draw, &format!("{} · {}", p.peuple, p.genre), [dx + 33.0, cy + 41.0], 6, false, t::DOUX, lr - 34.0);
    t::titre(draw, "Ce que tu sais", [dx, cy + 56.0, lr]);
    let rencontre = if p.rencontre == 0 {
        "Il y a longtemps".to_string()
    } else {
        let s = duree(d.maintenant.saturating_sub(p.rencontre));
        let mut c = s.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
    };
    petite_ligne(draw, "Rencontre", &rencontre, [dx, cy + 67.0, lr], t::TEXTE);
    petite_ligne(draw, "Origine", &p.origine, [dx, cy + 80.0, lr], t::TEXTE);
    petite_ligne(draw, "Peuple", &p.peuple, [dx, cy + 93.0, lr], t::TEXTE);
    t::titre(draw, "Tes notes", [dx, cy + 110.0, lr]);
    let note = [dx, cy + 121.0, lr, 76.0];
    let actif = fiche.focus == Some(Champ::Note);
    t::cadre(draw, note, t::CASE, if actif { t::OR } else { t::OR_FONCE });
    draw.fill([note[0] + 1.0, note[1] + 1.0, note[2] - 2.0, 1.0], t::NOIR);
    let lignes = t::couper(&*draw, &fiche.note, 7, false, lr - 10.0);
    let mut fin = [note[0] + 5.0, note[1] + 5.0];
    for (i, l) in lignes.iter().take(7).enumerate() {
        let y = note[1] + 5.0 + i as f32 * 9.0;
        let w = t::texte(draw, l, [note[0] + 5.0, y], 7, false, t::CLAIR);
        fin = [note[0] + 5.0 + w, y];
    }
    if fiche.note.is_empty() && !actif {
        t::texte(draw, "Écris ce que tu retiens…", [note[0] + 5.0, note[1] + 5.0], 7, false, t::SOMBRE);
    }
    if actif && (fiche.image / 30).is_multiple_of(2) {
        draw.fill([fin[0] + 1.0, fin[1], 1.0, 8.0], t::OR);
    }
    zone(zones, note, Action::Focus(Champ::Note));
    t::texte_droite(
        draw,
        &format!("{} / {}", fiche.note.chars().count(), LIMITE_NOTE),
        [dx + lr, cy + 200.0],
        6,
        false,
        t::SOMBRE,
    );
}

fn metier(fiche: &Fiche, draw: &mut dyn DrawContext, [cx, cy]: [f32; 2]) {
    let d = &fiche.donnees;
    let Some(m) = &d.metier else {
        t::encart(draw, [cx, cy, 388.0, 212.0]);
        t::titre(draw, "Les guildes du royaume", [cx + 9.0, cy + 8.0, 370.0]);
        t::texte(draw, "Tu n'as pas encore de métier. Va trouver une guilde pour en apprendre un.", [cx + 9.0, cy + 21.0], 7, false, t::DOUX);
        for (i, (nom, description, _)) in d.metiers.iter().take(12).enumerate() {
            let x = cx + 9.0 + (i % 3) as f32 * 124.0;
            let y = cy + 34.0 + (i / 3) as f32 * 44.0;
            let r = [x, y, 118.0, 40.0];
            t::cadre(draw, r, t::FOND, t::BORD);
            t::texte(draw, nom, [x + 6.0, y + 5.0], 8, true, t::OR);
            for (j, l) in t::couper(&*draw, description, 6, false, 106.0).iter().take(2).enumerate() {
                t::texte(draw, l, [x + 6.0, y + 17.0 + j as f32 * 8.0], 6, false, t::DOUX);
            }
        }
        return;
    };
    t::encart(draw, [cx, cy, 140.0, 212.0]);
    let e = [cx + 45.0, cy + 10.0, 50.0, 50.0];
    draw.fill([e[0] - 2.0, e[1] - 2.0, e[2] + 4.0, e[3] + 4.0], t::OR_FONCE);
    t::relief(draw, e, t::BORD, t::RELIEF, t::ENCART);
    t::icone(draw, "marteau", [e[0] + 9.0, e[1] + 9.0], 32.0, 255);
    t::texte_centre(draw, &m.nom, [cx, cy + 66.0, 140.0, 16.0], 16, true, t::TEXTE);
    let rang = metiers::RANGS[m.rang as usize].to_uppercase();
    let w = t::largeur(&*draw, &rang, 7, true) + 12.0;
    let badge = [cx + (140.0 - w) / 2.0, cy + 86.0, w, 13.0];
    t::relief(draw, badge, t::OR, t::OR_CLAIR, t::OR_FONCE);
    t::texte_centre(draw, &rang, badge, 7, true, t::FOND);
    t::texte(draw, "Niveau", [cx + 9.0, cy + 104.0], 8, false, t::DOUX);
    t::texte_droite(draw, &m.niveau.to_string(), [cx + 131.0, cy + 104.0], 8, true, t::OR);
    t::barre(draw, [cx + 9.0, cy + 116.0, 122.0, 8.0], part_metier(m), t::VERT);
    t::texte(draw, &format!("{} / {} XP", m.xp, m.fin.max(m.xp)), [cx + 9.0, cy + 128.0], 6, false, t::DOUX);
    if m.niveau < m.plafond {
        t::texte_droite(draw, &format!("encore {}", m.fin.saturating_sub(m.xp)), [cx + 131.0, cy + 128.0], 6, false, t::DOUX);
    }
    let note = if m.niveau >= m.plafond {
        format!("Tu as atteint le niveau maximum du rang {}.", metiers::RANGS[m.rang as usize])
    } else {
        format!(
            "Le rang {} s'arrête au niveau {}. Atteins-le pour viser le rang suivant.",
            metiers::RANGS[m.rang as usize],
            m.plafond
        )
    };
    let lignes = t::couper(&*draw, &note, 6, false, 112.0);
    let h = lignes.len() as f32 * 8.0 + 10.0;
    let r = [cx + 9.0, cy + 203.0 - h, 122.0, h];
    t::cadre(draw, r, t::FOND, t::BORD);
    for (i, l) in lignes.iter().enumerate() {
        t::texte(draw, l, [r[0] + 5.0, r[1] + 5.0 + i as f32 * 8.0], 6, false, t::DOUX);
    }

    let x = cx + 148.0;
    t::encart(draw, [x, cy, 240.0, 70.0]);
    t::titre(draw, "Parcours du métier", [x + 8.0, cy + 7.0, 224.0]);
    for i in 0..3 {
        let nx = x + 32.0 + i as f32 * 80.0;
        let (fond, encre) = if i < m.rang as usize {
            (t::VERT, t::DOUX)
        } else if i == m.rang as usize {
            (t::OR, t::OR_CLAIR)
        } else {
            (t::RELIEF, t::SOMBRE)
        };
        t::relief(draw, [nx + 14.0, cy + 16.0, 18.0, 18.0], fond, 0x4DFFFFFF, 0x59000000);
        t::texte_centre(draw, metiers::RANGS[i], [nx - 14.0, cy + 37.0, 74.0, 8.0], 8, i == m.rang as usize, encre);
        let de = i * 10 + 1;
        t::texte_centre(draw, &format!("niveaux {} à {}", de, de + 9), [nx - 14.0, cy + 47.0, 74.0, 6.0], 6, false, t::SOMBRE);
    }
    let piste = [x + 8.0, cy + 57.0, 224.0, 7.0];
    draw.fill(piste, t::NOIR);
    let pas = (piste[2] - 2.0) / 30.0;
    for i in 0..30u32 {
        let couleur = if i + 1 < m.niveau {
            t::VERT
        } else if i + 1 == m.niveau {
            t::OR
        } else {
            t::LIGNE
        };
        draw.fill([piste[0] + 1.0 + i as f32 * pas, piste[1] + 1.0, pas - 1.0, 5.0], couleur);
    }
    let g = [x, cy + 77.0, 116.0, 135.0];
    t::encart(draw, g);
    t::titre(draw, "Gagner de l'expérience", [g[0] + 7.0, g[1] + 7.0, 102.0]);
    let mut y = g[1] + 20.0;
    for (action, xp) in &m.gains {
        let gain = format!("+{xp} XP");
        let wg = t::largeur(&*draw, &gain, 7, true);
        let lignes = t::couper(&*draw, action, 7, false, 88.0 - wg);
        let h = 6.0 + lignes.len().clamp(1, 2) as f32 * 9.0;
        if y + h > g[1] + g[3] - 2.0 {
            break;
        }
        t::icone(draw, "lingot", [g[0] + 7.0, y + 2.0], 8.0, 255);
        for (k, l) in lignes.iter().take(2).enumerate() {
            t::texte(draw, l, [g[0] + 18.0, y + 3.0 + k as f32 * 9.0], 7, false, t::TEXTE);
        }
        t::texte_droite(draw, &gain, [g[0] + 109.0, y + 3.0], 7, true, t::VERT);
        draw.fill([g[0] + 7.0, y + h - 1.0, 102.0, 1.0], t::LIGNE);
        y += h + 2.0;
    }
    let s = [x + 124.0, cy + 77.0, 116.0, 135.0];
    t::encart(draw, s);
    t::titre(draw, "Savoir-faire", [s[0] + 7.0, s[1] + 7.0, 102.0]);
    let mut y = s[1] + 20.0;
    for (rang, texte) in &m.permis {
        let acquis = *rang <= m.rang;
        let nom = metiers::RANGS.get(*rang as usize).copied().unwrap_or("");
        let wr = t::largeur(&*draw, nom, 6, false);
        let lignes = t::couper(&*draw, texte, 7, false, 84.0 - wr);
        let h = 6.0 + lignes.len().clamp(1, 2) as f32 * 9.0;
        if y + h > s[1] + s[3] - 2.0 {
            break;
        }
        if acquis {
            t::cadre(draw, [s[0] + 7.0, y + 2.0, 10.0, 10.0], t::VERT_FONCE, t::NOIR);
            t::icone(draw, "coche", [s[0] + 8.0, y + 3.0], 8.0, 255);
        } else {
            t::icone(draw, "cadenas", [s[0] + 8.0, y + 3.0], 8.0, 255);
        }
        for (k, l) in lignes.iter().take(2).enumerate() {
            t::texte(draw, l, [s[0] + 20.0, y + 3.0 + k as f32 * 9.0], 7, false, if acquis { t::TEXTE } else { t::SOMBRE });
        }
        t::texte_droite(draw, nom, [s[0] + 109.0, y + 4.0], 6, false, if acquis { t::DOUX } else { 0xFF8E5A3C });
        draw.fill([s[0] + 7.0, y + h - 1.0, 102.0, 1.0], t::LIGNE);
        y += h + 2.0;
    }
}

fn clan(
    fiche: &mut Fiche,
    draw: &mut dyn DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [cx, cy]: [f32; 2],
    souris: [f32; 2],
) {
    let d = fiche.donnees.clone();
    let Some(c) = &d.clan else {
        sans_clan(fiche, &d, draw, zones, [cx, cy], souris);
        return;
    };
    t::encart(draw, [cx, cy, 120.0, 212.0]);
    draw.fill([cx + 8.0, cy + 6.0, 104.0, 72.0], 0xFF1D1713);
    let calques = fiche.edition.clone().unwrap_or_else(|| c.blason.clone());
    blason::dessiner(draw, c.fond, &calques, [cx + 42.0, cy + 9.0], 3);
    let mut y = cy + 82.0;
    for l in t::couper(&*draw, &c.nom, 12, true, 106.0).iter().take(2) {
        t::texte_centre(draw, l, [cx, y, 120.0, 12.0], 12, true, t::TEXTE);
        y += 13.0;
    }
    let devise = if fiche.edition.is_some() { fiche.devise.clone() } else { c.devise.clone() };
    if !devise.is_empty() {
        for l in t::couper(&*draw, &format!("« {devise} »"), 7, false, 106.0).iter().take(2) {
            t::texte_centre(draw, l, [cx, y + 1.0, 120.0, 7.0], 7, false, t::OR);
            y += 9.0;
        }
    }
    let royaume = c.royaume.as_ref().map_or("Clan libre".to_string(), |r| r.1.clone());
    let fonde = if c.creation == 0 {
        "—".to_string()
    } else {
        duree(d.maintenant.saturating_sub(c.creation))
    };
    petite_ligne(draw, "Royaume", &royaume, [cx + 8.0, cy + 128.0, 104.0], t::TEXTE);
    petite_ligne(draw, "Fondé", &fonde, [cx + 8.0, cy + 140.0, 104.0], t::TEXTE);
    petite_ligne(draw, "Membres", &format!("{} / {}", c.membres.len(), c.max), [cx + 8.0, cy + 152.0, 104.0], t::TEXTE);
    if c.chef {
        bouton_action(zones, draw, [cx + 8.0, cy + 164.0, 104.0, 14.0], if fiche.invitation { "Voir les membres" } else { "Inviter" }, Style::Or, souris, Action::Inviter);
        bouton_action(zones, draw, [cx + 8.0, cy + 180.0, 104.0, 14.0], "Bannière du clan", Style::Brun, souris, Action::Clan("banniere".into(), String::new()));
        let texte = if confirme(fiche, "dissoudre", "") { "Confirmer ?" } else { "Dissoudre le clan" };
        bouton_action(zones, draw, [cx + 8.0, cy + 196.0, 104.0, 14.0], texte, Style::Rouge, souris, Action::Clan("dissoudre".into(), String::new()));
    } else {
        let texte = if confirme(fiche, "quitter", "") { "Confirmer ?" } else { "Quitter le clan" };
        bouton_action(zones, draw, [cx + 8.0, cy + 196.0, 104.0, 14.0], texte, Style::Rouge, souris, Action::Clan("quitter".into(), String::new()));
    }

    let x = cx + 128.0;
    let l = 128.0;
    t::encart(draw, [x, cy, l, 212.0]);
    let mut y;
    if fiche.invitation && c.chef {
        t::titre(draw, "Inviter une connaissance", [x + 6.0, cy + 7.0, l - 12.0]);
        y = cy + 20.0;
        if c.membres.len() + c.invites.len() >= c.max {
            t::texte(draw, "Le clan est complet.", [x + 6.0, y], 7, false, t::DOUX);
            y += 12.0;
        } else if c.invitables.is_empty() {
            for l2 in t::couper(&*draw, "Aucune connaissance sans royaume ni clan.", 7, false, l - 12.0).iter() {
                t::texte(draw, l2, [x + 6.0, y], 7, false, t::DOUX);
                y += 9.0;
            }
        }
        let mut place = 8usize;
        for (cle, nom) in c.invitables.iter().take(8) {
            place -= 1;
            let r = [x + 6.0, y, l - 12.0, 20.0];
            t::cadre(draw, r, t::FOND, t::LIGNE);
            t::texte_court(draw, nom, [r[0] + 5.0, r[1] + 6.0], 7, false, t::TEXTE, l - 60.0);
            bouton_action(zones, draw, [r[0] + r[2] - 42.0, r[1] + 3.0, 39.0, 14.0], "Inviter", Style::Or, souris, Action::Clan("inviter".into(), cle.clone()));
            y += 22.0;
        }
        for (cle, nom) in c.invites.iter().take(place) {
            let r = [x + 6.0, y, l - 12.0, 20.0];
            t::cadre(draw, r, t::ENCART, t::LIGNE);
            t::texte_court(draw, &format!("{nom} (invité)"), [r[0] + 5.0, r[1] + 6.0], 7, false, t::DOUX, l - 60.0);
            bouton_action(zones, draw, [r[0] + r[2] - 42.0, r[1] + 3.0, 39.0, 14.0], "Annuler", Style::Brun, souris, Action::Clan("annuler".into(), cle.clone()));
            y += 22.0;
        }
    } else {
        t::titre(draw, &format!("Membres · {}", c.membres.len()), [x + 6.0, cy + 7.0, l - 12.0]);
        y = cy + 19.0;
        let places = if c.hostilites.is_empty() { 7 } else { 5 };
        for m in c.membres.iter().take(places) {
            let r = [x + 6.0, y, l - 12.0, 24.0];
            t::cadre(draw, r, if m.moi { t::ACTIF } else { t::FOND }, t::LIGNE);
            tete(draw, &m.couches, [r[0] + 5.0, r[1] + 5.0], 14);
            let max = if c.chef && !m.moi { 46.0 } else { 74.0 };
            t::texte_court(draw, &m.nom, [r[0] + 24.0, r[1] + 4.0], 7, false, if m.moi { t::OR_CLAIR } else { t::TEXTE }, max);
            t::texte(draw, if m.chef { "Chef" } else { "Membre" }, [r[0] + 24.0, r[1] + 14.0], 6, false, t::PALE);
            if c.chef && !m.moi {
                let chef = if m.chef { "Retirer" } else { "Chef" };
                bouton_action(zones, draw, [r[0] + r[2] - 70.0, r[1] + 5.0, 32.0, 14.0], chef, Style::Brun, souris, Action::Clan("chef".into(), m.cle.clone()));
                let ex = if confirme(fiche, "exclure", &m.cle) { "Sûr ?" } else { "Exclure" };
                bouton_action(zones, draw, [r[0] + r[2] - 36.0, r[1] + 5.0, 33.0, 14.0], ex, Style::Rouge, souris, Action::Clan("exclure".into(), m.cle.clone()));
            } else if m.chef {
                let b = [r[0] + r[2] - 28.0, r[1] + 7.0, 24.0, 10.0];
                t::relief(draw, b, t::OR, t::OR_CLAIR, t::OR_FONCE);
                t::texte_centre(draw, "CHEF", b, 6, true, t::FOND);
            }
            y += 26.0;
        }
    }
    if !c.hostilites.is_empty() {
        y = y.max(cy + 152.0);
        t::titre(draw, "Hostilités", [x + 6.0, y + 4.0, l - 12.0]);
        y += 16.0;
        for h in c.hostilites.iter().take(2) {
            let r = [x + 6.0, y, l - 12.0, 18.0];
            t::cadre(draw, r, 0xFF2A1210, t::ROUGE_FONCE);
            t::texte_court(draw, h, [r[0] + 5.0, r[1] + 5.0], 7, false, t::TEXTE, l - 22.0);
            y += 20.0;
        }
    }

    let x = cx + 264.0;
    let l = 124.0;
    t::encart(draw, [x, cy, l, 212.0]);
    t::titre(draw, "Blason", [x + 6.0, cy + 7.0, l - 12.0]);
    let Some(edition) = fiche.edition.clone() else {
        for (i, l2) in t::couper(&*draw, "Seul le chef du clan peut modifier le blason.", 7, false, l - 12.0).iter().enumerate() {
            t::texte(draw, l2, [x + 6.0, cy + 20.0 + i as f32 * 9.0], 7, false, t::DOUX);
        }
        return;
    };
    let mut y = cy + 18.0;
    for (i, (motif, teinte)) in edition.iter().enumerate() {
        let r = [x + 6.0, y, l - 12.0, 12.0];
        let choisi = i == fiche.calque;
        t::cadre(draw, r, if choisi { t::ACTIF } else { t::FOND }, if choisi { t::OR } else { t::LIGNE });
        zone(zones, r, Action::Calque(i));
        t::cadre(draw, [r[0] + 2.0, r[1] + 2.0, 8.0, 8.0], blason::couleur(*teinte), t::NOIR);
        t::texte_court(draw, blason::nom_motif(motif), [r[0] + 14.0, r[1] + 3.0], 6, false, t::TEXTE, 60.0);
        let fleches = [(r[0] + r[2] - 30.0, 0u8), (r[0] + r[2] - 20.0, 1), (r[0] + r[2] - 10.0, 2)];
        for (fx, genre) in fleches {
            let b = [fx, r[1] + 1.0, 9.0, 10.0];
            let survol = t::dans(b, souris);
            let couleur = if survol { t::OR_CLAIR } else { t::DOUX };
            match genre {
                0 => {
                    draw.fill([b[0] + 4.0, b[1] + 3.0, 1.0, 1.0], couleur);
                    draw.fill([b[0] + 3.0, b[1] + 4.0, 3.0, 1.0], couleur);
                    draw.fill([b[0] + 2.0, b[1] + 5.0, 5.0, 1.0], couleur);
                    zone(zones, b, Action::Deplacer(i, -1));
                }
                1 => {
                    draw.fill([b[0] + 2.0, b[1] + 4.0, 5.0, 1.0], couleur);
                    draw.fill([b[0] + 3.0, b[1] + 5.0, 3.0, 1.0], couleur);
                    draw.fill([b[0] + 4.0, b[1] + 6.0, 1.0, 1.0], couleur);
                    zone(zones, b, Action::Deplacer(i, 1));
                }
                _ => {
                    for k in 0..5 {
                        let k = k as f32;
                        draw.fill([b[0] + 2.0 + k, b[1] + 2.0 + k, 1.0, 1.0], couleur);
                        draw.fill([b[0] + 6.0 - k, b[1] + 2.0 + k, 1.0, 1.0], couleur);
                    }
                    zone(zones, b, Action::RetirerCalque(i));
                }
            }
        }
        y += 13.0;
    }
    if edition.len() < blason::MAX_CALQUES {
        bouton_action(
            zones,
            draw,
            [x + 6.0, y + 1.0, l - 12.0, 14.0],
            &format!("+ Ajouter un calque ({} / {})", edition.len(), blason::MAX_CALQUES),
            Style::Brun,
            souris,
            Action::AjouterCalque,
        );
        y += 17.0;
    }
    t::texte(draw, "COULEUR", [x + 6.0, y + 3.0], 6, true, t::OR);
    y += 12.0;
    let teinte = edition.get(fiche.calque).map_or(15, |c| c.1);
    for (i, _) in blason::COULEURS.iter().enumerate() {
        let r = [x + 6.0 + (i % 8) as f32 * 14.0, y + (i / 8) as f32 * 14.0, 13.0, 13.0];
        t::carre_couleur(draw, [r[0], r[1], 13.0], blason::couleur(i as u8), i as u8 == teinte);
        zone(zones, r, Action::Teinte(i as u8));
    }
    y += 30.0;
    t::texte(draw, "MOTIF", [x + 6.0, y], 6, true, t::OR);
    y += 9.0;
    let rangs = blason::MOTIFS.len().div_ceil(5);
    fiche.defile_motifs = fiche.defile_motifs.min(rangs.saturating_sub(1));
    let grille = [x + 6.0, y, l - 12.0, 25.0];
    defilable(grille, 2);
    let actuel = edition.get(fiche.calque).map(|c| c.0.clone()).unwrap_or_default();
    for (i, (id, _)) in blason::MOTIFS.iter().enumerate().skip(fiche.defile_motifs * 5).take(5) {
        let j = i - fiche.defile_motifs * 5;
        let r = [x + 6.0 + (j % 5) as f32 * 23.0, y + (j / 5) as f32 * 25.0, 22.0, 24.0];
        t::cadre(draw, r, t::CASE, if *id == actuel { t::OR } else { t::BORD });
        blason::dessiner(draw, c.fond, &[(id.to_string(), teinte)], [r[0] + 5.0, r[1] + 1.0], 1);
        zone(zones, r, Action::Motif(id.to_string()));
    }
    y += 27.0;
    let devise = [x + 6.0, y, l - 12.0, 15.0];
    champ_texte(draw, devise, &fiche.devise, "Devise du clan…", fiche.focus == Some(Champ::Devise), fiche.image);
    zone(zones, devise, Action::Focus(Champ::Devise));
    y += 18.0;
    bouton_action(zones, draw, [x + 6.0, y, 54.0, 15.0], "Enregistrer", Style::Or, souris, Action::Enregistrer);
    bouton_action(zones, draw, [x + 64.0, y, 54.0, 15.0], "Annuler", Style::Brun, souris, Action::AnnulerBlason);
    if fiche
        .confirmation
        .as_ref()
        .is_some_and(|(v, _)| v == "quitter_blason")
    {
        let r = [x + 4.0, cy + 16.0, l - 8.0, 24.0];
        t::cadre(draw, r, 0xFF2A1210, t::ROUGE_FONCE);
        t::texte_centre(draw, "Blason non enregistré.", [r[0], r[1] + 3.0, r[2], 7.0], 6, false, t::TEXTE);
        t::texte_centre(draw, "Clique encore pour quitter.", [r[0], r[1] + 13.0, r[2], 7.0], 6, false, t::BRAISE);
    }
}

fn sans_clan(
    fiche: &mut Fiche,
    d: &Donnees,
    draw: &mut dyn DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [cx, cy]: [f32; 2],
    souris: [f32; 2],
) {
    t::encart(draw, [cx, cy, 180.0, 212.0]);
    t::titre(draw, "Fonder un clan", [cx + 8.0, cy + 8.0, 164.0]);
    let note = format!(
        "Tu ne fais partie d'aucun clan. Un clan réunit au plus {} membres et peut prêter allégeance à un royaume. Sans royaume, personne ne peut t'attaquer.",
        royaumes::membres_max_clan()
    );
    let mut y = cy + 22.0;
    for l in t::couper(&*draw, &note, 7, false, 164.0).iter() {
        t::texte(draw, l, [cx + 8.0, y], 7, false, t::DOUX);
        y += 10.0;
    }
    y += 6.0;
    let r = [cx + 8.0, y, 164.0, 17.0];
    champ_texte(draw, r, &fiche.nom_clan, "Nom de ton futur clan…", fiche.focus == Some(Champ::Clan), fiche.image);
    zone(zones, r, Action::Focus(Champ::Clan));
    let texte = "Fonder le clan";
    bouton_action(zones, draw, [cx + 8.0, y + 22.0, 164.0, 17.0], texte, Style::Or, souris, Action::Clan("fonder".into(), String::new()));

    let x = cx + 188.0;
    t::encart(draw, [x, cy, 200.0, 212.0]);
    t::titre(draw, &format!("Invitations · {}", d.invitations.len()), [x + 8.0, cy + 8.0, 184.0]);
    if d.invitations.is_empty() {
        t::texte(draw, "Aucune invitation pour l'instant.", [x + 8.0, cy + 22.0], 7, false, t::DOUX);
    }
    for (i, (id, nom)) in d.invitations.iter().take(7).enumerate() {
        let r = [x + 8.0, cy + 21.0 + i as f32 * 24.0, 184.0, 22.0];
        t::cadre(draw, r, t::FOND, t::LIGNE);
        t::texte_court(draw, &format!("Le clan « {nom} » t'invite."), [r[0] + 5.0, r[1] + 7.0], 7, false, t::TEXTE, 90.0);
        bouton_action(zones, draw, [r[0] + r[2] - 90.0, r[1] + 4.0, 44.0, 14.0], "Accepter", Style::Or, souris, Action::Clan("accepter".into(), id.to_string()));
        bouton_action(zones, draw, [r[0] + r[2] - 44.0, r[1] + 4.0, 41.0, 14.0], "Refuser", Style::Brun, souris, Action::Clan("refuser".into(), id.to_string()));
    }
}

fn royaume(
    fiche: &mut Fiche,
    draw: &mut dyn DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [cx, cy]: [f32; 2],
    souris: [f32; 2],
) {
    let d = fiche.donnees.clone();
    let Some(info) = &d.royaume else {
        t::encart(draw, [cx, cy, 388.0, 212.0]);
        t::titre(draw, "Les royaumes", [cx + 9.0, cy + 8.0, 370.0]);
        t::texte(draw, "Tu n'es sujet d'aucun royaume. Rejoins un clan lié à l'un d'eux pour prêter allégeance.", [cx + 9.0, cy + 21.0], 7, false, t::DOUX);
        for (i, r) in d.royaumes.iter().take(4).enumerate() {
            let x = cx + 9.0 + (i % 2) as f32 * 188.0;
            let y = cy + 34.0 + (i / 2) as f32 * 88.0;
            let carte = [x, y, 182.0, 84.0];
            t::cadre(draw, carte, t::FOND, t::BORD);
            draw.fill([x + 1.0, y + 1.0, 4.0, 82.0], 0xFF000000 | r.couleur);
            t::texte(draw, &r.nom, [x + 12.0, y + 7.0], 12, true, t::TEXTE);
            t::texte_court(draw, &r.maison, [x + 12.0, y + 22.0], 7, false, t::DOUX, 162.0);
            for (j, l) in t::couper(&*draw, &format!("« {} »", r.devise), 7, false, 162.0).iter().take(3).enumerate() {
                t::texte(draw, l, [x + 12.0, y + 36.0 + j as f32 * 9.0], 7, false, t::OR);
            }
        }
        return;
    };
    let b = [cx, cy, 388.0, 50.0];
    draw.fill(b, t::NOIR);
    draw.fill([b[0] + 1.0, b[1] + 1.0, b[2] - 2.0, b[3] - 2.0], 0xFF5A1D17);
    draw.fill([b[0] + 1.0, b[1] + 1.0, 140.0, b[3] - 2.0], 0xFF3A1410);
    draw.fill([b[0] + b[2] - 120.0, b[1] + 1.0, 119.0, b[3] - 2.0], 0xFF2A1210);
    draw.fill([b[0] + 1.0, b[1] + 1.0, b[2] - 2.0, 2.0], t::ROUGE_FONCE);
    draw.fill([b[0] + 1.0, b[1] + b[3] - 3.0, b[2] - 2.0, 2.0], 0xFF1B0A08);
    let e = [cx + 9.0, cy + 7.0, 34.0, 36.0];
    draw.fill([e[0] - 2.0, e[1] - 2.0, e[2] + 4.0, e[3] + 4.0], t::OR_FONCE);
    t::cadre(draw, e, 0xFF1B0A08, t::NOIR);
    t::icone(draw, "couronne", [e[0] + 5.0, e[1] + 6.0], 24.0, 255);
    t::texte(draw, "ROYAUME DE", [cx + 52.0, cy + 6.0], 7, true, t::OR);
    t::texte_ombre(draw, &info.nom, [cx + 52.0, cy + 14.0], 18, true, t::TEXTE);
    let sous = t::court(&*draw, &format!("{} · « {} »", info.maison, info.devise), 7, false, 230.0);
    t::texte(draw, &sous, [cx + 52.0, cy + 36.0], 7, false, 0xFFE0C8B0);
    let rang = d.rangs.get(info.rang as usize).cloned().unwrap_or_default().to_uppercase();
    t::texte_droite(draw, "TON RANG", [cx + 376.0, cy + 9.0], 6, false, 0xFFE0C8B0);
    let w = t::largeur(&*draw, &rang, 9, true) + 14.0;
    let badge = [cx + 376.0 - w, cy + 19.0, w, 17.0];
    t::relief(draw, badge, t::OR, t::OR_CLAIR, t::OR_FONCE);
    t::texte_centre(draw, &rang, badge, 9, true, t::FOND);

    let g = [cx, cy + 56.0, 200.0, 156.0];
    t::encart(draw, g);
    t::titre(draw, "Hiérarchie", [g[0] + 7.0, g[1] + 7.0, 186.0]);
    let n = d.rangs.len().max(1);
    let pas = 186.0 / n as f32;
    for (i, r) in d.rangs.iter().enumerate() {
        let x = g[0] + 7.0 + i as f32 * pas + pas / 2.0;
        let atteint = i <= info.rang as usize;
        if i + 1 < n {
            draw.fill([x + 7.0, g[1] + 25.0, pas - 14.0, 2.0], t::OR_FONCE);
        }
        t::relief(draw, [x - 7.0, g[1] + 19.0, 14.0, 14.0], if atteint { t::OR } else { t::RELIEF }, 0x4DFFFFFF, 0x59000000);
        t::texte_centre(draw, &(i + 1).to_string(), [x - 7.0, g[1] + 21.0, 14.0, 7.0], 7, true, t::FOND);
        t::texte_centre(draw, r, [x - pas / 2.0, g[1] + 36.0, pas, 7.0], 7, i == info.rang as usize, if i == info.rang as usize { t::OR_CLAIR } else { t::DOUX });
    }
    t::titre(draw, &format!("Sujets du royaume · {}", info.membres.len()), [g[0] + 7.0, g[1] + 50.0, 186.0]);
    let par_page = 4;
    let pages = info.membres.len().div_ceil(par_page).max(1);
    fiche.page = fiche.page.min(pages - 1);
    let seigneur = d.rangs.len().saturating_sub(1) as u8;
    let liste = [g[0] + 7.0, g[1] + 61.0, 186.0, 88.0];
    defilable(liste, 3);
    for (i, (cle, nom, r)) in info.membres.iter().skip(fiche.page * par_page).take(par_page).enumerate() {
        let y = liste[1] + i as f32 * 21.0;
        t::texte_court(draw, nom, [liste[0], y + 5.0], 7, false, t::TEXTE, 86.0);
        let nom_rang = d.rangs.get(*r as usize).cloned().unwrap_or_default();
        t::texte_droite(draw, &nom_rang, [liste[0] + 140.0, y + 6.0], 6, false, t::OR);
        if info.seigneur && *r < seigneur {
            if *r + 1 < seigneur {
                let b = [liste[0] + 144.0, y + 2.0, 20.0, 15.0];
                t::bouton(draw, b, "+", Style::Brun, t::dans(b, souris));
                zone(zones, b, Action::Royaume("promouvoir".into(), cle.clone()));
            }
            if *r > 0 {
                let b = [liste[0] + 166.0, y + 2.0, 20.0, 15.0];
                t::bouton(draw, b, "−", Style::Brun, t::dans(b, souris));
                zone(zones, b, Action::Royaume("retrograder".into(), cle.clone()));
            }
        }
        draw.fill([liste[0], y + 19.0, 186.0, 1.0], t::LIGNE);
    }
    if pages > 1 {
        t::texte_droite(draw, &format!("page {} / {}", fiche.page + 1, pages), [g[0] + 193.0, g[1] + 52.0], 6, false, t::SOMBRE);
    }

    let x = cx + 208.0;
    let l = 180.0;
    let gu = [x, cy + 56.0, l, 58.0];
    t::encart(draw, gu);
    t::titre(draw, "Guerres en cours", [x + 7.0, gu[1] + 7.0, l - 14.0]);
    let mut lignes: Vec<(String, u32)> = info.ennemis.iter().map(|e| (format!("{} contre {}", info.nom, e), t::TEXTE)).collect();
    lignes.extend(info.hostilites.iter().map(|h| (h.clone(), t::BRAISE)));
    if lignes.is_empty() {
        t::texte(draw, "Le royaume est en paix.", [x + 7.0, gu[1] + 22.0], 7, false, t::DOUX);
    }
    for (i, (texte, couleur)) in lignes.iter().take(2).enumerate() {
        let r = [x + 7.0, gu[1] + 18.0 + i as f32 * 19.0, l - 14.0, 17.0];
        t::cadre(draw, r, 0xFF2A1210, t::ROUGE_FONCE);
        t::icone(draw, "epee", [r[0] + 4.0, r[1] + 5.0], 8.0, 255);
        t::texte_court(draw, texte, [r[0] + 16.0, r[1] + 6.0], 7, false, *couleur, l - 34.0);
    }
    let de = [x, cy + 120.0, l, 92.0];
    t::encart(draw, de);
    t::titre(draw, "Déclarer un clan hostile · 48 h", [x + 7.0, de[1] + 7.0, l - 14.0]);
    if !info.seigneur {
        for (i, l2) in t::couper(&*draw, "Seul le seigneur du royaume peut déclarer une hostilité.", 7, false, l - 14.0).iter().enumerate() {
            t::texte(draw, l2, [x + 7.0, de[1] + 21.0 + i as f32 * 9.0], 7, false, t::DOUX);
        }
        return;
    }
    t::texte(draw, "Clan visé", [x + 7.0, de[1] + 19.0], 6, false, t::DOUX);
    let possibles: Vec<_> = info.clans.iter().filter(|c| c.3).collect();
    if possibles.is_empty() {
        t::texte(draw, "Aucun clan à viser.", [x + 7.0, de[1] + 29.0], 7, false, t::SOMBRE);
    }
    for (i, (id, nom, etat, _)) in possibles.iter().take(2).enumerate() {
        let r = [x + 7.0, de[1] + 26.0 + i as f32 * 14.0, l - 14.0, 13.0];
        let choisi = fiche.vise == id.to_string();
        t::cadre(draw, r, if choisi { t::ACTIF } else { t::CASE }, if choisi { t::OR } else { t::BORD });
        t::texte_court(draw, nom, [r[0] + 4.0, r[1] + 3.0], 7, false, t::TEXTE, 94.0);
        t::texte_droite_court(draw, etat, [r[0] + r[2] - 4.0, r[1] + 4.0], 6, false, t::PALE, 60.0);
        zone(zones, r, Action::Viser(id.to_string()));
    }
    let m = [x + 7.0, de[1] + 56.0, l - 14.0, 15.0];
    champ_texte(draw, m, &fiche.motif, "Pourquoi cette hostilité ?", fiche.focus == Some(Champ::Motif), fiche.image);
    zone(zones, m, Action::Focus(Champ::Motif));
    let texte = if confirme(fiche, "hostilite", &fiche.vise) { "Confirmer ?" } else { "Déclarer l'hostilité" };
    let b = [x + 7.0, de[1] + 74.0, l - 14.0, 15.0];
    if fiche.vise.is_empty() {
        t::relief(draw, b, 0xFF3A1F1A, 0xFF4A2A22, 0xFF241210);
        t::texte_centre(draw, texte, b, 7, false, t::SOMBRE);
    } else {
        bouton_action(zones, draw, b, texte, Style::Rouge, souris, Action::Royaume("hostilite".into(), fiche.vise.clone()));
    }
}

fn quetes(
    fiche: &mut Fiche,
    draw: &mut dyn DrawContext,
    zones: &mut Vec<([f32; 4], Action)>,
    [cx, cy]: [f32; 2],
    souris: [f32; 2],
) {
    let entrees = crate::journal::entrees();
    let en_cours = entrees.iter().filter(|e| !e.finie).count();
    let finies = entrees.len() - en_cours;
    t::encart(draw, [cx, cy, 150.0, 212.0]);
    for (i, (texte, terminees)) in [(format!("En cours · {en_cours}"), false), (format!("Terminées · {finies}"), true)]
        .iter()
        .enumerate()
    {
        let r = [cx + 1.0 + i as f32 * 74.0, cy + 1.0, 74.0, 18.0];
        let actif = fiche.terminees == *terminees;
        if actif {
            t::relief(draw, r, t::OR, t::OR_CLAIR, t::OR_FONCE);
        } else {
            draw.fill(r, t::FOND);
        }
        t::texte_centre(draw, texte, r, 7, actif, if actif { t::FOND } else { t::DOUX });
        zone(zones, r, Action::Terminees(*terminees));
    }
    draw.fill([cx + 1.0, cy + 19.0, 148.0, 1.0], t::NOIR);
    let liste: Vec<&crate::logique::EntreeJournal> = entrees.iter().filter(|e| e.finie == fiche.terminees).collect();
    if !liste.iter().any(|e| e.id == fiche.quete) {
        fiche.quete = liste.first().map(|e| e.id.clone()).unwrap_or_default();
    }
    let mut lignes: Vec<Option<&crate::logique::EntreeJournal>> = Vec::new();
    let mut chapitres: Vec<String> = Vec::new();
    for e in &liste {
        let c = if e.chapitre.is_empty() { "Divers".to_string() } else { e.chapitre.clone() };
        if !chapitres.contains(&c) {
            chapitres.push(c);
        }
    }
    let mut titres = Vec::new();
    for c in &chapitres {
        lignes.push(None);
        titres.push(c.clone());
        for e in &liste {
            let ce = if e.chapitre.is_empty() { "Divers" } else { e.chapitre.as_str() };
            if ce == c {
                lignes.push(Some(e));
                titres.push(String::new());
            }
        }
    }
    let zone_liste = [cx + 1.0, cy + 21.0, 148.0, 189.0];
    defilable(zone_liste, 4);
    let places = 11;
    fiche.defile_quetes = fiche.defile_quetes.min(lignes.len().saturating_sub(places));
    let mut y = cy + 23.0;
    for (i, ligne) in lignes.iter().enumerate().skip(fiche.defile_quetes).take(places) {
        match ligne {
            None => {
                t::texte_court(draw, &titres[i].to_uppercase(), [cx + 6.0, y + 6.0], 6, false, t::PALE, 136.0);
            }
            Some(e) => {
                let r = [cx + 1.0, y, 148.0, 16.0];
                let choisie = e.id == fiche.quete;
                if choisie {
                    draw.fill(r, t::ACTIF);
                    draw.fill([r[0], r[1], 2.0, r[3]], t::OR);
                } else if t::dans(r, souris) {
                    draw.fill(r, 0xFF1F1813);
                }
                let (couleur, etiquette) = if e.finie {
                    (t::SOMBRE, "")
                } else if e.prete {
                    (t::VERT, "Prête")
                } else if e.repetable {
                    (t::BLEU, "Répétable")
                } else {
                    (t::OR, "")
                };
                t::puce(draw, [r[0] + 6.0, r[1] + 6.0], couleur, t::NOIR);
                let we = t::largeur(&*draw, etiquette, 6, false);
                t::texte_court(draw, &e.titre, [r[0] + 14.0, r[1] + 4.0], 7, false, if choisie { t::OR_CLAIR } else { t::TEXTE }, 126.0 - we);
                t::texte_droite(draw, etiquette, [r[0] + r[2] - 5.0, r[1] + 5.0], 6, false, couleur);
                zone(zones, r, Action::Quete(e.id.clone()));
            }
        }
        y += 16.0;
    }
    if liste.is_empty() {
        t::texte(draw, if fiche.terminees { "Aucune quête terminée." } else { "Aucune quête en cours." }, [cx + 6.0, cy + 26.0], 7, false, t::DOUX);
    }

    let x = cx + 158.0;
    let l = 230.0;
    t::encart(draw, [x, cy, l, 212.0]);
    let Some(e) = liste.iter().find(|e| e.id == fiche.quete) else {
        return;
    };
    let chapitre = if e.chapitre.is_empty() { "Divers".to_string() } else { e.chapitre.clone() };
    t::texte(draw, &chapitre.to_uppercase(), [x + 9.0, cy + 8.0], 6, false, t::PALE);
    let mut y = cy + 18.0;
    for l2 in t::couper(&*draw, &e.titre, 14, true, l - 18.0).iter().take(2) {
        t::texte(draw, l2, [x + 9.0, y], 14, true, t::OR_CLAIR);
        y += 15.0;
    }
    y += 3.0;
    let texte = t::couper(&*draw, &e.description, 7, false, l - 30.0);
    let n = texte.len().clamp(1, 4);
    let p = [x + 9.0, y, l - 18.0, n as f32 * 9.5 + 10.0];
    t::parchemin(draw, p);
    for (i, l2) in texte.iter().take(4).enumerate() {
        t::texte(draw, l2, [p[0] + 6.0, p[1] + 5.0 + i as f32 * 9.5], 7, false, t::ENCRE_PARCHEMIN);
    }
    y = p[1] + p[3] + 7.0;
    t::titre(draw, "Objectifs", [x + 9.0, y, l - 18.0]);
    y += 12.0;
    for (objectif, fait, total) in e.objectifs.iter().take(3) {
        let fini = fait >= total;
        let compte = format!("{fait}/{total}");
        let texte = if fini { format!("✓ {objectif}") } else { objectif.clone() };
        t::texte_court(draw, &texte, [x + 9.0, y], 7, false, if fini { t::DOUX } else { t::TEXTE }, l - 50.0);
        t::texte_droite(draw, &compte, [x + l - 9.0, y], 7, true, if fini { t::VERT } else { t::OR });
        let part = if *total == 0 { 1.0 } else { *fait as f32 / *total as f32 };
        t::barre(draw, [x + 9.0, y + 10.0, l - 18.0, 4.0], part, if fini { t::VERT } else { t::OR });
        y += 19.0;
    }
    let yb = cy + 180.0;
    if !e.recompenses.is_empty() {
        t::titre(draw, "Récompenses", [x + 9.0, yb - 2.0, 120.0]);
        let mut rx = x + 9.0;
        for r in e.recompenses.iter().take(3) {
            let s = t::court(&*draw, r, 6, false, 80.0);
            let w = t::largeur(&*draw, &s, 6, false) + 10.0;
            if rx + w > x + l - 128.0 {
                break;
            }
            t::cadre(draw, [rx, yb + 12.0, w, 16.0], t::CASE, t::BORD);
            t::texte(draw, &s, [rx + 5.0, yb + 17.0], 6, false, t::EMERAUDE);
            rx += w + 3.0;
        }
    }
    if !e.finie {
        let suivie = fiche.suivie == e.id;
        bouton_action(zones, draw, [x + l - 124.0, yb + 10.0, 54.0, 18.0], if suivie { "Suivie" } else { "Suivre" }, Style::Or, souris, Action::Suivre(e.id.clone()));
        let texte = if confirme(fiche, "abandon", &e.id) { "Confirmer ?" } else { "Abandonner" };
        bouton_action(zones, draw, [x + l - 67.0, yb + 10.0, 58.0, 18.0], texte, Style::Rouge, souris, Action::Abandonner(e.id.clone()));
    }
}
