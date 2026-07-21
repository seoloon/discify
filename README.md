# Discify

Widget Spotify desktop flottant, personnalisable, construit avec Tauri v2 +
Rust + Svelte/TypeScript.

**Statut : Phase 3 (authentification) terminée.** La connexion Spotify
fonctionne (OAuth PKCE) mais l'affichage du morceau en cours n'est pas
encore implémenté — voir `docs/superpowers/specs/` pour la spec complète et
la feuille de route par phases. Ce README sera complété (instructions de
build par OS, checklist de publication) à la phase de stabilisation.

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
