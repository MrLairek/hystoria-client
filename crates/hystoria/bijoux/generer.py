import json, os
from PIL import Image

ICI = os.path.dirname(os.path.abspath(__file__))
PAQUET = os.path.join(ICI, '..', 'package')
CURIOS = os.path.join(ICI, '..', '..', 'curios', 'data', 'curios', 'tags', 'item')
SRC = os.path.join(ICI, '..', 'src', 'bijoux_liste.rs')

METAUX = [
    ('or', "d'or", 'of gold', 1, [(0x6b, 0x45, 0x10), (0xc8, 0x8a, 0x1c), (0xf2, 0xc4, 0x3c), (0xff, 0xec, 0x9a)]),
    ('argent', "d'argent", 'of silver', 2, [(0x4a, 0x4f, 0x5a), (0x9a, 0xa2, 0xae), (0xd2, 0xd8, 0xe0), (0xff, 0xff, 0xff)]),
    ('mythril', 'de mythril', 'of mythril', 3, [(0x1f, 0x4a, 0x5a), (0x3f, 0x9a, 0xa8), (0x8a, 0xe0, 0xe0), (0xe6, 0xff, 0xfa)]),
]
PIERRES = [
    ('ambre', "à l'ambre", 'with amber', [(0x7a, 0x34, 0x06), (0xd8, 0x74, 0x12), (0xff, 0xb4, 0x3a), (0xff, 0xe6, 0xa0)]),
    ('malachite', 'à la malachite', 'with malachite', [(0x06, 0x30, 0x1c), (0x10, 0x5c, 0x38), (0x26, 0x8c, 0x5a), (0x7c, 0xc8, 0x98)]),
    ('emeraude', "à l'émeraude", 'with emerald', [(0x05, 0x50, 0x20), (0x14, 0xa8, 0x40), (0x50, 0xe8, 0x70), (0xd0, 0xff, 0xd8)]),
    ('diamant', 'au diamant', 'with diamond', [(0x1a, 0x5a, 0x6a), (0x3c, 0xc8, 0xd8), (0x9a, 0xf2, 0xf2), (0xff, 0xff, 0xff)]),
]
FORMES = [
    ('bague', 'Bague', 'Ring', 'ring', [
        '................',
        '................',
        '......4433......',
        '.....443332.....',
        '......3322......',
        '.....aABBAa.....',
        '....aA....Ba....',
        '...aA......Ba...',
        '...a........a...',
        '...a........b...',
        '...ab......bb...',
        '....ab....bb....',
        '.....abbbbb.....',
        '................',
        '................',
        '................',
    ]),
    ('collier', 'Collier', 'Necklace', 'necklace', [
        '..a..........a..',
        '..b..........b..',
        '..a..........a..',
        '...b........b...',
        '...a........a...',
        '....b......b....',
        '....a......a....',
        '.....b....b.....',
        '......abba......',
        '.......AB.......',
        '......4433......',
        '.....443332.....',
        '.....433322.....',
        '......3221......',
        '.......21.......',
        '................',
    ]),
    ('bracelet', 'Bracelet', 'Bracelet', 'bracelet', [
        '................',
        '................',
        '................',
        '.....aABBBa.....',
        '...aAB43BBBa....',
        '..aA.3332...Ba..',
        '.aA...22.....Ba.',
        '.a............b.',
        '.a............b.',
        '.ab..........bb.',
        '..ab..43....bb..',
        '...abb322bbbb...',
        '.....bb21bb.....',
        '................',
        '................',
        '................',
    ]),
]
BONUS = {
    'malachite': ('Vie max', [1, 2, 3], 'PV'),
    'diamant': ('Armure', [0.5, 1, 1.5], ''),
    'ambre': ('Énergie récupérée', [5, 10, 15], '%'),
    'emeraude': ('Faim', [5, 10, 15], '% plus lente'),
}

def texture(motif, metal, pierre, chemin):
    im = Image.new('RGBA', (16, 16), (0, 0, 0, 0))
    couleurs = {
        'a': metal[0], 'b': metal[1], 'A': metal[2], 'B': metal[3],
        '1': pierre[0], '2': pierre[1], '3': pierre[2], '4': pierre[3],
    }
    couleurs['b'] = metal[1]
    for y, ligne in enumerate(motif):
        for x, c in enumerate(ligne):
            if c in couleurs:
                im.putpixel((x, y), couleurs[c] + (255,))
    im.save(chemin)

def lire(chemin):
    with open(chemin, encoding='utf-8') as f:
        return json.load(f)

def ecrire(chemin, donnees, retrait=1):
    os.makedirs(os.path.dirname(chemin), exist_ok=True)
    with open(chemin, 'w', encoding='utf-8') as f:
        json.dump(donnees, f, ensure_ascii=False, indent=retrait)
        if retrait == 1:
            f.write('\n')

def main():
    items, lignes, tags = [], [], {}
    fr = lire(os.path.join(PAQUET, 'assets/hystoria/lang/fr_fr.json'))
    en = lire(os.path.join(PAQUET, 'assets/hystoria/lang/en_us.json'))
    for forme, nom_fr, nom_en, emplacement, motif in FORMES:
        for metal, de_fr, of_en, rang, couleurs_metal in METAUX:
            for pierre, a_fr, with_en, couleurs_pierre in PIERRES:
                ident = f'{forme}_{metal}_{pierre}'
                items.append(f'hystoria:{ident}')
                tags.setdefault(emplacement, []).append(f'hystoria:{ident}')
                lignes.append(f'    ("{ident}", "{pierre}", {rang}),')
                ecrire(os.path.join(PAQUET, f'data/hystoria/sunrise/item/{ident}.json'), {
                    'template': 'minecraft:gold_nugget',
                    'max_stack_size': 1,
                    'rarity': ['uncommon', 'rare', 'epic'][rang - 1],
                })
                ecrire(os.path.join(PAQUET, f'assets/hystoria/items/{ident}.json'),
                       {'model': {'type': 'minecraft:model', 'model': f'hystoria:item/{ident}'}})
                ecrire(os.path.join(PAQUET, f'assets/hystoria/models/item/{ident}.json'),
                       {'parent': 'minecraft:item/generated', 'textures': {'layer0': f'hystoria:item/{ident}'}})
                texture(motif, couleurs_metal, couleurs_pierre,
                        os.path.join(PAQUET, f'assets/hystoria/textures/item/{ident}.png'))
                fr[f'item.hystoria.{ident}'] = f'{nom_fr} {de_fr} {a_fr}'
                en[f'item.hystoria.{ident}'] = f'{nom_en} {of_en} {with_en}'
    ecrire(os.path.join(PAQUET, 'assets/hystoria/lang/fr_fr.json'), fr, 2)
    ecrire(os.path.join(PAQUET, 'assets/hystoria/lang/en_us.json'), en, 2)
    onglet = os.path.join(PAQUET, 'data/hystoria/sunrise/creative_tab/equipement.json')
    o = lire(onglet)
    o['items'] = [i for i in o['items'] if i not in items] + items
    ecrire(onglet, o)
    for emplacement, liste in tags.items():
        ecrire(os.path.join(CURIOS, f'{emplacement}.json'), {'replace': False, 'values': liste})
    with open(SRC, 'w', encoding='utf-8') as f:
        f.write('[\n' + '\n'.join(lignes) + '\n]\n')

main()
