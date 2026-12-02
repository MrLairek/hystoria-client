#!/usr/bin/env python3
import gzip
import json
import shutil
import struct
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from nbt_butin import _read, _write, add_villager, lower_door, raise_box, set_loot_table

ICI = Path(__file__).parent
DATA = ICI.parent / "package" / "data"
DOSSIERS = ["centre", "chemins", "fin_chemins", "batiments", "decorations"]
VANILLE = {
    "village_plains": "village_plains",
    "village_desert": "village_desert",
    "village_savanna": "village_savanna",
    "village_snowy": "village_snowy",
    "village_taiga": "village_taiga",
}


def ecrire(chemin, contenu):
    chemin.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(contenu, (dict, list)):
        chemin.write_text(json.dumps(contenu, indent=2, ensure_ascii=False))
    else:
        chemin.write_bytes(contenu)


def transformer(brut, peuple, metier):
    data = gzip.decompress(brut) if brut[:2] == b"\x1f\x8b" else brut
    nom, pos = _read(data, 1, 8)
    racine, _ = _read(data, pos, data[0])
    ancien = b"village_medieval:village/"
    nouveau = f"hystoria:village/{peuple}/".encode()

    def parcourir(genre, valeur):
        if genre == 8:
            return valeur.replace(ancien, nouveau) if valeur.startswith(ancien) else valeur
        if genre == 9:
            sous, liste = valeur
            return sous, [parcourir(sous, v) for v in liste]
        if genre == 10:
            if valeur.get(b"id") == (8, b"minecraft:villager"):
                marques = [b"hystoria_villageois", f"hv_{peuple}".encode()]
                if metier:
                    marques.append(f"hv_metier_{metier}".encode())
                return {
                    b"id": (8, b"hystoria:pnj"),
                    b"Tags": (9, (8, marques)),
                    b"PersistenceRequired": (1, b"\x01"),
                    b"DespawnDelay": (3, struct.pack(">i", 0)),
                    b"Offers": (10, {b"Recipes": (9, (10, []))}),
                }
            return {k: (g, parcourir(g, v)) for k, (g, v) in valeur.items()}
        return valeur

    racine = parcourir(data[0], racine)
    sortie = bytes([data[0]]) + _write(8, nom) + _write(data[0], racine)
    return gzip.compress(sortie, mtime=0)


MARGE = 2
CHEMINS = ["dirt_path", "gravel", "coarse_dirt"]


def entier(v):
    return struct.unpack(">i", v)[0]


def bruit(graine, x, z, pas):
    def h(i, j):
        v = (i * 374761393 + j * 668265263 + graine * 2147483647) & 0xFFFFFFFF
        v = ((v ^ (v >> 13)) * 1274126177) & 0xFFFFFFFF
        return ((v ^ (v >> 16)) & 0xFFFF) / 65535

    fx, fz = x / pas, z / pas
    i, j = int(fx // 1), int(fz // 1)
    tx, tz = fx - i, fz - j
    haut = h(i, j) * (1 - tx) + h(i + 1, j) * tx
    bas = h(i, j + 1) * (1 - tx) + h(i + 1, j + 1) * tx
    return haut * (1 - tz) + bas * tz


def paver(brut, centre, graine):
    data = gzip.decompress(brut) if brut[:2] == b"\x1f\x8b" else brut
    nom, pos = _read(data, 1, 8)
    racine, _ = _read(data, pos, data[0])
    palette = racine[b"palette"][1][1]
    blocs = racine[b"blocks"][1][1]
    taille = racine[b"size"][1][1]
    sx, sz = entier(taille[0]), entier(taille[2])
    noms = [etat[b"id"][1] for etat in palette]
    jigsaws = []
    for bloc in blocs:
        x, y, z = (entier(v) for v in bloc[b"pos"][1][1])
        if y == 0 and noms[entier(bloc[b"state"][1])] == b"minecraft:jigsaw":
            jigsaws.append((x, z, bloc[b"nbt"][1][b"name"][1]))
    axe = "x"
    for x, z, n in jigsaws:
        if n == b"village:entree" and x in (0, sx - 1):
            axe = "z"
    if not centre:
        for bloc in blocs:
            p = bloc[b"pos"][1][1]
            i = 0 if axe == "x" else 2
            p[i] = struct.pack(">i", entier(p[i]) + MARGE)
        for entite in racine.get(b"entities", (9, (10, [])))[1][1]:
            p = entite[b"blockPos"][1][1]
            i = 0 if axe == "x" else 2
            p[i] = struct.pack(">i", entier(p[i]) + MARGE)
            q = entite[b"pos"][1][1]
            q[i] = struct.pack(">d", struct.unpack(">d", q[i])[0] + MARGE)
        if axe == "x":
            sx += 2 * MARGE
            taille[0] = struct.pack(">i", sx)
        else:
            sz += 2 * MARGE
            taille[2] = struct.pack(">i", sz)
        ancien = {}
        for bloc in blocs:
            x, y, z = (entier(v) for v in bloc[b"pos"][1][1])
            if y != 0 or noms[entier(bloc[b"state"][1])] != b"minecraft:jigsaw":
                continue
            p = bloc[b"pos"][1][1]
            if axe == "x" and x in (MARGE, sx - 1 - MARGE):
                ancien[x, z] = 0 if x == MARGE else sx - 1
                p[0] = struct.pack(">i", ancien[x, z])
            if axe == "z" and z in (MARGE, sz - 1 - MARGE):
                ancien[x, z] = 0 if z == MARGE else sz - 1
                p[2] = struct.pack(">i", ancien[x, z])
    sol = {}
    for bloc in blocs:
        x, y, z = (entier(v) for v in bloc[b"pos"][1][1])
        if y == 0:
            sol[x, z] = bloc
    cx, cz = (sx - 1) // 2, (sz - 1) // 2
    coeur = set()
    for bloc in sol.values():
        if noms[entier(bloc[b"state"][1])] != b"minecraft:jigsaw":
            continue
        if bloc[b"nbt"][1][b"name"][1] not in (b"village:entree", b"village:sortie"):
            continue
        x, _, z = (entier(v) for v in bloc[b"pos"][1][1])
        if z in (0, sz - 1):
            ligne = [(x, i) for i in range(min(z, cz), max(z, cz) + 1)]
            ligne += [(i, cz) for i in range(min(x, cx), max(x, cx) + 1)]
        else:
            ligne = [(i, z) for i in range(min(x, cx), max(x, cx) + 1)]
            ligne += [(cx, i) for i in range(min(z, cz), max(z, cz) + 1)]
        coeur |= {(i + dx, j + dz) for i, j in ligne for dx in (-1, 0, 1) for dz in (-1, 0, 1)}
    if centre:
        coeur |= {(x, z) for x in range(sx) for z in range(sz) if abs(x - cx) <= 2 and abs(z - cz) <= 2}
    coeur = {(x, z) for x, z in coeur if 0 <= x < sx and 0 <= z < sz}
    bord = {(x + dx, z + dz) for x, z in coeur for dx in (-1, 0, 1) for dz in (-1, 0, 1)}
    bord = {(x, z) for x, z in bord - coeur if 0 <= x < sx and 0 <= z < sz}

    def etat(bloc_id):
        for indice, e in enumerate(palette):
            if e[b"id"][1] == bloc_id and b"properties" not in e:
                return struct.pack(">i", indice)
        palette.append({b"id": (8, bloc_id)})
        noms.append(bloc_id)
        return struct.pack(">i", len(palette) - 1)

    def matiere(x, z):
        a = bruit(graine, x, z, 2.5)
        b = bruit(graine + 7, x, z, 1.5)
        if (x, z) in coeur:
            if bruit(graine + 13, x, z, 0.5) > 0.97:
                return "gravel"
            return "coarse_dirt" if a > 0.85 else "dirt_path"
        if a > 0.62:
            return "coarse_dirt"
        if b > 0.5:
            return "dirt_path"
        return "grass_block"

    for x in range(sx):
        for z in range(sz):
            bloc = sol.get((x, z))
            if bloc is not None and noms[entier(bloc[b"state"][1])] == b"minecraft:jigsaw":
                continue
            if (x, z) in coeur or (x, z) in bord:
                id_ = f"minecraft:{matiere(x, z)}".encode()
            elif bloc is not None:
                id_ = b"minecraft:grass_block"
            else:
                continue
            if bloc is None:
                bloc = {b"pos": (9, (3, [struct.pack(">i", x), struct.pack(">i", 0), struct.pack(">i", z)]))}
                blocs.append(bloc)
                sol[x, z] = bloc
            bloc[b"state"] = (3, etat(id_))
    sortie = bytes([data[0]]) + _write(8, nom) + _write(data[0], racine)
    return gzip.compress(sortie, mtime=0)


def processeur():
    regles = []
    for bloc in CHEMINS:
        for lieu, resultat in (("water", "spruce_planks"), ("lava", "cobblestone")):
            regles.append({
                "input_predicate": {"predicate_type": "minecraft:block_match", "block": f"minecraft:{bloc}"},
                "location_predicate": {"predicate_type": "minecraft:block_match", "block": f"minecraft:{lieu}"},
                "output_state": {"id": f"minecraft:{resultat}"},
            })
    regles.append({
        "input_predicate": {"predicate_type": "minecraft:block_match", "block": "minecraft:grass_block"},
        "location_predicate": {"predicate_type": "minecraft:block_match", "block": "minecraft:water"},
        "output_state": {"id": "minecraft:water", "properties": {"level": "0"}},
    })
    ecrire(DATA / "hystoria/worldgen/processor_list/village/chemin.json",
           {"processors": [{"processor_type": "minecraft:rule", "rules": regles}]})


def nombre(valeur):
    if isinstance(valeur, int):
        return valeur
    return {"type": "minecraft:uniform", "min": valeur[0], "max": valeur[1]}


def butins(reglages):
    for cle, table in reglages.items():
        entrees = []
        for objet in table["objets"]:
            if objet["objet"] == "rien":
                entrees.append({"type": "minecraft:empty", "weight": objet.get("poids", 1)})
                continue
            nom = objet["objet"] if ":" in objet["objet"] else f"minecraft:{objet['objet']}"
            entree = {"type": "minecraft:item", "name": nom, "weight": objet.get("poids", 1)}
            if "quantite" in objet:
                entree["functions"] = [{"function": "minecraft:set_count", "count": nombre(objet["quantite"])}]
            entrees.append(entree)
        ecrire(DATA / "hystoria/loot_table/chests/village" / f"{cle}.json", {
            "type": "minecraft:chest",
            "pools": [{"rolls": nombre(table.get("tirages", [3, 6])), "entries": entrees}],
        })


def main():
    config = tomllib.loads((ICI / "config.toml").read_text())
    reglages_butin = json.loads((ICI / "butin.json").read_text())
    for vieux in [DATA / "hystoria/structure/village", DATA / "hystoria/worldgen/template_pool/village",
                  DATA / "hystoria/worldgen/structure", DATA / "hystoria/worldgen/structure_set",
                  DATA / "hystoria/worldgen/processor_list/village", DATA / "hystoria/tags/worldgen/biome/has",
                  DATA / "hystoria/loot_table/chests/village", DATA / "minecraft/tags/worldgen/biome/has_structure"]:
        shutil.rmtree(vieux, ignore_errors=True)
    butins(reglages_butin)
    processeur()
    poids = config.get("poids", {})
    metiers = config.get("metiers", {})
    for peuple, reglage in config["peuples"].items():
        for dossier in DOSSIERS:
            elements = []
            for source in sorted((ICI / "nbt/village" / dossier).glob("*.nbt")):
                nom = source.stem
                brut = source.read_bytes()
                if nom in reglages_butin:
                    brut, _ = set_loot_table(brut, f"hystoria:chests/village/{nom}")
                metier = None
                if dossier == "batiments":
                    if nom in metiers:
                        brut, _ = add_villager(brut)
                        metier = metiers[nom]
                    brut, _ = lower_door(brut)
                chemin = dossier in ("chemins", "fin_chemins")
                if dossier in ("centre", "chemins", "fin_chemins"):
                    brut = paver(brut, dossier == "centre", sum(nom.encode()))
                if chemin:
                    brut = raise_box(brut, 12)
                brut = transformer(brut, peuple, metier)
                lieu = f"village/{peuple}/{dossier}/{nom}"
                ecrire(DATA / "hystoria/structure" / f"{lieu}.nbt", brut)
                elements.append({"weight": int(poids.get(nom, 1)), "element": {
                    "element_type": "minecraft:single_pool_element",
                    "location": f"hystoria:{lieu}",
                    "projection": "terrain_matching" if chemin else "rigid",
                    "processors": "hystoria:village/chemin" if dossier in ("centre", "chemins", "fin_chemins") else "minecraft:empty",
                }})
            vides = config.get("emplacements_vides", 0)
            if dossier == "batiments" and elements and vides:
                elements.append({"weight": vides, "element": {"element_type": "minecraft:empty_pool_element"}})
            if not elements:
                elements = [{"weight": 1, "element": {"element_type": "minecraft:empty_pool_element"}}]
            repli = f"hystoria:village/{peuple}/fin_chemins" if dossier == "chemins" else "minecraft:empty"
            ecrire(DATA / f"hystoria/worldgen/template_pool/village/{peuple}/{dossier}.json",
                   {"fallback": repli, "elements": elements})
        nom = f"village_{peuple}"
        ecrire(DATA / f"hystoria/tags/worldgen/biome/has/{nom}.json", {"values": reglage["biomes"]})
        ecrire(DATA / f"hystoria/worldgen/structure/{nom}.json", {
            "type": "minecraft:jigsaw",
            "biomes": f"#hystoria:has/{nom}",
            "step": "surface_structures",
            "spawn_overrides": {},
            "terrain_adaptation": "beard_thin",
            "start_pool": f"hystoria:village/{peuple}/centre",
            "size": config.get("taille", 5),
            "start_height": {"absolute": 0},
            "project_start_to_heightmap": "WORLD_SURFACE_WG",
            "max_distance_from_center": config.get("rayon", 64),
            "use_expansion_hack": False,
        })
        ecrire(DATA / f"hystoria/worldgen/structure_set/added/{nom}.json", {
            "sunrise:add_to": "minecraft:villages",
            "structures": [{"structure": f"hystoria:{nom}", "weight": 1}],
        })
    for cible in config.get("remplace", []):
        ecrire(DATA / f"minecraft/tags/worldgen/biome/has_structure/{VANILLE[cible]}.json",
               {"replace": True, "values": []})


if __name__ == "__main__":
    main()
