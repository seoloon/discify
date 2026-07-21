# Discify

Widget Spotify desktop flottant, personnalisable, construit avec Tauri v2 +
Rust + Svelte/TypeScript.

Se connecte à votre compte Spotify (OAuth 2.0 + PKCE, sans client secret
embarqué), affiche le morceau en cours avec une progression interpolée
fluide, reste au-dessus des autres fenêtres, se déplace et se verrouille, et
se personnalise entièrement et **en direct** (7 apparences de lecteur,
couleurs dynamiques extraites de la pochette, effets désactivables).

**Statut : les 7 phases initiales du projet sont livrées, plus une passe de
retouches** — authentification, lecture + contrôles, overlay (position/
lock/click-through/raccourci global/masquage auto en pause), personnalisation
en direct, tests automatisés, et cette documentation. Voir
[docs/superpowers/specs/](docs/superpowers/specs/) pour la spec de
conception d'origine.

## Démarrage rapide

```bash
npm install
npm run dev
```

`npm run dev` lance l'application desktop réelle (`tauri dev`), pas un
serveur web autonome.

Pour connecter votre compte Spotify, vous devez d'abord créer votre propre
application sur le Spotify Developer Dashboard (aucun identifiant partagé
n'est embarqué dans Discify) — suivez
[docs/SPOTIFY_SETUP.md](docs/SPOTIFY_SETUP.md).

## Fonctionnalités

- **Authentification** — OAuth 2.0 Authorization Code + PKCE, serveur de
  callback local, refresh automatique des tokens, stockage sécurisé via le
  trousseau système (Windows Credential Manager / macOS Keychain / Secret
  Service Linux).
- **Lecture** — polling adaptatif (2s en lecture, 8s en pause, ralenti si
  le widget est masqué), refetch immédiat après chaque commande (pas
  d'attente du prochain poll), interpolation locale de la progression,
  gestion du rate limiting (429 + `Retry-After`) et backoff exponentiel sur
  erreur réseau.
- **Contrôles** — play/pause/suivant/précédent/volume/aléatoire/répétition/
  changement d'appareil, avec optimistic UI et retour arrière visible (une
  bannière d'erreur, pas un échec silencieux) si la commande échoue. Les
  limitations Spotify (compte non Premium, aucun appareil actif) sont
  affichées clairement plutôt que masquées.
- **Widget** — opaque par défaut avec opacité réglable, sans décoration,
  always-on-top, librement déplaçable, redimensionnable, verrouillable,
  click-through, masquage automatique en pause (délai réglable), raccourci
  global (`Ctrl+Alt+D`) et icône de zone de notification. Position et
  taille adaptées automatiquement à l'apparence choisie ; position
  persistée et restaurée par écran, avec repli automatique si l'écran
  utilisé n'existe plus.
- **Personnalisation en direct** — 7 apparences de lecteur (Compact, Boxy,
  Gallery, Minimal, macOS, Shell, Discord), 4 formes de pochette (carrée,
  canvas, vinyle, aucune), glow et flou d'arrière-plan, couleurs dynamiques
  extraites localement de la pochette (jamais envoyée à un service tiers)
  ou couleur d'accent au choix, thème clair/sombre — tout s'applique
  immédiatement, sans avoir à dupliquer quoi que ce soit au préalable.

## Structure

```
src-tauri/src/
  spotify/       auth (PKCE), client (API Spotify), models, playback (polling), rate_limit
  storage/       secure_tokens (keyring), settings (JSON versionné)
  window/        position (multi-écrans), widget (lock/click-through/resize/hide-on-pause)
  appearance.rs  validation + persistance des réglages d'apparence live
  palette.rs     extraction de couleurs depuis la pochette (côté Rust, pas de canvas webview)
  commands.rs    surface de commandes Tauri exposée au frontend
src/
  features/   auth, player, widget, appearance, devices — logique par domaine
  stores/     état réactif (Svelte 5 runes) : player, appearance, palette, window, auth
  types/      types TypeScript partagés
  widget/     fenêtre widget (point d'entrée index.html)
  settings/   fenêtre de paramètres (point d'entrée settings.html)
```

## Développement

```bash
npm install
npm run dev      # lance l'app en mode développement (tauri dev)
npm run check     # type-check Svelte/TS
npm test          # tests frontend (Vitest)
cd src-tauri && cargo test   # tests backend (Rust)
```

## Build

Voir [docs/BUILDING.md](docs/BUILDING.md) pour les instructions détaillées
par OS (Windows/macOS/Linux) et les limitations connues de chaque
plateforme (notamment click-through et always-on-top sous Wayland).

```bash
npm run build
```

## Tests

- **Automatisés** : `cargo test` (PKCE, parsing Spotify, rate limiting,
  migrations/corruption de `settings.json`, position multi-écrans,
  validation des réglages d'apparence) et `npm test` (interpolation de
  progression, contrôles optimistic UI, transitions d'état).
- **Manuels** : tout ce qui dépend réellement d'un compte Spotify ou
  d'interactions OS — voir [docs/MANUAL_TESTING.md](docs/MANUAL_TESTING.md).

## Sécurité

Aucun client secret Spotify dans le code (flow PKCE). Tokens jamais exposés
au frontend ni journalisés, jamais dans `localStorage`. Permissions Tauri
minimales par fenêtre (voir `src-tauri/capabilities/`). CSP stricte. Les
réglages d'apparence sont validés côté Rust (enums, couleurs hex, plages
numériques) avant persistance. Pas de plugin shell/fs — seulement `opener`
(liens externes) et `global-shortcut`.

## Licence

MIT
