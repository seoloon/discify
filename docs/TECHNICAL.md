# Documentation technique

Discify est une application Windows native : Rust + [Slint](https://slint.dev/)
(rendu logiciel). Aucune webview, aucun compte, aucun accès réseau.

## Architecture

```
src/
  media/          session média Windows (SMTC) : morceau, pochette, progression
  audio/          loopback WASAPI du processus lecteur, FFT, attaques de basse
  app.rs          relie lecture, audio et interface
  widget_window   visibilité, déplacement, verrou, click-through, taille, position
  settings*       settings.json et fenêtre de réglages
  funky.rs        overlays Funky Mode (un par écran)
  layouts.rs      les 10 presets et leur géométrie
  palette.rs      couleurs extraites de la pochette
  tray, hotkeys, autostart, win32
ui/               interface Slint (presets dans ui/layouts)
docs/design/      référence visuelle des maquettes
```

- **Sources autorisées** : sessions SMTC dont l'AUMID contient `spotify`,
  `deezer`, `applemusic` ou `youtubemusic`. Les autres sont ignorées.
- **Audio** : *process loopback* limité à l'arbre de processus du lecteur affiché
  (d'où Windows 10 2004 minimum). La capture ne tourne que si le widget visible
  en a besoin ou si le Funky Mode est actif. Sans capture, le Funky Mode se cale
  sur un tempo simulé.

## Réglages

`%APPDATA%\com.seoloon.discify\settings.json`, écrit de façon atomique. Les
fichiers de l'ancienne version (Tauri) se chargent tels quels. Un fichier
illisible est renommé `settings.json.invalid` et les valeurs par défaut sont
utilisées.

Le lancement avec Windows passe par la clé
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Discify`.

## Compiler

Prérequis : Windows 10 2004+, Rust stable récent (édition 2024), *Build Tools*
Visual Studio avec « Développement Desktop en C++ ».

```powershell
cargo test
cargo build --release
```

Le résultat est un seul fichier, `target\release\discify.exe`. Les textes de la
GPL v3 et des licences OFL des polices y sont embarqués comme ressources.

`slint` et `slint-build` sont épinglés en `=1.19.1` : la mise à l'échelle du
widget s'appuie sur des détails internes. Revérifier le redimensionnement avant
toute montée de version.

### Outils de développement

```powershell
discify --settings                       # ouvre les réglages au lancement
cargo run --example smtc_dump            # affiche les sessions média
cargo run --example design_shot -- <dossier> <preset> <thème> [variante]
cargo run --example settings_shot -- <dossier> <section>
cargo run --release --example funky_shot -- <dossier> <état>
```

Les trois derniers produisent des captures à comparer aux maquettes
(`SLINT_SCALE_FACTOR=2` pour l'échelle des références).

## Performances

Mesures indicatives sur la machine de développement, Windows 11, une valeur en
pourcentage = part d'un seul cœur.

| Situation | Mémoire privée | CPU |
| --- | --- | --- |
| Widget (application en cours d'usage) | ~8,5 Mo (working set privé) | ~0 % au moment du relevé |
| Preset Cassette en lecture (rendu seul) | ~6 Mo | ~3 % |
| Presets matériels en pause (rendu seul) | ~6 Mo | < 1 % |
| Funky Mode néon / LED | — | ~20 à 28 % |
| Funky Mode avec lasers | ~30 Mo | ~60 % |

Le rendu est entièrement logiciel : le Funky Mode, surtout avec les lasers,
coûte nettement plus que le widget. Aucune comparaison chiffrée avec l'ancienne
version Tauri n'a été mesurée.

## Limites connues

- L'icône de zone de notification choisit sa couleur au démarrage : un
  changement de thème ou de DPI demande de relancer.
- Le réglage Windows « animations » est relu quand l'apparence est réappliquée,
  pas instantanément.
- Les chiffres du temps ne sont pas tabulaires.

## Antivirus

L'exécutable n'est pas signé. Il combine démarrage automatique, raccourcis
globaux, capture audio et fenêtres transparentes sur chaque écran : une analyse
heuristique peut le signaler à tort. La vraie solution est la signature du
binaire (certificat Authenticode, Azure Trusted Signing ou SignPath.io pour
l'open source). En attendant, signaler le faux positif à l'éditeur de
l'antivirus.

## Licence

`GPL-3.0-only`, texte dans [LICENSE.md](../LICENSE.md). Slint est utilisé sous
sa licence GPL v3. Les polices de `assets/fonts` restent sous SIL OFL 1.1 ; les
bibliothèques Rust gardent leurs licences respectives.
