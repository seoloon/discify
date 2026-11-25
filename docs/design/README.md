# Discify — design (source de vérité visuelle)

Export du canvas Claude Design « Discify — presets & branding » (25/11/2026).
Ce dossier **remplace `legacy/` comme référence visuelle** pour le port Slint
(`docs/superpowers/plans/2026-11-25-slint-smtc-waveform.md`). `legacy/` reste la
référence pour le **comportement** (fenêtre, tray, raccourcis, réglages persistés,
maths du Funky Mode).

## Règle pour l'agent qui implémente

1. Pour chaque écran, lire d'abord la spec `.md`, puis ouvrir le PNG de
   référence. Le `.html` à côté contient le CSS exact (tailles, couleurs, rayons) :
   en cas de doute sur une valeur, **le HTML fait foi**.
2. Les valeurs sont en **px logiques** (= `px` Slint, avant `size_scale`).
   Les tailles de fenêtre des 7 presets sont **inchangées** par rapport à
   `layouts.ts`.
3. Les couleurs et polices passent par les tokens (`tokens.slint` /
   `tokens.json`), jamais en dur dans les layouts.
4. Ce qui est marqué **[NOUVEAU]** n'existe pas dans legacy : ne pas
   l'implémenter sans feu vert d'Antoine (hors parité). Ce qui est marqué
   **[DÉCISION]** est un choix à confirmer.
5. Le morceau affiché partout (« Neon Tide — Lumen Park », 1:47 / 3:52) et les
   pochettes en dégradé sont des **données de démo**, pas du contenu à coder.

## Ordre conseillé (aligné sur le plan Slint)

| Tâche du plan | À lire ici |
|---|---|
| Task 4 — fenêtre widget + Compact | `tokens.*`, `presets.md` § Commun + § Compact |
| Task 5 — 6 autres layouts | `presets.md` |
| Task 6 — fenêtre de réglages | `reglages.md` |
| Task 7 — Funky Mode | `funky.md` |
| Task 8 — waveform | `presets.md` § Où brancher la waveform |
| Après parité — 3 nouveaux presets | `presets-materiels.md` **[NOUVEAU]** |
| Icône, tray, logo | `branding.md` + `assets/brand/` |

## Contenu

```
docs/design/
  README.md               ce fichier
  tokens.json / .slint    couleurs, thèmes, rayons, polices
  presets.md              les 7 presets redessinés (Compact … Statut)
  presets-materiels.md    Platine, Cassette, Billet [NOUVEAU]
  funky.md                Funky Mode plein écran
  reglages.md             fenêtre de réglages
  branding.md             logo, icône, tray, palette, typo
  reference/
    presets/   <id>-{sombre,clair,magic}.png (@2x) + <id>.html
    hardware/  <id>-{aluminium,graphite}.png (@2x) + <id>.html (animé)
    funky/     neon-{temps,accent,repos}.png, led.png, lasers.png,
               partition.png + .html animés (ouvrir dans un navigateur)
    settings/  <section>.png (fenêtre 720×560) + <section>-complet.png + .html
    brand/     planches logo / icône / couleurs-typo
assets/
  brand/   SVG (logo, lockups, mono, tray, icône d'app), PNG, app-icon.ico
  fonts/   TTF statiques (OFL) : Inter, Space Grotesk, JetBrains Mono,
           IBM Plex Mono, Barlow Condensed + licences OFL-*.txt
```

Les PNG des presets, presets matériels et réglages sont en @2x (une image de
720×220 = un widget de 360×110) ; ceux du Funky Mode (écran 1600×900) et des
planches de marque sont en @1x.
Les HTML chargent les polices depuis Google Fonts : ouverts hors ligne, ils
retombent sur les polices système.

Canvas d'origine (modifiable) : https://claude.ai/artifact/4h4YnTiJZbeFoEjEENTzAF
