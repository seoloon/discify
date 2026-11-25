# Funky Mode — plein écran, au propre

Références : `reference/funky/neon-{temps,accent,repos}.png` (3 instants de la
pulsation), `led.png`, `lasers.png`, `partition.png` (règles et chronologie),
et `neon.html`, `led.html`, `lasers.html` **animés à 124 BPM** (à ouvrir dans un
navigateur pour voir le rythme).

Le problème de legacy : des `box-shadow` inset énormes qui envahissent tout
l'écran et des lasers qui tournent au hasard depuis le centre. Le principe ici :
**un seul anneau de lumière collé aux bords**, le centre reste lisible.

## Fenêtres

Inchangé par rapport au plan (Task 7) : une fenêtre par écran, transparente,
click-through, always-on-top, sans bordure, même phase sur tous les écrans.

## Couche 1 — l'anneau (toujours là)

- Anneau à **8 px** des bords de l'écran, **4 px** d'épaisseur, rayon **22 px**.
- Couleur : dégradé conique `#FFB86B → #E0457B (28 %) → #8B5CF6 (52 %) →
  #E0457B (76 %) → #FFB86B`, soit les couleurs de la pochette en vrai
  (`accent`, `dominant`, et une 3e de la palette). Max 3 couleurs.
  Le dégradé **tourne d'un tour toutes les 4 mesures** (7,74 s à 124 BPM).
- Cœur : filet blanc 1 px à 55 % au milieu de l'anneau (inset 9,5, rayon 20,5)
  pour l'effet néon.
- Halo : copie de l'anneau en 12 px d'épaisseur (inset 4, rayon 26), floutée
  de **26 px**. Largeur visible max ≈ 48 px.
- Source « Aléatoire » : nouvelle paire de teintes à chaque temps (legacy).
  Source « Unie » : couleur choisie + version éclaircie (legacy `lighten 0.45`).

En Slint : pas de dégradé conique natif → soit rendu de l'anneau en image
(précalculée par écran, regénérée au changement de palette) puis rotation de
teinte, soit 4 `Rectangle` (un par bord) en dégradé linéaire + coins en arcs.
Le flou du halo peut être une image précalculée (même technique que
`cover_fx::blurred`).

## Pulsation (une mesure = 4 temps)

Courbes en `ease-out` après chaque impact, 8 pas par mesure :

| instant | 0 | 1/8 | 2/8 | 3/8 | 4/8 | 5/8 | **6/8 (temps 4)** | 7/8 |
|---|---|---|---|---|---|---|---|---|
| opacité anneau | 0,95 | 0,5 | 0,95 | 0,5 | 0,95 | 0,5 | **1** | 0,5 |
| luminosité anneau | 1,2 | 1 | 1,2 | 1 | 1,2 | 1 | **1,75** | 1 |
| opacité halo | 0,5 | 0,12 | 0,5 | 0,12 | 0,5 | 0,12 | **1** | 0,12 |

- Le temps 4 garde les mêmes formes, seulement plus fort, et la couleur tire
  vers le blanc chaud `#FFF1DD`. **Si « Accent sur le 4e temps » est coupé,
  il est identique aux autres temps** (même règle que legacy).
- `funky_mode_intensity` : multiplie la largeur du halo (12 → 48 px) et la
  luminosité max ; `funky_mode_speed` : multiplie le tempo ;
  `funky_mode_beat_emphasis` : multiplie seulement l'impact du temps 4.
- Tempo : vrai BPM via la capture audio quand dispo (phase 5), sinon le
  pseudo-BPM legacy (`96 + hash % 49`). Phase recalée au début du morceau et
  à la reprise (legacy `phaseDelayMs`).
- Entrée / sortie : fondu 400 ms à la lecture, à la pause, au changement de
  morceau.

## Stroboscope

Remplace la respiration par un flash net d'1/8 de mesure sur chaque temps,
puis noir. **Plafond de sécurité : 3 flashs par seconde maximum** (WCAG
2.3.1) — au-delà, ne flasher qu'un temps sur deux. Legacy peut dépasser
(144 BPM × vitesse 2,5 = 6 flashs/s) : c'est voulu de corriger.

Si les animations Windows sont désactivées (`UISettings.AnimationsEnabled`) :
pas de flash ni de rotation, respiration lente de 6 s.

## Couche 2 — « Lasers & projecteurs » (option `funky_mode_burn_eyes`)

Voir `lasers.png` / `lasers.html`. Remplace les lasers centraux aléatoires.

- **3 projecteurs** partant du bord haut, en x = 24 %, 50 %, 76 % de la largeur :
  cône 520 px de large en bas, 860 px de haut (trapèze 47 %–53 % en haut),
  dégradé vertical couleur 55 % → transparent à 82 %, flou 16 px, mélange
  `screen`. Balancement ±14° autour du haut, **2 mesures par aller**,
  déphasés d'½ et ¼ de mesure.
- **2 éventails laser** depuis les coins bas (14 px des bords) : 4 faisceaux
  de 2 px chacun, à −18°, −30°, −42°, −54° (coin gauche) et symétriques à
  droite, dégradé couleur → transparent à 50–62 % de leur longueur (1500 px),
  lueur 8 px. L'éventail entier oscille de ±9° sur 4 mesures.
- Couleurs : projecteurs violet / rose, lasers ambre à gauche, rose à droite
  (= couleurs de la palette).

## [NOUVEAU] Style « LED »

Voir `led.png` / `led.html`. Option de style (Néon | LED) à ajouter dans les
réglages Funky si Antoine valide.

- 148 segments : 48 en haut et en bas, 26 sur chaque côté, longueur 22 px,
  épaisseur 5 px, à 10 px du bord, coins de 26 px laissés vides.
- Couleur de chaque segment selon sa position sur le tour (même dégradé que
  l'anneau).
- Une **chasse** fait le tour de l'écran dans le sens horaire en 2 mesures :
  segment allumé à 100 %, traîne qui retombe à 22 % sur ~20 % du tour.
- Par-dessus, la luminosité de toute la couronne suit la pulsation
  (×1,35 sur les temps, ×2,3 sur le temps 4).

## [NOUVEAU] Indicateur de tempo

Petite pilule en haut au centre (32 px, fond `#0C0C10C7`, mono 11 px) :
« FUNKY · 124 BPM · ● ● ● ● » (le point du temps en cours s'allume, le 4e en
ambre). Désactivé par défaut. À valider.
