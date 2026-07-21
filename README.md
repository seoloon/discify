# Discify

Widget Spotify desktop flottant, personnalisable, construit avec Tauri v2 +
Rust + Svelte/TypeScript.

Se connecte à votre compte Spotify (OAuth 2.0 + PKCE, sans client secret
embarqué), affiche le morceau en cours avec une progression interpolée
fluide, reste au-dessus des autres fenêtres, se déplace et se verrouille, et
se personnalise entièrement (10 presets, thème live, couleurs extraites de
la pochette, effets désactivables).

**Statut : les 7 phases du projet sont livrées** — authentification, lecture
+ contrôles, overlay (position/lock/click-through/raccourci global),
personnalisation, tests automatisés, et cette documentation. Voir
[docs/superpowers/specs/](docs/superpowers/specs/) pour la spec de
conception complète.

## Démarrage rapide

```bash
npm install
npm run tauri dev
```

Pour connecter votre compte Spotify, vous devez d'abord créer votre propre
application sur le Spotify Developer Dashboard (aucun identifiant partagé
n'est embarqué dans Discify) — suivez
[docs/SPOTIFY_SETUP.md](docs/SPOTIFY_SETUP.md).

## Fonctionnalités

- **Authentification** — OAuth 2.0 Authorization Code + PKCE, serveur de
  callback local, refresh automatique des tokens, stockage sécurisé via le
  trousseau système (Windows Credential Manager / macOS Keychain / Secret
  Service Linux).
- **Lecture** — polling adaptatif (3s en lecture, 10s en pause, ralenti si
  le widget est masqué), interpolation locale de la progression, gestion du
  rate limiting (429 + `Retry-After`) et backoff exponentiel sur erreur
  réseau.
- **Contrôles** — play/pause/suivant/précédent/volume/aléatoire/répétition/
  changement d'appareil, avec optimistic UI et retour arrière si la
  commande échoue. Les limitations Spotify (compte non Premium, aucun
  appareil actif) sont affichées clairement plutôt que masquées.
- **Widget** — transparent, sans décoration, always-on-top, déplaçable,
  redimensionnable, verrouillable, click-through, raccourci global
  (`Ctrl+Alt+D`) et icône de zone de notification pour afficher/masquer.
  Position persistée et restaurée par écran, avec repli automatique si
  l'écran utilisé n'existe plus.
- **Personnalisation** — 10 presets intégrés, éditeur de thème en direct,
  couleurs dynamiques extraites localement de la pochette (jamais envoyée à
  un service tiers), effets (pulsation, glow, mode vinyle, défilement des
  titres longs) respectant `prefers-reduced-motion`, import/export JSON.

## Structure

```
src-tauri/src/
  spotify/    auth (PKCE), client (API Spotify), models, playback (polling), rate_limit
  storage/    secure_tokens (keyring), settings (JSON versionné), presets
  window/     position (multi-écrans), widget (lock/click-through/resize)
  palette.rs  extraction de couleurs depuis la pochette (côté Rust, pas de canvas webview)
  commands.rs surface de commandes Tauri exposée au frontend
  tray.rs     (intégré dans lib.rs)
src/
  features/   auth, player, widget, presets, theme, devices — logique par domaine
  stores/     état réactif (Svelte 5 runes) : player, presets, palette, window, auth
  types/      types TypeScript partagés
  widget/     fenêtre widget (point d'entrée index.html)
  settings/   fenêtre de paramètres (point d'entrée settings.html)
```

## Développement

```bash
npm install
npm run tauri dev      # lance l'app en mode développement
npm run check           # type-check Svelte/TS
npm test                 # tests frontend (Vitest)
cd src-tauri && cargo test   # tests backend (Rust)
```

## Build

Voir [docs/BUILDING.md](docs/BUILDING.md) pour les instructions détaillées
par OS (Windows/macOS/Linux) et les limitations connues de chaque
plateforme (notamment click-through et always-on-top sous Wayland).

```bash
npm run tauri build
```

## Tests

- **Automatisés** : `cargo test` (PKCE, parsing Spotify, rate limiting,
  migrations/corruption de `settings.json`, position multi-écrans,
  validation des presets) et `npm test` (interpolation de progression,
  contrôles optimistic UI, sanitisation des thèmes importés, store presets).
- **Manuels** : tout ce qui dépend réellement d'un compte Spotify ou
  d'interactions OS — voir [docs/MANUAL_TESTING.md](docs/MANUAL_TESTING.md).

## Sécurité

Aucun client secret Spotify dans le code (flow PKCE). Tokens jamais exposés
au frontend ni journalisés, jamais dans `localStorage`. Permissions Tauri
minimales par fenêtre (voir `src-tauri/capabilities/`). CSP stricte. Les
presets importés sont validés et sanitisés champ par champ (types/plages/
enums) avant de devenir des valeurs CSS, pas simplement fusionnés avec les
valeurs par défaut. Pas de plugin shell/fs — seulement `opener` (liens
externes) et `global-shortcut`.

## Licence

MIT
