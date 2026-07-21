# Discify

Widget Spotify desktop flottant, personnalisable, construit avec Tauri v2 +
Rust + Svelte/TypeScript.

**Statut : Phase 6 (personnalisation) terminée.** Connexion Spotify, lecture
en cours avec contrôles, overlay déplaçable/verrouillable, et un moteur de
thème complet (10 presets, personnalisation en direct, couleurs dynamiques
extraites de la pochette, effets) sont en place — voir
`docs/superpowers/specs/` pour la spec complète et la feuille de route par
phases. Restent : tests automatisés, durcissement sécurité/perf, et la
documentation de build multiplateforme (phase 7).

Pour connecter votre compte Spotify, suivez d'abord
[docs/SPOTIFY_SETUP.md](docs/SPOTIFY_SETUP.md).

## Structure

- `src-tauri/` — backend Rust (fenêtres, tray, futur : auth Spotify, polling,
  stockage sécurisé)
- `src/widget/` — fenêtre widget (overlay always-on-top, transparente)
- `src/settings/` — fenêtre de paramètres
- `index.html` / `settings.html` — points d'entrée Vite pour chacune des deux
  fenêtres

## Prérequis

- Rust stable + Cargo
- Node.js 20+ et npm
- Toolchain Tauri v2 (voir [prerequisites Tauri](https://v2.tauri.app/start/prerequisites/) pour votre OS)

## Développement

```bash
npm install
npm run tauri dev
```

## Build

```bash
npm run tauri build
```

## Licence

MIT
