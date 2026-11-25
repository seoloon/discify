# Presets matériels — Platine, Cassette, Billet [NOUVEAU]

Trois nouveaux presets validés par Antoine, esprit « hardware » (boîtier alu,
étiquettes mono, accent orange `#FF5A1F`). **À faire après la parité des 7
presets** (hors périmètre du plan Slint actuel).

Références : `reference/hardware/<id>-{aluminium,graphite}.png` (@2x, à 46 %
de progression) et `reference/hardware/<id>.html` (animé : disque et
bobines tournent, aiguilles bougent).

## À ajouter côté code

- Ids proposés **[DÉCISION]** : `turntable`, `cassette`, `ticket` dans
  `PlayerLayoutId`, la validation Rust des réglages et `layouts::window_size` :
  `turntable` 380 × 200, `cassette` 380 × 220, `ticket` 420 × 160.
- Nouveau réglage **finition** `aluminium | graphite` pour ces trois presets
  (couleurs : `tokens.json > hardware`). Ils ignorent le thème clair/sombre
  et l'accent utilisateur : l'accent est toujours `#FF5A1F`. **[DÉCISION]**
  « Magic colors » pourrait teinter l'étiquette de la cassette et le papier
  du billet.
- Polices : IBM Plex Mono (500/600) pour les étiquettes, Barlow Condensed
  700 pour les gros chiffres du billet, Inter pour titres.
- Animations à arrêter en pause et quand les animations Windows sont coupées.

## Platine — 380 × 200, rayon 18

- Boîtier `body`, contour 1 px `line`.
- **Plateau** (gauche) : socle 176 × 176 en (12, 12), rayon 12, fond `panel`.
  - Anneau de points stroboscopiques : cercle Ø 168 centré, couronne de
    rayon 80,5–83, points `ink2` de 2° tous les 7,5°.
  - Disque Ø 156 : sillons `repeating-radial-gradient(#161616 0–2,5, #1F1F1F 3)`,
    ombre `0 2 6 #00000059`.
  - Étiquette = pochette ronde Ø 64 centrée, avec un point blanc 4 px
    (repère de rotation). **Tourne à 33⅓ tr/min (1,8 s/tour) en lecture.**
  - Axe central 6 px `#D9D9D6`.
- **Bras** (SVG) : pivot en (186, 26), socle Ø 22 `panel`, moyeu Ø 10
  `metal`. Bras = trait 3,5 px `metal` de longueur 116, contrepoids 9 × 11
  `ink` derrière le pivot, cellule 18 × 10 orange au bout.
  **L'angle suit la progression** : la pointe passe d'un rayon de 76 px
  (bord du disque, 0 %) à 36 px (près de l'étiquette, 100 %) autour du
  centre (100, 100). Angle = solution de |pivot + 116·(cos α, sin α) − centre| =
  76 − 40·p, avec α ∈ [140°, 200°] (environ 178° → 157°). Voir le JS de
  `reference/hardware/platine.html`.
- **Panneau droit** (x 204 → 368, hauteur 176, `space-between`) :
  - Écran 86 px, fond `#121212`, rayon 8, padding 8 10 : ligne mono 9 px
    « ▶ PLAY » orange / « SIDE A » `#8A8A8A` ; titre Inter 14 / 700 blanc ;
    artiste 11 `#A0A0A0` ; temps mono 12 / 600 « 01:47 » + « / 03:52 » gris.
  - 3 touches 30 px (grille 3 colonnes, gap 6), fond `key`, rayon 6, ombre
    intérieure basse 2 px : « 33 » (LED orange 4 px en haut à gauche = actif),
    « 45 », pause (icône). Décoratives au départ ; la touche pause peut
    appeler `play-pause()`.
  - Règle de progression : 11 graduations (grandes à 0/50/100), curseur
    orange 3 × 12, chiffres mono 9 « 0 · 50 · 100 ».
- Pause : le bras se relève (petite rotation vers le socle) et le disque
  ralentit jusqu'à l'arrêt (~0,6 s).

## Cassette — 380 × 220, rayon 16

- Boîtier `body`, 4 vis Ø 10 (fond `panel`, fente `ink2`) à 10 px des coins.
- **Étiquette** (20, 14), 340 × 136, rayon 8, fond `label` :
  - Bande orange 24 px : carré « A » 18 px (fond `#1A1A1A`, lettre orange),
    à droite « C-60 · DISCIFY · TYPE II » mono 9 / 600, tracking 0,12 em.
  - Titre Inter 16 / 700 + à droite temps mono 11 / 600 (« 01:47 » `ink`,
    « / 03:52 » `ink2`) ; dessous artiste 11 `ink2`.
  - **Fenêtre** 210 × 50 en (65, 78) de l'étiquette, rayon 25, fond
    `#1C1C1C` : deux bobines en (42, 25) et (168, 25).
    - Bande `#6B5444` : rayon gauche = 9 + 14·(1 − p), droit = 9 + 14·p.
      La bande relie le bas des deux bobines via (105, 46).
    - Moyeux Ø 16 `#EDEDED` avec 4 crans, **tournent en lecture (2,4 s/tour,
      sens anti-horaire)**.
    - Au centre : pourcentage mono 8 « 046% ».
- **Bas** : trapèze (92,221)→(110,160)→(270,160)→(288,221) fond `panel`.
  - 2 VU-mètres en (150, 203) et (230, 203) : arc r 18 `ink2`, zone rouge
    orange en fin d'arc, aiguille 19 px `ink` qui bouge.
    **Branchement : aiguilles = `Waveform.rms`** (la capture est mono :
    même valeur, déphasée de ~0,4 s sur R pour la vie). Labels « L » / « R »
    mono 8.
  - Deux trous carrés 6 px au centre.
- Changement de morceau : petite avance rapide des bobines (0,5 s).

## Billet — 420 × 160 (forme de ticket, fenêtre transparente)

- Contour SVG : rectangle arrondi 12 avec **deux encoches Ø 24** en x = 300
  (haut et bas), fond `paper`, trait 1 px `line`. Perforation verticale
  pointillée en x = 300 (tirets 1,5 / 4, `ink2`).
- **Partie principale** (16, 12) → 268 × 136, colonne :
  - En-tête mono 9 / 600, tracking 0,14 em : « ADMIT ONE » `ink2` /
    carré orange 6 px + « DISCIFY LIVE » ; filet 1 px `rule` dessous.
  - Titre Barlow Condensed 40 / 700, capitales, line-height 0,9.
  - Artiste Inter 13 / 500 `ink2`.
  - Pied (filet au-dessus), grille 3 colonnes : labels mono 8 « 01 ALBUM »,
    « 02 PISTE », « 03 DURÉE », valeurs Inter 12 / 600. Album et n° de piste
    viennent de SMTC (`AlbumTitle`, `TrackNumber`/`AlbumTrackCount`) ;
    champ masqué si absent.
- **Souche** (312, 12) → 96 × 136, centrée : « TIME » mono 8 ; temps Barlow
  Condensed 36 ; « / 03:52 » mono 10 `ink2` ; **code-barres** de 22 barres
  (largeurs 2,1,3,1,2,4,1,2,1,3,2,1,4,1,2,3,1,2,1,3,2,1, gap 2, hauteur 30) :
  une barre est orange si son centre ≤ progression, sinon `ink` 28 % ;
  dessous « 046% » mono 8.
- Changement de morceau : la souche se détache et tombe (0,4 s), le nouveau
  billet glisse en place. Pause : tampon « ENTRACTE » posé en biais.
