# Fenêtre de réglages — 720 × 560

Références : `reference/settings/{apparence,funky,comportement,sources}.png`
(fenêtre telle qu'ouverte), `apparence-complet.png` / `funky-complet.png`
(section entière, sans scroll) et les `.html` correspondants.

Thème unique sombre (`tokens.json > settings`). **Un seul accent pour les états
actifs : violet `#7C3AED`** (texte blanc dessus = contraste OK).

## Structure

- Fenêtre 720 × 560, fond `#111116`, rayon 12 si la fenêtre est sans cadre.
- **Barre latérale** 200 px, fond `#16141C`, filet droit 1 px blanc 6 %,
  padding 18 12 14, colonne gap 4 :
  - Logo : `assets/brand/mark-small-on-dark.svg` 24 px + « discify » Space
    Grotesk 19 / 700, tracking −0,03 em ; padding 0 8 18.
  - 4 entrées (boutons 38 px, rayon 8, padding 0 10, gap 10, Inter 13 / 500) :
    Apparence, Funky Mode, Comportement, Sources. Icônes **en traits** 18 px
    (palette, étincelle, fenêtre, note — voir le SVG dans les `.html`), **plus
    d'emoji**. Actif : fond violet 20 %, texte blanc, icône `#C4B5FD`. Inactif :
    texte blanc 68 %, icône blanc 50 %.
  - En bas (margin-top auto) : carte « en cours » fond blanc 4 %, rayon 10,
    padding 10 : pochette 34 px rayon 7 + titre 12 / 600 + « via Spotify »
    11 `fg2` (nom de l'appli source SMTC).
- **Contenu** : padding 24 28 28, scroll vertical sans barre visible.
  - En-tête : titre Space Grotesk 24 / 700 (tracking −0,02 em) + sous-titre
    Inter 13 `fg2`, gap 4, margin-bottom 4.
  - Libellés de groupe : Inter 11 / 600, capitales, tracking 0,08 em, `fg2`.
  - Groupes = cartes `#1C1A23` rayon 12, lignes séparées par un filet 1 px
    blanc 6 %.

## Composants (à faire une fois : `ui/components/`)

- **Ligne réglage** : padding 12 16, rangée gap 16 ; libellé 13 / 600 +
  description 12 `fg2` (margin-top 2) ; contrôle à droite. Sous-réglage
  dépendant : indentation gauche 32.
- **Interrupteur** : 40 × 22, rayon 11, padding 3, pastille blanche 16 px ;
  ON `#7C3AED` (pastille décalée de 18 px), OFF blanc 16 %. Transition 150 ms.
  Rôle accessible « switch ».
- **Sélecteur segmenté** : conteneur `#1C1A23` (ou `#111116` dans une carte),
  padding 4 (3), rayon 10 (9) ; segments 34 (28) px, rayon 7 (6), Inter 12 / 600 ;
  actif `#7C3AED` texte blanc, inactif texte blanc 66 %.
- **Curseur** : libellé 70 px (54 en sous-réglage) + piste (flex) + valeur mono
  12 / 500 alignée à droite sur 40 px. Piste violette.
- **Pastilles de couleur** : 24 px, contour 2 px couleur de carte, anneau 2 px
  blanc quand sélectionnée.
- **Bouton secondaire** : 30 px, contour 1 px blanc 16 %, rayon 7. **Bouton
  principal** : 32 px, fond `#7C3AED`, texte blanc 12 / 600, rayon 8.
- **Encart info / avertissement** : rayon 8, padding 9 12, 12 px ; info fond
  violet 14 % texte `#D8CCFE` ; avertissement fond ambre 12 % texte `#F2C58E`.

## Sections (libellés français repris de legacy)

**Apparence** — « Tout s'applique en direct au widget. »
1. *Preset du lecteur* : grille 4 colonnes, gap 8, cartes boutons (padding 6,
   rayon 10, bordure 1,5 px violette + fond violet 14 % si choisi). Vignette
   58 px fond `#0C0B10` contenant une silhouette **aux vraies proportions du
   preset** (≈ 88 × 50 max) : pochette violette + 3 traits (titre, artiste,
   progression ambre). Nom dessous 12 / 600. Remplace `LayoutThumbnail` legacy.
2. *Pochette* : segmenté Carrée / Canvas / Vinyle / Aucune ; carte Lueur, Fond
   flouté.
3. *Couleurs* : Couleurs dynamiques ; Fond dynamique (sous-réglage, visible si
   la précédente est ON) ; Thème (segmenté Sombre / Clair) ; Couleur d'accent
   (5 pastilles `#E2A355 #A78BFA #4ADE80 #F472B6 #60A5FA` + la couleur perso
   de legacy si besoin) ; Opacité (20–100 %).

**Funky Mode** — « Les bords de vos écrans s'illuminent et pulsent en rythme. »
1. Carte héro : fond violet 14 % sur `#1C1A23`, contour `#C4B5FD` 22 %,
   padding 16 : « Activer le Funky Mode » + interrupteur.
2. Si activé : *Source des couleurs* (Pochette / Aléatoire / Unie) ;
   Intensité 40–200 %, Vitesse 50–250 % ; Accent sur le 4e temps (+ Force
   100–300 %) ; Stroboscope (+ avertissement « Flashs rapides : déconseillé
   en cas de photosensibilité. ») ; Lasers & projecteurs.
   **[NOUVEAU]** Style Néon / LED et indicateur de tempo (voir `funky.md`).

**Comportement** — « Comment le widget vit sur votre bureau. »
- Carte 1 : Verrouiller la position ; Click-through (+ encart info « Pour le
  masquer ou l'afficher : Ctrl+Alt+D ou l'icône de la zone de notification. ») ;
  Redimensionnable (+ bouton secondaire « Taille d'origine » = `size_scale` 1).
- Carte 2 : Masquer en pause (+ Délai 0–300 s) ; Lancer avec Windows.
- Carte 3 : Raccourci global, touches `Ctrl` `Alt` `D` en mono 12 (fond
  `#111116`, rayon 6, liseré bas). Ajouter `Ctrl` `Alt` `F` pour le Funky Mode.

**Sources** — remplace « Compte » (plus d'OAuth) **[NOUVEAU]** —
« Discify lit la session média de Windows : aucun compte à connecter. »
- Carte : une ligne par appli autorisée (Spotify, Deezer, Apple Music, YouTube
  Music) : monogramme 32 px (fond `#2A2733`, rayon 8, Space Grotesk 14 / 700),
  nom, statut avec pastille (vert `#4ADE80` « En lecture », gris « Inactif » /
  « Non détecté » / « Ignorée »), interrupteur. **[DÉCISION]** rendre la liste
  d'applis autorisées configurable (aujourd'hui figée dans le plan).
- « Si plusieurs jouent » : segmenté Dernière lancée / Ordre de la liste.
  Le plan fixe « la plus récente gagne » : **[DÉCISION]** garder seulement ce
  comportement et retirer le choix, ou l'ajouter.
- « Dépannage » + bouton principal « Recharger le widget » (legacy).
