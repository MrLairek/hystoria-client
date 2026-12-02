#!/usr/bin/env python3
import json
import shutil
from pathlib import Path

ICI = Path(__file__).parent
DATA = ICI.parent / "package" / "data" / "hystoria" / "worldgen"
M = "minecraft:"
H = "hystoria:"

ORES = [M + n for n in [
    "ore_dirt", "ore_gravel", "ore_granite_upper", "ore_granite_lower", "ore_diorite_upper", "ore_diorite_lower",
    "ore_andesite_upper", "ore_andesite_lower", "ore_tuff", "ore_coal_upper", "ore_coal_lower", "ore_iron_upper",
    "ore_iron_middle", "ore_iron_small", "ore_gold", "ore_gold_lower", "ore_redstone", "ore_redstone_lower",
    "ore_diamond", "ore_diamond_medium", "ore_diamond_large", "ore_diamond_buried", "ore_lapis", "ore_lapis_buried",
    "ore_copper", "underwater_magma", "disk_sand", "disk_clay", "disk_gravel"]]


def etapes(vegetation, sous_sol=()):
    return [
        [],
        [M + "lake_lava_underground"],
        [M + "amethyst_geode"],
        [M + "monster_room", M + "monster_room_deep"],
        [],
        [],
        ORES + list(sous_sol),
        [],
        [M + "spring_water"],
        vegetation,
        [M + "freeze_top_layer"],
    ]


def nombre(n, mini=None):
    if mini is None:
        return n
    return {"type": M + "uniform", "min_inclusive": mini, "max_inclusive": n}


def ecart(x, y=3):
    t = lambda m: {"type": M + "trapezoid", "min": -m, "max": m, "plateau": 0}
    return {"type": M + "offset", "x": t(x), "y": t(y), "z": t(x)}


def arbres(feature, repartition, sapling):
    return {"feature": feature, "placement": [
        {"type": M + "count", "count": {"type": M + "weighted_list",
                                         "distribution": [{"data": d, "weight": w} for d, w in repartition]}},
        {"type": M + "in_square"},
        {"type": M + "surface_water_depth_filter", "max_water_depth": 0},
        {"type": M + "heightmap", "heightmap": "OCEAN_FLOOR"},
        {"type": M + "block_predicate_filter", "predicate": {"type": M + "would_survive", "state": sapling}},
        {"type": M + "biome"},
    ]}


def touffes(feature, rarete, essais, rayon, sur_herbe=False):
    filtre = {"type": M + "matching_block_tag", "tag": M + "air"}
    if sur_herbe:
        filtre = {"type": M + "all_of", "predicates": [filtre, {
            "type": M + "matching_blocks", "blocks": M + "grass_block", "offset": [0, -1, 0]}]}
    return {"feature": feature, "placement": [
        {"type": M + "rarity_filter", "chance": rarete},
        {"type": M + "in_square"},
        {"type": M + "heightmap", "heightmap": "MOTION_BLOCKING"},
        {"type": M + "biome"},
        {"type": M + "count", "count": essais},
        ecart(rayon),
        {"type": M + "block_predicate_filter", "predicate": filtre},
    ]}


def rochers(feature, nombre_):
    return {"feature": feature, "placement": [
        {"type": M + "count", "count": nombre_},
        {"type": M + "in_square"},
        {"type": M + "heightmap", "heightmap": "MOTION_BLOCKING"},
        {"type": M + "biome"},
    ]}


def plaques(feature, rarete):
    return {"feature": feature, "placement": [
        {"type": M + "rarity_filter", "chance": rarete},
        {"type": M + "in_square"},
        {"type": M + "heightmap", "heightmap": "WORLD_SURFACE_WG"},
        {"type": M + "biome"},
    ]}


def tapis(feature, nombre):
    return {"feature": feature, "placement": [
        {"type": M + "count", "count": nombre},
        {"type": M + "in_square"},
        {"type": M + "heightmap", "heightmap": "WORLD_SURFACE_WG"},
        {"type": M + "biome"},
    ]}


def melange(defaut, choix):
    return {"type": M + "random_selector", "default": defaut,
            "features": [{"chance": c, "feature": f} for f, c in choix]}


def disque(bloc, cibles, rayon):
    return {"type": M + "disk", "half_height": 1,
            "radius": {"type": M + "uniform", "min_inclusive": rayon[0], "max_inclusive": rayon[1]},
            "state_provider": {"id": bloc}, "target": {"type": M + "matching_blocks", "blocks": cibles}}


FEATURES = {
    "bocage_chenes": melange(M + "oak_bees_002", [
        (M + "fancy_oak_bees_002", 0.45), (M + "fallen_oak_tree", 0.03)]),
    "sylve_arbres": melange(M + "super_birch_bees_0002", [
        (M + "fancy_oak_bees_0002_leaf_litter", 0.35), (M + "birch_bees_0002_leaf_litter", 0.2),
        (M + "fallen_super_birch_tree", 0.02)]),
    "steppe_arbres": melange(M + "acacia_checked", [(M + "oak_checked", 0.1)]),
    "steppe_terre": disque(M + "coarse_dirt", [M + "grass_block", M + "dirt"], (2, 4)),
    "steppe_pierres": {"type": M + "block_blob", "state": M + "cobblestone",
                       "can_place_on": {"type": M + "matching_block_tag", "tag": M + "forest_rock_can_place_on"}},
    "collines_arbres": melange(M + "oak_bees_002", [(M + "fancy_oak_bees_002", 0.3)]),
    "taiga_surplus": melange(M + "spruce_checked", [
        (M + "pine_checked", 0.3), (M + "mega_spruce_checked", 0.08)]),
    "chene_geant": {"type": H + "chene_geant"},
    "volcan": {"type": H + "volcan"},
    "arbre_mort": {"type": H + "arbre_mort"},
    "orgues": {"type": H + "orgues"},
    "fumerolle": {"type": H + "fumerolle"},
    "obelisque": {"type": H + "obelisque"},
    "tapis_cendre": disque(M + "coarse_dirt", [M + "grass_block", M + "dirt"], (3, 6)),
    "tapis_gravier": disque(M + "gravel", [M + "grass_block", M + "dirt"], (2, 5)),
    "tapis_tuf": disque(M + "tuff", [M + "grass_block", M + "dirt", M + "coarse_dirt"], (2, 4)),
    "tapis_suie": disque(M + "soul_soil", [M + "grass_block", M + "dirt", M + "coarse_dirt"], (2, 5)),
    "tapis_noir": disque(M + "blackstone", [M + "grass_block", M + "dirt", M + "coarse_dirt", M + "gravel"],
                         (3, 6)),
    "tapis_basalte": disque(M + "basalt", [M + "grass_block", M + "dirt", M + "coarse_dirt", M + "gravel"],
                            (3, 6)),
    "bouleau_geant": {"type": H + "bouleau_geant"},
    "champignon_lumineux": {"type": H + "champignon_lumineux"},
    "tour_ruinee": {"type": H + "tour_ruinee"},
    "cercle_pierres": {"type": H + "cercle_pierres"},
    "campement": {"type": H + "campement"},
    "aiguille_roche": {"type": H + "aiguille_roche"},
    "squelette_geant": {"type": H + "squelette_geant"},
    "haie": {"type": H + "haie"},
    "muret": {"type": H + "muret"},
    "champ": {"type": H + "champ"},
    "verger": {"type": H + "verger"},
    "potager": {"type": H + "potager"},
    "pic_glace": {"type": H + "pic_glace"},
    "arbre_givre": {"type": H + "arbre_givre"},
    "entree_mine": {"type": H + "entree_mine"},
    "coulee": {"type": H + "coulee"},
    "camp_orque": {"type": H + "camp_orque"},
    "sanctuaire_elfe": {"type": H + "sanctuaire_elfe"},
    "crypte": {"type": H + "crypte"},
    "repaire": {"type": H + "repaire"},
    "sanctuaire_lunaire": {"type": H + "sanctuaire_lunaire"},
    "sable_rouge": disque(M + "red_sand", [M + "grass_block", M + "dirt", M + "coarse_dirt"], (3, 6)),
    "argile_orange": disque(M + "orange_terracotta", [M + "grass_block", M + "dirt", M + "coarse_dirt"], (2, 5)),
    "basalte": disque(M + "basalt", [M + "terracotta", M + "red_sand", M + "orange_terracotta", M + "red_terracotta",
                                     M + "white_terracotta", M + "brown_terracotta", M + "yellow_terracotta",
                                     M + "light_gray_terracotta", M + "grass_block", M + "dirt"], (3, 7)),
    "cendre": disque(M + "blackstone", [M + "terracotta", M + "red_sand", M + "orange_terracotta",
                                        M + "red_terracotta", M + "basalt", M + "grass_block", M + "dirt"], (2, 5)),
}


def rare(feature, rarete):
    return {"feature": feature, "placement": [
        {"type": M + "rarity_filter", "chance": rarete},
        {"type": M + "in_square"},
        {"type": M + "surface_water_depth_filter", "max_water_depth": 0},
        {"type": M + "heightmap", "heightmap": "WORLD_SURFACE_WG"},
        {"type": M + "biome"},
    ]}

PLACED = {
    "volcan": {"feature": H + "volcan", "placement": []},
    "cendre_tapis": tapis(H + "tapis_cendre", 6),
    "cendre_gravier": tapis(H + "tapis_gravier", 3),
    "cendre_tuf": tapis(H + "tapis_tuf", 2),
    "calcine_suie": tapis(H + "tapis_suie", 5),
    "calcine_tapis": tapis(H + "tapis_cendre", 4),
    "calcine_arbres": arbres(H + "arbre_mort", [(2, 3), (3, 3), (5, 1)], M + "dead_bush"),
    "basalte_noir": tapis(H + "tapis_noir", 5),
    "basalte_sol": tapis(H + "tapis_basalte", 5),
    "basalte_orgues": rare(H + "orgues", 3),
    "basalte_fumerolles": rare(H + "fumerolle", 4),
    "cendre_obelisques": rare(H + "obelisque", 90),
    "bocage_chenes": arbres(H + "bocage_chenes", [(2, 3), (3, 4), (4, 3), (6, 1)], M + "oak_sapling"),
    "bocage_haies": touffes(M + "bush", 2, 48, 6),
    "bocage_fougeres": touffes(M + "large_fern", 12, 24, 5),
    "sylve_arbres": arbres(H + "sylve_arbres", [(13, 3), (16, 2), (19, 1)], M + "birch_sapling"),
    "sylve_fougeres": touffes(M + "large_fern", 3, 64, 7),
    "sylve_litiere": touffes(M + "leaf_litter", 1, 32, 7, True),
    "sylve_rochers": rochers(M + "forest_rock", 1),
    "steppe_arbres": arbres(H + "steppe_arbres", [(0, 12), (1, 2)], M + "acacia_sapling"),
    "steppe_herbes_seches": touffes(M + "dry_grass", 1, 48, 7),
    "steppe_buissons_secs": touffes(M + "dead_bush", 2, 12, 7),
    "steppe_pierres": rochers(H + "steppe_pierres", 1),
    "steppe_terre": plaques(H + "steppe_terre", 2),
    "collines_arbres": arbres(H + "collines_arbres", [(1, 6), (2, 4), (3, 2)], M + "oak_sapling"),
    "collines_baies": touffes(M + "berry_bush", 6, 64, 6, True),
    "taiga_surplus": arbres(H + "taiga_surplus", [(3, 3), (5, 2), (7, 1)], M + "spruce_sapling"),
    "taiga_fougeres": touffes(M + "large_fern", 4, 48, 7),
    "foret_herbes": touffes(M + "tall_grass", 3, 48, 7),
    "collines_buissons": touffes(M + "bush", 3, 32, 5),
    "sylve_chenes_geants": rare(H + "chene_geant", 2),
    "sylve_bouleaux_geants": rare(H + "bouleau_geant", 4),
    "sylve_champignons": rare(H + "champignon_lumineux", 5),
    "bocage_vieux_chenes": rare(H + "chene_geant", 45),
    "lieu_tour": rare(H + "tour_ruinee", 500),
    "lieu_cercle": rare(H + "cercle_pierres", 700),
    "lieu_campement": rare(H + "campement", 400),
    "steppe_aiguilles": rare(H + "aiguille_roche", 7),
    "steppe_squelettes": rare(H + "squelette_geant", 90),
    "steppe_sable_rouge": plaques(H + "sable_rouge", 1),
    "steppe_argile": plaques(H + "argile_orange", 2),
    "bocage_haies_vives": rare(H + "haie", 2),
    "bocage_murets": rare(H + "muret", 5),
    "bocage_champs": rare(H + "champ", 22),
    "collines_vergers": rare(H + "verger", 60),
    "collines_potagers": rare(H + "potager", 80),
    "givre_pics": rare(H + "pic_glace", 10),
    "givre_arbres": rare(H + "arbre_givre", 3),
    "givre_mines": rare(H + "entree_mine", 60),
    "cendre_basalte": plaques(H + "basalte", 1),
    "cendre_noire": plaques(H + "cendre", 1),
    "cendre_coulees": rare(H + "coulee", 6),
    "lieu_camp_orque": rare(H + "camp_orque", 110),
    "lieu_sanctuaire_elfe": rare(H + "sanctuaire_elfe", 90),
    "lieu_crypte": rare(H + "crypte", 260),
    "lieu_repaire": rare(H + "repaire", 140),
    "lieu_sanctuaire_lunaire": rare(H + "sanctuaire_lunaire", 110),
}

GROUPES = {
    "steppe": ([H + "steppe_brulee"], "vegetal_decoration",
               ["steppe_sable_rouge", "steppe_argile", "steppe_aiguilles", "steppe_squelettes"]),
    "bocage": ([H + "bocage"], "vegetal_decoration", ["bocage_haies_vives", "bocage_murets", "bocage_champs"]),
    "collines": ([H + "collines_verdoyantes"], "vegetal_decoration", ["collines_vergers", "collines_potagers"]),
    "givre": ([M + "snowy_plains", M + "snowy_taiga", M + "snowy_slopes", M + "grove", M + "frozen_peaks",
               M + "jagged_peaks"], "vegetal_decoration", ["givre_pics", "givre_arbres", "givre_mines"]),
    "cendre": ([M + "eroded_badlands"], "vegetal_decoration",
               ["cendre_basalte", "cendre_noire", "cendre_coulees", "cendre_obelisques"]),
    "lieux_cendre": ([H + "plaines_cendre", H + "foret_calcinee", H + "champs_basalte"], "surface_structures",
                     ["lieu_camp_orque", "steppe_squelettes"]),
    "taigas_denses": ([M + "taiga", M + "old_growth_spruce_taiga", M + "snowy_taiga", M + "windswept_forest",
                       M + "grove"], "vegetal_decoration", ["taiga_surplus", "taiga_fougeres"]),
    "vegetation": ([H + "bocage", H + "sylve_ancienne", H + "collines_verdoyantes", M + "taiga",
                    M + "old_growth_spruce_taiga", M + "swamp", M + "windswept_forest"], "vegetal_decoration",
                   ["foret_herbes"]),
    "lieux_steppe": ([H + "steppe_brulee"], "surface_structures", ["lieu_camp_orque"]),
    "lieux_sylve": ([H + "sylve_ancienne"], "surface_structures", ["lieu_sanctuaire_elfe"]),
    "lieux_cryptes": ([H + "bocage", H + "collines_verdoyantes", M + "windswept_gravelly_hills", M + "windswept_hills"],
                      "surface_structures", ["lieu_crypte"]),
    "lieux_repaires": ([M + "taiga", M + "old_growth_spruce_taiga", M + "windswept_forest"], "surface_structures",
                       ["lieu_repaire"]),
    "lieux_marais": ([M + "swamp"], "surface_structures", ["lieu_sanctuaire_lunaire"]),
}

MONSTRES = [
    {"type": M + "spider", "count": 4, "weight": 100},
    {"type": M + "zombie", "count": 4, "weight": 95},
    {"type": M + "skeleton", "count": 4, "weight": 100},
    {"type": M + "creeper", "count": 4, "weight": 100},
    {"type": M + "slime", "count": 4, "weight": 100},
    {"type": M + "enderman", "count": nombre(4, 1), "weight": 10},
    {"type": M + "witch", "count": 1, "weight": 5},
]


def creatures(*liste):
    return [{"type": M + t, "count": nombre(*c) if isinstance(c, tuple) else c, "weight": w} for t, c, w in liste]


def biome(temperature, pluie, couleurs, vegetation, creatures_, musique=None, sous_sol=(), ciel=None,
          brouillard=None, pluie_possible=True):
    attributs = {M + "gameplay/natural_mob_spawns": {"modifier": "overlay", "argument": {
        "spawn_costs": {},
        "spawns_by_category": {
            "ambient": [{"type": M + "bat", "count": 8, "weight": 10}],
            "creature": creatures_,
            "monster": MONSTRES,
            "underground_water_creature": [{"type": M + "glow_squid", "count": nombre(6, 4), "weight": 10}],
        }}}}
    if ciel:
        attributs[M + "visual/sky_color"] = ciel
    if brouillard:
        attributs[M + "visual/fog_color"] = brouillard
    if musique:
        attributs[M + "audio/background_music"] = {"default": {
            "min_delay": 12000, "max_delay": 24000, "sound": M + "music.overworld." + musique}}
    return {
        "attributes": attributs,
        "carvers": [M + "cave", M + "cave_extra_underground", M + "canyon"],
        "downfall": pluie,
        "effects": couleurs,
        "features": etapes(vegetation, sous_sol),
        "has_precipitation": pluie_possible,
        "temperature": temperature,
    }


BIOMES = {
    "bocage": biome(
        0.75, 0.6,
        {"water_color": "#3f76e4", "grass_color": "#6dbb47", "foliage_color": "#59a52f"},
        [M + "glow_lichen", M + "patch_tall_grass_2", M + "patch_bush", H + "bocage_chenes", M + "flower_plains",
         M + "patch_grass_plain", M + "brown_mushroom_normal", M + "red_mushroom_normal", M + "patch_pumpkin",
         M + "patch_sugar_cane", M + "patch_firefly_bush_near_water", H + "bocage_haies", H + "bocage_fougeres",
         H + "bocage_vieux_chenes"],
        creatures(("sheep", 4, 12), ("pig", 4, 10), ("chicken", 4, 10), ("cow", 4, 10),
                  ("horse", (6, 2), 5), ("donkey", (3, 1), 2), ("rabbit", (3, 2), 3)),
        ciel="#7caaff"),
    "sylve_ancienne": biome(
        0.65, 0.85,
        {"water_color": "#2f8f9a", "water_fog_color": "#163f45", "grass_color": "#59ab5e",
         "foliage_color": "#4c9a4e", "dry_foliage_color": "#8a7a3c"},
        [M + "glow_lichen", M + "forest_flowers", M + "wildflowers_birch_forest", H + "sylve_arbres",
         M + "patch_bush", M + "flower_default", M + "patch_grass_forest", M + "brown_mushroom_normal",
         M + "red_mushroom_normal", M + "patch_pumpkin", M + "patch_sugar_cane",
         M + "patch_firefly_bush_near_water", H + "sylve_chenes_geants", H + "sylve_bouleaux_geants",
         H + "sylve_champignons", H + "sylve_fougeres", H + "sylve_litiere", H + "sylve_rochers"],
        creatures(("sheep", 4, 6), ("pig", 4, 6), ("chicken", 4, 6), ("cow", 4, 6), ("wolf", 4, 5),
                  ("rabbit", (3, 2), 6), ("fox", (4, 2), 4)),
        musique="forest", ciel="#88b6ff", brouillard="#c4dcd6"),
    "steppe_brulee": biome(
        1.6, 0.05,
        {"water_color": "#4a8f99", "grass_color": "#c4b05a", "foliage_color": "#a99a3b",
         "dry_foliage_color": "#a9773c"},
        [M + "glow_lichen", M + "patch_tall_grass", H + "steppe_arbres", M + "patch_grass_savanna",
         M + "brown_mushroom_normal", M + "red_mushroom_normal", M + "patch_sugar_cane",
         M + "patch_firefly_bush_near_water", H + "steppe_herbes_seches", H + "steppe_buissons_secs",
         H + "steppe_pierres"],
        creatures(("horse", (6, 2), 8), ("donkey", (3, 1), 3), ("cow", 4, 6), ("rabbit", (3, 2), 6),
                  ("armadillo", (3, 2), 8)),
        sous_sol=[H + "steppe_terre"], ciel="#92b8f0", brouillard="#d8c9a3", pluie_possible=False),
    "mont_brasier": biome(
        0.95, 0.9,
        {"water_color": "#2fb8b0", "grass_color": "#59c93c", "foliage_color": "#30bb0b"},
        [H + "volcan", M + "trees_jungle", M + "jungle_bush", M + "patch_grass_jungle", M + "vines",
         M + "patch_melon_sparse"],
        creatures(("parrot", (2, 1), 6), ("chicken", 4, 3), ("ocelot", (2, 1), 2)), ciel="#78a7ff"),
    "plaines_cendre": biome(
        1.2, 0.0,
        {"water_color": "#4a6a6a", "grass_color": "#9a9670", "foliage_color": "#8a8460"},
        [H + "cendre_tapis", H + "cendre_gravier", H + "cendre_tuf", M + "patch_dry_grass_badlands",
         M + "patch_dead_bush", H + "steppe_pierres", H + "cendre_obelisques"],
        creatures(("rabbit", (3, 2), 4), ("armadillo", (2, 1), 3)), ciel="#a6b0bc", brouillard="#b7aea0",
        pluie_possible=False),
    "foret_calcinee": biome(
        1.2, 0.0,
        {"water_color": "#3a4a4a", "grass_color": "#6e6a58", "foliage_color": "#5e5a48"},
        [H + "calcine_suie", H + "calcine_tapis", H + "calcine_arbres", M + "patch_dead_bush_2",
         H + "cendre_obelisques"],
        [], ciel="#8c8a8c", brouillard="#6f6762", pluie_possible=False),
    "champs_basalte": biome(
        1.4, 0.0,
        {"water_color": "#3f7a78", "grass_color": "#7a7258", "foliage_color": "#6a6248"},
        [H + "basalte_noir", H + "basalte_sol", H + "basalte_orgues", H + "basalte_fumerolles",
         M + "patch_dead_bush"],
        [], ciel="#8a8486", brouillard="#5e5654", pluie_possible=False),
    "collines_verdoyantes": biome(
        0.6, 0.7,
        {"water_color": "#3d7fe0", "grass_color": "#7fcd52", "foliage_color": "#69b83d"},
        [M + "glow_lichen", M + "patch_tall_grass_2", M + "patch_grass_meadow", M + "flower_meadow",
         M + "wildflowers_meadow", H + "collines_arbres", H + "collines_baies", H + "collines_buissons"],
        creatures(("sheep", (4, 2), 10), ("rabbit", (6, 2), 6), ("chicken", 4, 6), ("pig", 4, 4),
                  ("donkey", (2, 1), 1)),
        musique="meadow", ciel="#7aa8ff"),
}


TOUT = [-1.0, 1.0]
GLACIAL, FROID, TEMPERE, DOUX, CHAUD = [-1.0, -0.55], [-0.55, -0.15], [-0.15, 0.3], [0.3, 0.6], [0.6, 0.94]
PROFOND, LARGE, COTE, TERRE = [-1.2, -0.455], [-0.455, -0.19], [-0.19, -0.11], [-0.11, 1.0]
SOMMETS, PENTES, BASSES = [-1.0, -0.6], [-0.6, -0.3], [-0.3, 1.0]


def point(biome, t, h, c, e):
    return {"biome": biome, "parameters": {"temperature": t, "humidity": h, "continentalness": c,
                                           "erosion": e, "weirdness": TOUT, "depth": 0.0, "offset": 0.0}}


def points():
    p = []
    for t, profond, large in [(GLACIAL, "deep_frozen_ocean", "frozen_ocean"), (FROID, "deep_cold_ocean", "cold_ocean"),
                              (TEMPERE, "deep_ocean", "ocean"), (DOUX, "deep_lukewarm_ocean", "lukewarm_ocean"),
                              (CHAUD, "deep_lukewarm_ocean", "warm_ocean")]:
        p.append(point(M + profond, t, TOUT, PROFOND, TOUT))
        p.append(point(M + large, t, TOUT, LARGE, TOUT))
    p.append(point(M + "snowy_beach", GLACIAL, TOUT, COTE, TOUT))
    p.append(point(M + "stony_shore", FROID, TOUT, COTE, TOUT))
    p.append(point(M + "beach", [-0.15, 1.0], TOUT, COTE, TOUT))
    p.append(point(M + "frozen_peaks", GLACIAL, TOUT, TERRE, SOMMETS))
    p.append(point(M + "jagged_peaks", FROID, TOUT, TERRE, SOMMETS))
    p.append(point(M + "stony_peaks", [-0.15, 0.94], TOUT, TERRE, SOMMETS))
    p.append(point(H + "mont_brasier", [0.94, 1.0], TOUT, TERRE, TOUT))
    p.append(point(M + "snowy_slopes", GLACIAL, TOUT, TERRE, PENTES))
    p.append(point(M + "grove", FROID, TOUT, TERRE, PENTES))
    p.append(point(M + "windswept_hills", TEMPERE, [-1.0, -0.25], TERRE, PENTES))
    p.append(point(H + "collines_verdoyantes", TEMPERE, [-0.25, 0.35], TERRE, PENTES))
    p.append(point(H + "sylve_ancienne", TEMPERE, [0.35, 1.0], TERRE, PENTES))
    p.append(point(M + "windswept_forest", DOUX, TOUT, TERRE, PENTES))
    p.append(point(M + "windswept_savanna", CHAUD, TOUT, TERRE, PENTES))
    p.append(point(M + "snowy_plains", GLACIAL, [-1.0, 0.0], TERRE, BASSES))
    p.append(point(M + "snowy_taiga", GLACIAL, [0.0, 1.0], TERRE, BASSES))
    p.append(point(M + "windswept_gravelly_hills", FROID, [-1.0, -0.1], TERRE, BASSES))
    p.append(point(M + "taiga", FROID, [-0.1, 0.35], TERRE, BASSES))
    p.append(point(M + "old_growth_spruce_taiga", FROID, [0.35, 1.0], TERRE, BASSES))
    p.append(point(H + "bocage", TEMPERE, [-1.0, -0.25], TERRE, BASSES))
    p.append(point(H + "collines_verdoyantes", TEMPERE, [-0.25, 0.35], TERRE, BASSES))
    p.append(point(H + "sylve_ancienne", TEMPERE, [0.35, 1.0], TERRE, BASSES))
    p.append(point(H + "bocage", DOUX, [-1.0, 0.4], TERRE, BASSES))
    p.append(point(M + "swamp", DOUX, [0.4, 1.0], TERRE, BASSES))
    p.append(point(H + "champs_basalte", CHAUD, [-1.0, -0.85], TERRE, BASSES))
    p.append(point(H + "foret_calcinee", CHAUD, [-0.85, -0.7], TERRE, BASSES))
    p.append(point(H + "plaines_cendre", CHAUD, [-0.7, -0.55], TERRE, BASSES))
    p.append(point(M + "eroded_badlands", CHAUD, [-0.55, -0.4], TERRE, BASSES))
    p.append(point(H + "steppe_brulee", CHAUD, [-0.4, 1.0], TERRE, BASSES))
    return p


def climat(nom, couche, bruit, force):
    return {"type": M + "cache", "input": {"type": M + "add",
            "left": {"type": "sunrise:map_layer", "layer": H + couche},
            "right": {"type": M + "mul", "left": force, "right": {
                "type": M + "noise", "noise": M + bruit, "shift_x": M + "shift_x", "shift_z": M + "shift_z",
                "xz_scale": 0.25, "y_scale": 0.0}}}}


def ecrire(chemin, contenu):
    chemin.parent.mkdir(parents=True, exist_ok=True)
    chemin.write_text(json.dumps(contenu, indent=2, ensure_ascii=False))


def main():
    for dossier in ("biome", "feature", "placed_feature"):
        shutil.rmtree(DATA / dossier, ignore_errors=True)
    shutil.rmtree(DATA.parent / "neoforge/biome_modifier", ignore_errors=True)
    for nom, contenu in FEATURES.items():
        ecrire(DATA / "feature" / f"{nom}.json", contenu)
    for nom, contenu in PLACED.items():
        ecrire(DATA / "placed_feature" / f"{nom}.json", contenu)
    for nom, contenu in BIOMES.items():
        ecrire(DATA / "biome" / f"{nom}.json", contenu)
    terres = sorted({p["biome"] for p in points()
                     if p["parameters"]["continentalness"] == TERRE and p["biome"] != H + "mont_brasier"})
    ecrire(DATA.parent / "tags/worldgen/biome/terres.json", {"values": terres})
    ecrire(DATA.parent / "neoforge/biome_modifier/lieux.json", {
        "type": "neoforge:add_features", "biomes": "#hystoria:terres",
        "features": [H + "lieu_tour", H + "lieu_cercle", H + "lieu_campement"],
        "step": "surface_structures"})
    for nom, (biomes, etape, liste) in GROUPES.items():
        ecrire(DATA.parent / f"neoforge/biome_modifier/{nom}.json", {
            "type": "neoforge:add_features", "biomes": biomes,
            "features": [H + f for f in liste], "step": etape})
    ecrire(DATA.parent / "neoforge/biome_modifier/sans_lave_surface.json", {
        "type": "neoforge:remove_features", "biomes": "#hystoria:terres",
        "features": M + "lake_lava_surface", "steps": ["lakes"]})
    ecrire(DATA.parent / "neoforge/biome_modifier/sans_sources_lave.json", {
        "type": "neoforge:remove_features",
        "biomes": [M + b for b in ("taiga", "old_growth_spruce_taiga", "snowy_taiga", "swamp",
                                   "windswept_forest", "windswept_savanna", "snowy_plains")],
        "features": M + "spring_lava", "steps": ["fluid_springs"]})
    vanille = DATA.parent.parent / "minecraft"
    ecrire(vanille / "worldgen/density_function/overworld/temperature.json",
           climat("temperature", "temperature", "temperature", 0.08))
    ecrire(vanille / "worldgen/density_function/overworld/vegetation.json",
           climat("vegetation", "humidite", "vegetation", 0.12))
    lignes = []
    for p in points():
        q = p["parameters"]
        lignes.append("    p(\"{}\", {}, {}, {}, {}),".format(
            p["biome"], *[f"({float(v[0])!r}, {float(v[1])!r})" for v in
                          (q["temperature"], q["humidity"], q["continentalness"], q["erosion"])]))
    (ICI.parent / "src" / "biomes_points.rs").write_text("[\n" + "\n".join(lignes) + "\n]\n")


if __name__ == "__main__":
    main()
