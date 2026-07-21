# Build multiplateforme

## Prérequis communs

- [Rust stable](https://rustup.rs/) + Cargo
- [Node.js](https://nodejs.org/) 20+ et npm
- Les prérequis Tauri v2 pour votre OS : voir la
  [documentation officielle](https://v2.tauri.app/start/prerequisites/)
  (elle couvre les paquets système nécessaires par plateforme, plus à jour
  que ce qu'on pourrait figer ici).

```bash
npm install
```

## Windows

Prérequis spécifiques : Microsoft C++ Build Tools (via Visual Studio
Installer, workload "Desktop development with C++") et WebView2 (préinstallé
sur Windows 11 et la plupart des Windows 10 à jour).

```bash
npm run tauri build
```

Produit un `.msi` et un `.exe` (NSIS) dans
`src-tauri/target/release/bundle/`.

## macOS

Prérequis spécifiques : Xcode Command Line Tools (`xcode-select --install`).

```bash
npm run tauri build
```

Produit un `.app` et un `.dmg` dans `src-tauri/target/release/bundle/`.
Pour une distribution hors App Store, l'app devra être signée et notariée
(voir la [doc Tauri sur la signature macOS](https://v2.tauri.app/distribute/sign/macos/))
— non configuré par défaut dans ce projet.

## Linux

Prérequis spécifiques : `webkit2gtk`, `libayatana-appindicator3` (pour le
tray), et les paquets de build standard (`build-essential` ou équivalent).
Noms de paquets exacts selon la distribution — voir les prérequis Tauri
officiels.

```bash
npm run tauri build
```

Produit un `.deb`, `.rpm` et/ou `.AppImage` selon la configuration de
`bundle.targets` (actuellement `"all"`).

## Limitations par OS

Ces limitations viennent des capacités réelles de chaque plateforme, pas
d'un manque d'implémentation — le widget ne prétend jamais qu'une
fonctionnalité marche si l'OS ne le permet pas.

### Windows

Support complet : transparence, fenêtre sans décoration, always-on-top,
click-through, tray, raccourci global. C'est la plateforme la plus testée
pendant le développement de ce projet.

### macOS

Support complet attendu pour transparence, always-on-top et click-through
(APIs Tauri équivalentes à Windows), mais non testé en conditions réelles
pendant le développement — à valider avant publication.

### Linux

- **X11** : devrait se comporter comme Windows/macOS pour le positionnement
  et l'always-on-top.
- **Wayland** : le protocole ne garantit ni le positionnement programmatique
  de fenêtre, ni un vrai always-on-top — certains compositeurs (GNOME
  Wayland en particulier) sont restrictifs et peuvent ignorer ces demandes
  silencieusement. Le click-through (`set_ignore_cursor_events`) dépend
  aussi du compositeur. Si le widget ne reste pas au-dessus des fenêtres ou
  ne se repositionne pas correctement sous Wayland, c'est une limitation de
  la plateforme, pas un bug de l'app — essayez une session X11 si votre
  distribution le permet.
- Le tray nécessite `libayatana-appindicator3` (ou équivalent) installé et
  un environnement de bureau qui supporte les icônes de zone de
  notification (pas garanti sur tous les compositeurs Wayland minimalistes).

## Checklist avant publication

- [ ] `cargo test` (backend) et `npm test` (frontend) passent.
- [ ] `cargo build --release` compile sans warning.
- [ ] `npm run check` (svelte-check) ne remonte aucune erreur.
- [ ] `npm audit` et, idéalement, `cargo audit` (à installer séparément :
      `cargo install cargo-audit`) ne remontent pas de vulnérabilité connue
      non traitée.
- [ ] La checklist de [MANUAL_TESTING.md](MANUAL_TESTING.md) a été passée
      sur au moins un compte Spotify Premium et un compte gratuit.
- [ ] Testé sur au moins Windows ; idéalement aussi macOS et une session
      X11 et Wayland sous Linux, en notant les limitations rencontrées.
- [ ] Le `identifier` dans `tauri.conf.json` correspond à votre propre
      domaine si vous republiez ce projet sous votre nom.
- [ ] Aucun token, client ID de test ou chemin local ne traîne dans les
      fichiers commités (`git grep -i "client_id\|access_token"` sur les
      fichiers suivis, en excluant le code source).
- [ ] Les icônes dans `src-tauri/icons/` sont les vôtres si vous republiez
      ce projet (celles du template `create-tauri-app` sont utilisées par
      défaut).
