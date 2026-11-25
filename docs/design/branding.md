# Branding Discify

Planches : `reference/brand/logo.png`, `icone.png`, `couleurs-typo.png`.
Fichiers prêts à l'emploi : `assets/brand/` et `assets/fonts/`.

## Le symbole

Une pochette (rectangle arrondi violet) d'où sort un disque : la silhouette
forme un **D**. Le petit trait blanc sur la pochette = la barre de progression
du widget. Grille 64 × 64 :

- Disque : cercle (39, 32) r 23 ; sillons r 18,5 et r 14 (1 px, 14–16 %) ;
  étiquette ambre `#E2A355` r 7 ; trou r 1,8.
- Pochette : rect (6, 9) 27 × 46, rayon 7, `#8B5CF6`.
- Barre : rect (11, 44) 17 × 3,5, rayon 1,75, blanc 40 % + remplissage 9 px blanc.
- Le disque **s'inverse avec le fond** : papier `#F5F3EF` sur fond sombre,
  encre `#111116` sur fond clair.

| Fichier | Usage |
|---|---|
| `mark-on-dark.svg` / `mark-on-light.svg` | symbole complet, ≥ 48 px |
| `mark-small-on-{dark,light}.svg` | ≤ 32 px : sans sillons ni barre, étiquette plus grosse |
| `mark-mono-{white,black,currentcolor}.svg` | une couleur, séparation pochette/disque en vrai vide (masque) |
| `lockup-on-{dark,light}.svg` | symbole + « discify » (texte vectorisé) |
| `wordmark-{white,ink}.svg` | « discify » seul |
| `app-icon.svg` / `app-icon-small.svg` | icône d'app (fond `#1A1622`, rayon 22,7 %) ; variante small pour ≤ 32 px |
| `app-icon.ico` | Windows : 16, 24, 32, 48, 64, 128, 256 (petites tailles = variante small) |
| `png/app-icon-{16…1024}.png` | toutes tailles ; remplace `assets/icon.png` (128) |
| `tray-{white,black}.svg`, `png/tray-*-{16,20,24,32,48}.png` | icône de zone de notification : blanche pour barre des tâches sombre, noire pour claire |

Wordmark : « discify » en minuscules, Space Grotesk Bold, tracking −0,045 em.
Pas d'autre police pour le nom.

## Couleurs

| Nom | Hex | Usage |
|---|---|---|
| Encre | `#111116` | fond des réglages, texte sur clair |
| Nuit | `#1C1A23` | cartes, surfaces |
| Violet | `#8B5CF6` | marque (pochette du logo) — pas pour du texte |
| Violet 600 | `#7C3AED` | états actifs, interrupteurs, boutons (texte blanc OK) |
| Lilas | `#C4B5FD` | texte/icône violet sur fond sombre |
| Ambre | `#E2A355` | accent par défaut du widget, étiquette du disque |
| Papier | `#F5F3EF` | disque du logo, fonds clairs |
| Orange hardware | `#FF5A1F` | uniquement presets Platine / Cassette / Billet |

Le vert Spotify disparaît (plus de bouton de connexion).

## Typo

| Police | Graisses fournies | Usage |
|---|---|---|
| Inter | 400, 500, 600, 700 | interface, widgets |
| Space Grotesk | 500, 700 | logo, titres des réglages, en-tête Statut |
| JetBrains Mono | 500, 700 | preset Shell, valeurs des curseurs, raccourcis |
| IBM Plex Mono | 500, 600 | étiquettes des presets matériels |
| Barlow Condensed | 700 | gros chiffres du Billet |

Toutes sous licence OFL (fichiers `assets/fonts/OFL-*.txt`, à livrer avec
l'app). Les TTF sont des instances statiques (Inter en taille optique 14) :
pas de dépendance aux polices variables côté Slint. Import Slint : voir
`tokens.slint`.
