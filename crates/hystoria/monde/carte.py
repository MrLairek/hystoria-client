#!/usr/bin/env python3
import heapq
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ICI = Path(__file__).parent
N = 1024
ECHELLE = 25.0
VOLCAN_RAYON = 240.0
VOLCAN_CRATERE = 18.0
VOLCAN_HAUTEUR = 1.22
VOLCAN_ILE = 12.0
VOLCAN_ECART = 14.0
VOLCAN_PAS = 2.0
POIDS = {"valombre": 0.8, "cendres": 1.3}
GRAINE = int(sys.argv[1]) if len(sys.argv) > 1 else 7

REGIONS = {
    "ocean": (0, (58, 86, 104)),
    "hautgivre": (1, (214, 222, 226)),
    "pins_noirs": (2, (62, 92, 72)),
    "lande": (3, (146, 120, 132)),
    "sylvanor": (4, (70, 130, 96)),
    "comte": (5, (150, 190, 92)),
    "valombre": (6, (178, 190, 110)),
    "cendres": (7, (92, 80, 76)),
    "steppes": (8, (204, 160, 92)),
    "ombrelune": (9, (96, 112, 96)),
    "plage": (10, (222, 206, 160)),
    "riviere": (11, (70, 120, 160)),
    "iles": (12, (120, 168, 104)),
    "lac": (13, (76, 126, 164)),
    "volcan": (14, (70, 60, 56)),
}

NOMS = {
    "volcan": "Le Mont Brasier",
    "hautgivre": "HAUTGIVRE",
    "pins_noirs": "Bois des Pins Noirs",
    "lande": "Les Landes Grises",
    "sylvanor": "SYLVANOR",
    "comte": "Les Collines Douces",
    "valombre": "VALOMBRE",
    "cendres": "Terres de Cendre",
    "steppes": "Steppes Brûlées",
    "ombrelune": "OMBRELUNE",
}


def bruit(rng, taille, octaves, persistance=0.5):
    total = np.zeros((taille, taille))
    amplitude, poids = 1.0, 0.0
    for o in range(octaves):
        cellules = 4 * 2 ** o
        grille = rng.random((cellules + 3, cellules + 3))
        image = Image.fromarray((grille * 65535).astype(np.uint16))
        image = image.resize((taille * (cellules + 3) // cellules,) * 2, Image.BICUBIC)
        couche = np.asarray(image, dtype=np.float64)[:taille, :taille] / 65535
        total += couche * amplitude
        poids += amplitude
        amplitude *= persistance
    return total / poids


def deformer(champ, dx, dy, force):
    ys, xs = np.mgrid[0:N, 0:N]
    xx = np.clip(xs + (dx - 0.5) * force, 0, N - 1).astype(int)
    yy = np.clip(ys + (dy - 0.5) * force, 0, N - 1).astype(int)
    return champ[yy, xx]


def distance_segments(points):
    ys, xs = np.mgrid[0:N, 0:N].astype(np.float64)
    d = np.full((N, N), 1e9)
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        ax, ay, bx, by = ax * N, ay * N, bx * N, by * N
        vx, vy = bx - ax, by - ay
        t = np.clip(((xs - ax) * vx + (ys - ay) * vy) / (vx * vx + vy * vy), 0, 1)
        d = np.minimum(d, np.hypot(xs - ax - t * vx, ys - ay - t * vy))
    return d


def remplir(h, terre):
    resultat = np.where(terre, np.inf, h)
    tas = []
    vu = ~terre
    ys, xs = np.nonzero(~terre)
    for y, x in zip(ys, xs):
        heapq.heappush(tas, (h[y, x], y, x))
    vu = vu.copy()
    while tas:
        z, y, x = heapq.heappop(tas)
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            yy, xx = y + dy, x + dx
            if 0 <= yy < N and 0 <= xx < N and not vu[yy, xx]:
                vu[yy, xx] = True
                resultat[yy, xx] = max(h[yy, xx], z + 1e-5)
                heapq.heappush(tas, (resultat[yy, xx], yy, xx))
    return resultat


def ecoulement(h, terre):
    ordre = np.argsort(-h, axis=None)
    flux = np.where(terre, 1.0, 0.0).ravel()
    hp = np.pad(h, 1, constant_values=-1e9)
    voisins = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
    pentes = np.stack([hp[1 + dy:N + 1 + dy, 1 + dx:N + 1 + dx] for dy, dx in voisins])
    bas = np.argmin(pentes, axis=0)
    cible = np.empty((N, N), dtype=np.int64)
    ys, xs = np.mgrid[0:N, 0:N]
    for i, (dy, dx) in enumerate(voisins):
        masque = bas == i
        cible[masque] = (np.clip(ys[masque] + dy, 0, N - 1) * N + np.clip(xs[masque] + dx, 0, N - 1))
    cible = cible.ravel()
    t = terre.ravel()
    for i in ordre:
        if t[i]:
            flux[cible[i]] += flux[i]
    return flux.reshape(N, N)


def tracer(flux, terre, rng):
    from scipy import ndimage
    ex, ey = bruit(rng, N, 5), bruit(rng, N, 5)
    image = Image.new("L", (N * 2, N * 2), 0)
    trait = ImageDraw.Draw(image)
    ys, xs = np.nonzero(terre & (flux > 1200))
    def decale(y, x):
        return (x + (ex[y, x] - 0.5) * 14) * 2, (y + (ey[y, x] - 0.5) * 14) * 2
    hp = None
    for y, x in zip(ys, xs):
        meilleur, cible = flux[y, x], None
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                yy, xx = y + dy, x + dx
                if 0 <= yy < N and 0 <= xx < N and flux[yy, xx] > meilleur:
                    meilleur, cible = flux[yy, xx], (yy, xx)
        if cible:
            largeur = int(1 + min(math.sqrt(flux[y, x]) / 18, 6))
            trait.line([decale(y, x), decale(*cible)], fill=255, width=largeur)
    masque = np.asarray(image.filter(ImageFilter.GaussianBlur(1.5)).resize((N, N), Image.BILINEAR)) > 60
    return masque & terre


MARGE = 256


def iles(rng, h, terre, region, rivieres, centres):
    from scipy import ndimage
    global N
    m = MARGE
    t = N + 2 * m
    terre = np.pad(terre, m)
    rivieres = np.pad(rivieres, m)
    region = np.pad(region, m)
    mer = ndimage.distance_transform_edt(~terre)
    h = np.pad(h, m, mode="edge")
    h = np.where(terre, h, -np.minimum(mer / 80, 1) * 0.5)
    ys, xs = np.mgrid[0:t, 0:t].astype(np.float64)
    ajout = np.zeros((t, t), dtype=bool)
    hauteur = np.zeros((t, t))
    places = []
    essais = 0
    while len(places) < 14 and essais < 5000:
        essais += 1
        x, y = rng.uniform(40, t - 40, 2)
        d = mer[int(y), int(x)]
        r = rng.uniform(28, 60) if len(places) < 5 else rng.uniform(10, 26)
        if not (r + 40 < d < r + 170) or any(math.hypot(x - a, y - b) < r + c + 50 for a, b, c in places):
            continue
        places.append((x, y, r))
    def lisse(cases):
        g = rng.random((cases, cases))
        return np.asarray(Image.fromarray((g * 65535).astype(np.uint16)).resize((t, t), Image.BICUBIC), dtype=np.float64) / 65535
    forme, detail = lisse(t // 24), lisse(t // 6)
    for x, y, r in places:
        dist = np.hypot(xs - x, ys - y) / (r * (0.6 + 0.8 * forme))
        ile = dist + (detail - 0.5) * 0.5 < 1
        ajout |= ile
        hauteur = np.maximum(hauteur, np.where(ile, np.clip(1 - dist, 0, 1) * rng.uniform(0.15, 0.6), 0))
    terre = terre | ajout
    h = np.where(ajout, 0.05 + hauteur, h)
    region = np.where(ajout, REGIONS["iles"][0], region)
    centres = {k: ((cx * N + m) / t, (cy * N + m) / t) for k, (cx, cy) in centres.items()}
    for i, (x, y, r) in enumerate(places[:5]):
        centres[f"ile{i}"] = (x / t, (y + r + 14) / t)
    N = t
    return h, terre, region, rivieres, centres


def main():
    from scipy import ndimage
    rng = np.random.default_rng(GRAINE)
    ys, xs = np.mgrid[0:N, 0:N] / N
    dx, dy = bruit(rng, N, 5), bruit(rng, N, 5)
    forme = 1 - np.hypot((xs - 0.5) * 1.18, (ys - 0.52) * 1.02) * 2.25
    forme += (bruit(rng, N, 8, 0.6) - 0.5) * 1.5
    forme = deformer(forme, dx, dy, 220)
    forme = deformer(forme, bruit(rng, N, 6), bruit(rng, N, 6), 60)
    bordure = np.minimum(np.minimum(xs, 1 - xs), np.minimum(ys, 1 - ys))
    forme -= np.clip(0.18 - bordure, 0, None) * 3
    terre = forme > 0.08
    from scipy import ndimage
    etiquettes, nombre = ndimage.label(terre)
    tailles = ndimage.sum(terre, etiquettes, range(1, nombre + 1))
    for i, t in enumerate(tailles, 1):
        if t < 120:
            terre[etiquettes == i] = False
    lacs, nombre = ndimage.label(~terre)
    tailles = ndimage.sum(~terre, lacs, range(1, nombre + 1))
    for i, t in enumerate(tailles, 1):
        if t < 4000:
            terre[lacs == i] = True
    cote = ndimage.distance_transform_edt(terre)
    mer = ndimage.distance_transform_edt(~terre)

    givre = distance_segments([(0.2, 0.17), (0.38, 0.12), (0.55, 0.16), (0.72, 0.13), (0.84, 0.22)])
    cendre = distance_segments([(0.8, 0.42), (0.86, 0.52), (0.82, 0.62)])
    dorsale = distance_segments([(0.42, 0.38), (0.5, 0.48), (0.47, 0.58)])
    crete = 1 - np.abs(bruit(rng, N, 6) - 0.5) * 2
    ouest = distance_segments([(0.1, 0.42), (0.16, 0.55), (0.13, 0.66)])
    sud = distance_segments([(0.5, 0.71), (0.56, 0.76), (0.63, 0.8)])
    nord = distance_segments([(0.3, 0.25), (0.37, 0.34)])
    montagnes = (np.exp(-(givre / 70) ** 2) * 0.85 + np.exp(-(cendre / 45) ** 2) * 0.0
                 + np.exp(-(dorsale / 35) ** 2) * 0.35 + np.exp(-(ouest / 30) ** 2) * 0.45
                 + np.exp(-(sud / 28) ** 2) * 0.4 + np.exp(-(nord / 24) ** 2) * 0.35)
    montagnes = deformer(montagnes, dx, dy, 60) * (0.35 + 0.65 * crete ** 2)
    collines = np.exp(-(np.hypot(xs - 0.3, ys - 0.58) / 0.13) ** 2) * 0.22
    h = np.minimum(cote / 60, 1) * 0.18 + bruit(rng, N, 6) * 0.08 + montagnes * 0.85 + collines
    h += deformer(bruit(rng, N, 4), dx, dy, 80) * 0.05
    h = ndimage.gaussian_filter(h, 1.5) + (bruit(rng, N, 8, 0.65) - 0.5) * 0.04 * (0.3 + montagnes)
    autre = np.random.default_rng(GRAINE + 1000)
    vallons = 1 - np.abs(bruit(autre, N, 5, 0.55) - 0.5) * 2
    h += (vallons ** 3) * 0.14 * np.clip(cote / 30, 0, 1)
    h += (bruit(autre, N, 4) - 0.5) * 0.1 * np.clip(cote / 40, 0, 1)
    h = np.where(terre, h, -np.minimum(mer / 80, 1) * 0.5)

    relief = h + deformer(bruit(rng, N, 7, 0.6), dx, dy, 40) * 0.12 + bruit(rng, N, 9, 0.7) * 0.03
    hr = remplir(relief, terre)
    flux = ecoulement(hr, terre)
    rivieres = tracer(flux, terre, rng)
    grands = terre & (flux > 2500)
    dv = ndimage.distance_transform_edt(~grands)
    h = np.where(terre, h - 0.12 * np.exp(-(dv / 8) ** 2) * np.clip(cote / 12, 0, 1), h)
    lacs = np.zeros((N, N), dtype=bool)
    places = []
    essais = 0
    forme_lac = bruit(autre, N, 9, 0.8)
    while len(places) < 22 and essais < 4000:
        essais += 1
        x, y = autre.uniform(0.08, 0.92, 2) * N
        r = autre.uniform(5, 14)
        iy, ix = int(y), int(x)
        if not terre[iy, ix] or cote[iy, ix] < r + 18 or h[iy, ix] > 0.4 or rivieres[iy, ix]:
            continue
        if any(math.hypot(x - a, y - b) < r + c + 30 for a, b, c in places):
            continue
        places.append((x, y, r))
    for x, y, r in places:
        d = np.hypot(xs * N - x, ys * N - y) / r
        lacs |= d + (forme_lac - 0.5) * 3.2 < 1
    terre = terre & ~lacs
    cote = ndimage.distance_transform_edt(terre)

    centres = {
        "hautgivre": (0.5, 0.14), "pins_noirs": (0.7, 0.27), "lande": (0.2, 0.3), "sylvanor": (0.2, 0.5),
        "comte": (0.33, 0.64), "valombre": (0.56, 0.46), "cendres": (0.87, 0.52), "steppes": (0.66, 0.74),
        "ombrelune": (0.4, 0.84),
    }
    rx, ry = deformer(xs, dx, dy, 160), deformer(ys, dx, dy, 160)
    rx, ry = deformer(rx, bruit(rng, N, 7), bruit(rng, N, 7), 40), deformer(ry, bruit(rng, N, 7), bruit(rng, N, 7), 40)
    meilleure = np.full((N, N), 1e9)
    region = np.zeros((N, N), dtype=np.uint8)
    for nom, (cx, cy) in centres.items():
        d = np.hypot(rx - cx, ry - cy) * POIDS.get(nom, 1.0)
        if nom == "hautgivre":
            d = np.minimum(d, givre / N * 1.4)
        region = np.where(d < meilleure, REGIONS[nom][0], region)
        meilleure = np.minimum(meilleure, d)
    region = np.where(terre & (cote < 3) & (h < 0.25), REGIONS["plage"][0], region)
    region = np.where(rivieres, REGIONS["riviere"][0], region)
    region = np.where(terre, region, REGIONS["ocean"][0])
    region = np.where(lacs, REGIONS["lac"][0], region)
    h = np.where(lacs, -0.12, h)

    h, terre, region, rivieres, centres = iles(rng, h, terre, region, rivieres, centres)
    cy = int(centres["cendres"][1] * N)
    x = int(centres["cendres"][0] * N)
    while x < N - 1 and terre[cy, x]:
        x += 1
    vx = x + VOLCAN_ECART + VOLCAN_ILE
    ys_, xs_ = np.mgrid[0:N, 0:N].astype(np.float64)
    dile = np.hypot(xs_ - vx, ys_ - cy)
    ile = dile < VOLCAN_ILE * (0.92 + 0.16 * np.sin(np.arctan2(ys_ - cy, xs_ - vx) * 5))
    terre = terre | ile
    h = np.where(ile, 0.1 + np.clip(1 - dile / VOLCAN_ILE, 0, 1) * 0.08, h)
    region = np.where(ile, REGIONS["volcan"][0], region)
    centre_volcan = (vx / N, cy / N)
    centres["volcan"] = (centre_volcan[0], centre_volcan[1] + 0.012)
    volcan(centre_volcan)

    sortie = ICI / "sortie"
    sortie.mkdir(exist_ok=True)
    altitude = np.clip((h + 0.5) / 1.6, 0, 1)
    Image.fromarray((altitude * 65535).astype(np.uint16)).save(sortie / "altitude.png")
    Image.fromarray(region).save(sortie / "regions.png")
    json.dump({"taille": N, "blocs_par_pixel": ECHELLE, "graine": GRAINE,
               "regions": {k: v[0] for k, v in REGIONS.items()}}, open(sortie / "carte.json", "w"), indent=2)
    cendres = region == REGIONS["cendres"][0]
    h = np.where(cendres, 0.2 + (h - 0.2) * 0.6, h)
    exporter(h, terre, region, rivieres, centre_volcan)
    cote = N * ECHELLE
    vx, vy = centre_volcan[0] * cote - cote / 2, centre_volcan[1] * cote - cote / 2
    ys_, xs_ = np.mgrid[0:N, 0:N]
    d = np.hypot((xs_ + 0.5) * ECHELLE - cote / 2 - vx, (ys_ + 0.5) * ECHELLE - cote / 2 - vy)
    cone = np.clip(1 - d / VOLCAN_RAYON, 0, 1) ** 1.7 * 0.9
    dessiner(np.where(terre, h + cone, h), terre, region, rivieres, centres, sortie / "apercu.png")


def volcan(centre):
    cote = N * ECHELLE
    cx, cz = centre[0] * cote - cote / 2, centre[1] * cote - cote / 2
    r = VOLCAN_RAYON + 16
    taille = int(2 * r / VOLCAN_PAS)
    origine = [cx - r, cz - r]
    zs, xs = np.mgrid[0:taille, 0:taille].astype(np.float64)
    x = origine[0] + (xs + 0.5) * VOLCAN_PAS - cx
    z = origine[1] + (zs + 0.5) * VOLCAN_PAS - cz
    d = np.hypot(x, z)
    angle = np.arctan2(z, x)
    autre = np.random.default_rng(GRAINE + 2000)
    phases = [autre.uniform(0, 6.3) for _ in range(3)]
    def sillons(a):
        return sum(np.sin(a * k + p) * w for (k, w), p in zip(((5, 0.5), (11, 0.3), (17, 0.2)), phases))
    ravines = sillons(angle)
    t = np.clip(1 - d / VOLCAN_RAYON, 0, 1)
    v = t ** 1.7 * VOLCAN_HAUTEUR * (1 + 0.1 * ravines * np.clip(d / 60, 0, 1))
    c = np.clip(1 - d / VOLCAN_CRATERE, 0, 1)
    v -= c ** 0.7 * 0.14
    v += np.exp(-((d - VOLCAN_CRATERE) / 5) ** 2) * 0.02 * (1 + np.sin(angle * 9))
    v = np.clip(v, 0, None)
    angles = np.linspace(-math.pi, math.pi, 720, endpoint=False)
    profil = sillons(angles)
    creux = [angles[i] for i in range(720) if profil[i] < profil[i - 1] and profil[i] <= profil[(i + 1) % 720]]
    coulees = sorted(creux, key=lambda a: sillons(np.array([a]))[0])[:5]
    import base64
    import zlib
    maxi = float(v.max())
    brut = (np.clip(v / maxi, 0, 1) * 65535).round().astype("<u2").tobytes()
    donnees = {"width": taille, "height": taille, "origin": origine, "blocks_per_pixel": VOLCAN_PAS,
               "min": 0.0, "max": maxi, "outside": 0.0,
               "data": base64.b64encode(zlib.compress(brut, 9)).decode()}
    chemin = ICI.parent / "package/data/hystoria/worldgen/map_layer/volcan.json"
    chemin.write_text(json.dumps(donnees))
    rs = ICI.parent / "src/volcan_carte.rs"
    rs.write_text(f"pub const CENTRE: [i32; 2] = [{round(cx)}, {round(cz)}];\n"
                  f"pub const RAYON: i32 = {round(VOLCAN_RAYON)};\n"
                  f"pub const CRATERE: i32 = {round(VOLCAN_CRATERE)};\n"
                  f"pub const COULEES: [f32; {len(coulees)}] = [{', '.join(f'{a:.4f}' for a in coulees)}];\n")


EROSION = {"hautgivre": -0.45, "pins_noirs": 0.05, "lande": 0.15, "sylvanor": 0.25, "comte": -0.25,
           "valombre": 0.55, "cendres": 0.55, "steppes": 0.05, "ombrelune": 0.75, "plage": 0.5,
           "riviere": 0.6, "iles": 0.1, "ocean": 0.3, "lac": 0.5, "volcan": 0.3}


def couche(nom, valeurs, mini, maxi, dehors):
    import base64
    import zlib
    v = np.clip((valeurs - mini) / (maxi - mini), 0, 1)
    brut = (v * 65535).round().astype("<u2").tobytes()
    cote = N * ECHELLE
    donnees = {"width": N, "height": N, "origin": [-cote / 2, -cote / 2], "blocks_per_pixel": ECHELLE,
               "min": mini, "max": maxi, "outside": dehors,
               "data": base64.b64encode(zlib.compress(brut, 9)).decode()}
    chemin = ICI.parent / "package/data/hystoria/worldgen/map_layer" / f"{nom}.json"
    chemin.parent.mkdir(parents=True, exist_ok=True)
    chemin.write_text(json.dumps(donnees))


def exporter(h, terre, region, rivieres, centre_volcan):
    from scipy import ndimage
    mer = ndimage.distance_transform_edt(~terre)
    cote = ndimage.distance_transform_edt(terre)
    continent = np.where(terre, -0.11 + np.clip(cote / 40, 0, 1) * 0.12 + np.clip(h, 0, 1.2) * 0.75,
                         -0.12 - np.clip(mer / 25, 0, 1) * 0.35 - np.clip((mer - 25) / 120, 0, 1) * 0.55)
    continent = ndimage.gaussian_filter(continent, 1.2)
    base = np.zeros((N, N))
    for nom, (i, _) in REGIONS.items():
        base[region == i] = EROSION.get(nom, 0.2)
    base = ndimage.gaussian_filter(base, 10)
    erosion = base - np.clip(h - 0.32, 0, 1) * 2.2
    erosion = np.where(rivieres, np.maximum(erosion, 0.5), erosion)
    climat = {"hautgivre": (-0.8, 0.0), "pins_noirs": (-0.35, 0.55), "lande": (-0.3, -0.45),
              "sylvanor": (0.08, 0.7), "comte": (0.08, 0.05), "valombre": (0.08, -0.55),
              "cendres": (0.8, -0.8), "steppes": (0.8, 0.15), "ombrelune": (0.45, 0.65), "iles": (0.45, -0.3)}
    vraie = region.copy()
    vide = np.isin(region, [REGIONS[k][0] for k in ("plage", "riviere", "ocean", "lac")])
    _, (iy, ix) = ndimage.distance_transform_edt(vide | ~terre, return_indices=True)
    vraie = np.where(terre & vide, region[iy, ix], region)
    _, (iy, ix) = ndimage.distance_transform_edt(~terre, return_indices=True)
    vraie = np.where(terre, vraie, vraie[iy, ix])
    temperature = np.zeros((N, N))
    humidite = np.zeros((N, N))
    for nom, (t, hu) in climat.items():
        masque = vraie == REGIONS[nom][0]
        temperature[masque] = t
        humidite[masque] = hu
    temperature = np.minimum(ndimage.gaussian_filter(temperature, 5) - np.clip(h - 0.45, 0, 1) * 1.6, 0.85)
    humidite = ndimage.gaussian_filter(humidite, 5)
    volcan_ile = region == REGIONS["volcan"][0]
    zone = ndimage.binary_dilation(volcan_ile, iterations=3)
    temperature = np.where(zone, 1.0, temperature)
    humidite = np.where(zone, -0.3, humidite)
    cendres = vraie == REGIONS["cendres"][0]
    nuances = ndimage.gaussian_filter(np.random.default_rng(GRAINE + 3000).random((N, N)), 14)
    nuances = np.argsort(np.argsort(nuances.ravel())).reshape(N, N) / (N * N)
    humidite = np.where(cendres, -1.0 + nuances * 0.62, humidite)
    couche("temperature", np.clip(temperature, -1, 1), -1.0, 1.0, 0.2)
    couche("humidite", np.clip(humidite, -1, 1), -1.0, 1.0, 0.0)
    couche("continent", continent, -1.2, 1.0, -1.2)
    couche("erosion", np.clip(erosion, -1, 1), -1.0, 1.0, 0.3)


def dessiner(h, terre, region, rivieres, centres, chemin):
    palette = np.zeros((256, 3), dtype=np.float64)
    for _, (i, c) in REGIONS.items():
        palette[i] = c
    couleur = palette[region]
    gy, gx = np.gradient(h * 900)
    ombre = np.clip(1 + (-gx - gy) * 0.5, 0.55, 1.35)
    couleur *= np.where(terre, ombre, 1)[..., None]
    neige = terre & (h > 0.55 + bruit(np.random.default_rng(1), N, 6) * 0.15)
    couleur = np.where(neige[..., None], couleur * 0.3 + np.array([245, 248, 250]) * 0.7 * ombre[..., None], couleur)
    profondeur = np.clip(-h / 0.5, 0, 1)
    eau = np.array([92, 128, 146]) * (1 - profondeur[..., None]) + np.array([40, 62, 82]) * profondeur[..., None]
    couleur = np.where(terre[..., None], couleur, eau)
    couleur = np.where(rivieres[..., None], np.array([72, 118, 150]), couleur)
    papier = np.array([236, 222, 188])
    couleur = couleur * 0.82 + papier * 0.18
    from scipy import ndimage
    bord = terre ^ ndimage.binary_erosion(terre)
    couleur[bord] = [52, 40, 30]
    image = Image.fromarray(np.clip(couleur, 0, 255).astype(np.uint8)).resize((2048, 2048), Image.LANCZOS)
    trait = ImageDraw.Draw(image)
    try:
        titre = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf", 40)
        petit = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSerifCondensed-BoldItalic.ttf", 30)
    except OSError:
        titre = petit = ImageFont.load_default()
    for nom, (cx, cy) in centres.items():
        texte = NOMS.get(nom, "Île")
        police = titre if texte.isupper() else petit
        l = trait.textlength(texte, font=police)
        x, y = cx * 2048 - l / 2, cy * 2048
        trait.text((x, y), texte, font=police, fill=(40, 28, 18), stroke_width=3, stroke_fill=(236, 222, 188))
    km = 1000 / ECHELLE * 2048 / N
    trait.rectangle([80, 1960, 80 + km, 1972], fill=(40, 28, 18))
    trait.text((80, 1915), "1000 blocs", font=petit, fill=(40, 28, 18))
    image.save(chemin)


if __name__ == "__main__":
    main()
