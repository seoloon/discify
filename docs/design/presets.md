# Les 7 presets du widget — redesign

Références : `reference/presets/<id>-{sombre,clair,magic}.png` (@2x) et
`reference/presets/<id>.html` (CSS exact, thème sombre).
Tailles de fenêtre **inchangées** (`layouts.ts`). Les `id` et la clé
`appearance.player_layout` ne changent pas.

## Commun à tous les presets

**Thèmes** (`tokens.json > widget.themes`) — mêmes rôles partout :

| rôle | sombre | clair | usage |
|---|---|---|---|
| `bg` | `#141418` | `#F5F5F7` | fond du widget (alpha × `opacity`) |
| `fg` | `#FFFFFF` | `#141418` | titre, temps forts |
| `fg2` | blanc 64 % | `#141418` 62 % | artiste, temps secondaires |
| `surface` | blanc 7 % | `#141418` 5 % | tuiles (Boxy), barres de titre |
| `line` | blanc 10 % | `#141418` 9 % | filets, contours 1 px |
| `track` | blanc 14 % | `#141418` 12 % | rail des barres de progression |
| `accent` | `tint_color` (déf. `#E2A355`) | idem | remplissage progression, égaliseur |

« Magic » (couleurs dynamiques + fond dynamique) : `bg = palette.dominant`,
`accent = palette.accent`, `fg/fg2` blancs si `palette.is_dark` sinon encre —
même logique que `legacy/src/features/appearance/applyAppearance.ts`. Si
« fond dynamique » est coupé, seul l'accent suit la pochette.

**Typo** : Inter partout (sauf Shell → JetBrains Mono, en-tête Statut →
Space Grotesk). **Les temps sont en chiffres tabulaires** (`font-variant-numeric:
tabular-nums` → en Slint, Inter a des chiffres quasi tabulaires ; sinon fixer
la largeur des labels de temps).

**Égaliseur** (en attendant la vraie waveform) : barres de 3 px de large
(2,5 px dans macOS), gap 2 px (3 px dans Boxy), rayon 2, couleur `accent`,
hauteurs fixes listées par preset ci-dessous, animées comme legacy
(`EqualizerBars.svelte`). Voir § Où brancher la waveform.

**Barre de progression** : rail `track`, remplissage `accent`, extrémités
arrondies (rayon = hauteur / 2). Pas de poignée sauf Statut.

**Pochette** : rayon propre à chaque preset (ci-dessous) ; formes
`canvas`/`vinyl`/`none` et la lueur gardent le comportement legacy
(`AlbumArt.svelte`). Si `cover_shape = none`, la colonne texte prend la place.

**Texte trop long** : ellipsis par défaut, marquee legacy conservé
(`marquee.ts`, aller-retour 6 s, pause aux extrémités).

---

## Compact — 360 × 110, rayon 18

![](reference/presets/compact-sombre.png)

- Racine : padding 14, rangée, `align-items: center`, gap 14.
  **Une seule surface** (plus de deux panneaux séparés comme legacy).
- Pochette 82 × 82, rayon 12, ombre `0 6 18 #00000047`.
- Colonne texte : hauteur 82, `space-between`.
  - Haut : rangée `space-between`, gap 10.
    - Titre Inter 15 / 600, line-height 1.25 ; artiste Inter 13 / 400 `fg2` ;
      gap 3 ; padding-top 2.
    - Égaliseur 4 barres, hauteurs 7 / 14 / 9 / 12, boîte 14 px, margin-top 4.
  - Bas : colonne gap 6.
    - Progression 4 px.
    - Rangée temps `space-between` : Inter 11 / 500 `fg2` (`1:47` … `3:52`).

## Boxy — 340 × 170, rayon 20

![](reference/presets/boxy-sombre.png)

- Racine : padding 12, colonne, gap 10. On **garde les blocs** (identité du preset).
- Rangée (flex 1), gap 10 :
  - Pochette 130 × 130 (pleine hauteur de la rangée), rayon 14.
  - Pile (flex 1), gap 8, deux tuiles de même hauteur (61 px) :
    - Tuile info : fond `surface`, rayon 12, padding 0 14, centrée, gap 4.
      Titre Inter 16 / 700 ; artiste 13 `fg2`.
    - Tuile méta : fond `surface`, rayon 12, padding 0 14, rangée
      `space-between`, gap 8. Temps courant Inter 13 / 600 `fg` ; égaliseur
      9 barres, gap 3, boîte 20 px, hauteurs 8/18/12/16/7/20/11/15/9 ; durée
      13 / 600 `fg2`.
- Progression pleine largeur 6 px.

## Gallery — 240 × 350, rayon 22

![](reference/presets/gallery-sombre.png)

- Racine : padding 12 12 16, colonne `space-between`.
- Pochette 216 × 216, rayon 14, ombre `0 10 24 #00000040`.
  - Badge égaliseur incrusté : bas-gauche (10, 10), pilule hauteur 26,
    padding 0 9, rayon 13, fond `#0A0A0E8C`, 4 barres 6/12/8/11.
- Bloc texte (padding 0 4), gap 4 : titre Inter 17 / 700 ; artiste 13 `fg2`.
  **Plus de panneau** derrière le texte.
- Pied (padding 0 4), gap 7 : progression 4 px, puis temps 11 / 500 `fg2`
  aux deux extrémités.

## Minimal — 300 × 54, rayon 27 (capsule)

![](reference/presets/minimal-sombre.png)

- Racine : padding 6 18 6 6, rangée centrée, gap 11.
- **La barre devient un anneau de progression autour de la pochette** :
  - Boîte 42 × 42 (concentrique avec la capsule : 27 − 6 = 21 de rayon).
  - Anneau : cercle r 19,5, trait 3 ; rail `track`, arc `accent` à bouts
    ronds, départ à 12 h, sens horaire (longueur = progression × 2πr).
  - Pochette ronde 32 × 32 centrée (inset 5).
- Texte (flex 1, ellipsis, Inter 13) : titre 600 + « · artiste » en `fg2`.
- Égaliseur 3 barres 6/12/8, boîte 12.

## macOS — 340 × 122, rayon 14

![](reference/presets/macos-sombre.png)

- Fond `bg` (sombre : `#1C1C21`), contour intérieur 1 px `line`.
- Barre de titre 30 px, fond `surface`, filet bas 1 px `line` (**plus de
  bordure accent**), padding 0 12, grille 3 colonnes égales :
  - Feux 12 × 12, gap 8 : `#FF5F57`, `#FEBC2E`, `#28C840`, liseré intérieur
    0,5 px noir 20 %.
  - Titre centré « Discify » Inter 12 / 600 `fg2`.
  - Égaliseur à droite, 4 barres de 2,5 px : 6/12/8/10.
- Contenu : padding 12 14, rangée centrée, gap 12.
  - Pochette 68 × 68, rayon 8.
  - Colonne hauteur 68, `space-between` : titre 14 / 600, artiste 12 `fg2`
    (gap 2) ; en bas rangée gap 8 : temps 11 / 500 `fg2` · barre 4 px (flex) ·
    durée.

## Shell — 360 × 156, rayon 12

![](reference/presets/shell-sombre.png)

- Police JetBrains Mono partout. Fond sombre `#15171D` (thème propre, voir
  `tokens.json > widget.overrides.shell`), contour 1 px `line`.
- Barre de titre 28 px, fond `surface`, filet bas `line`, padding 0 10 0 12 :
  - Gauche : icône prompt (chevron + trait, 12 px, `accent`) + « discify — zsh »
    11 / 600 `fg2`, gap 7.
  - Droite : réduire / agrandir / fermer en icônes traits 10 px `fg2`, gap 12
    (plus de pastille rose).
- Corps : padding 10 14, 5 lignes de 12 px, line-height 19 :
  1. `~/music ❯` (accent, 700) ` discify ` ` --now-playing` (`fg2`)
  2. `title` (`fg2`, colonne 56 px) puis titre en 700
  3. `artist` puis artiste
  4. `[` + 11 × `█` accent + 13 × `░` `dim` + `]` + ` 46%` (letter-spacing −0,5
     sur la barre). 24 cellules au total, arrondi au plus proche.
  5. `01:47 / 03:52` (600) + `▶ playing` / `❚❚ paused` (`fg2`) + curseur bloc
     7 × 14 `fg` qui clignote (1,1 s, steps).

## Discord → « Statut » — 360 × 146, rayon 16

![](reference/presets/discord-sombre.png)

**[DÉCISION]** nom affiché « Statut » (l'id reste `discord`). Inspiré d'une
carte d'activité, sans recopier l'UI Discord (plus de barre blanche qui
dépasse à gauche, plus de couleurs Discord en dur).

- Racine : padding 14 16, colonne centrée, gap 12, fond `#1E1F24` en sombre.
- En-tête 18 px, `space-between` :
  - Logo Discify 18 px (`assets/brand/mark-small-on-dark.svg`, disque qui suit
    le thème) + « discify » Space Grotesk 14 / 700, tracking −0,02 em +
    « · ÉCOUTE EN COURS » Inter 11 / 600, capitales, tracking 0,06 em, `fg2`.
  - Égaliseur 4 barres 7/14/9/12.
- Corps : rangée centrée, gap 14.
  - Pochette 76 × 76, rayon 12 ; badge « live » 22 px en bas à droite
    (−5, −5) : rond `bg` + pastille 12 px `accent`.
  - Colonne gap 3 : titre 16 / 700 ; artiste 13 `fg2` ; rangée progression
    (margin-top 9, gap 10) : temps 11 / 600 `fg2` · rail 5 px avec poignée
    ronde 11 px blanche (ombre `0 1 3 #00000059`) · durée.

---

## Où brancher la waveform (Task 8)

Le plan dit de ne pas brancher la waveform dans les anciens layouts. Avec ce
redesign, proposition **[DÉCISION]** :

| Preset | Emplacement | Bandes |
|---|---|---|
| Compact, Gallery, macOS, Statut | remplace l'égaliseur (même boîte) | 4 bandes (moyennes des 48) |
| Boxy | remplace l'égaliseur de la tuile méta | 9 bandes |
| Minimal | égaliseur 3 bandes | 3 |
| Shell | aucun (ou ligne ASCII `▁▂▃▅▇` en option) | — |
| Cassette | aiguilles des VU-mètres = `rms` | — |

Hauteur de barre = `max(0.15, band) × boîte`, attaque/relâche déjà lissées par
`analysis::bands`.
