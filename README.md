<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/lockup-on-dark.svg">
  <img src="assets/brand/lockup-on-light.svg" alt="Discify" width="320">
</picture>

### Votre musique, posée sur le bureau.

Un lecteur flottant pour Windows qui affiche ce que vous écoutez,<br>
avec le style que vous voulez.

**Aucun compte à connecter. Aucune clé à créer. Vous lancez, il joue.**

<br>

<img src="docs/images/compact.png" alt="Preset Compact" width="360">

</div>

---

## Il marche avec votre lecteur

**Spotify · Deezer · Apple Music · YouTube Music** (applications de bureau).

Discify écoute ce que Windows sait déjà : le titre, l'artiste, la pochette, la
progression. Si plusieurs lecteurs jouent en même temps, vous choisissez lequel
gagne.

## Dix styles, un seul coup de cœur

<table>
  <tr>
    <td align="center"><img src="docs/images/gallery.png" alt="Preset Gallery" width="240"><br><b>Gallery</b><br>La pochette en grand.</td>
    <td align="center"><img src="docs/images/boxy.png" alt="Preset Boxy" width="340"><br><b>Boxy</b><br>Des blocs nets, aux couleurs de l'album.<br><br><img src="docs/images/macos.png" alt="Preset macOS" width="340"><br><b>macOS</b><br>Sobre et lumineux.</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/images/discord.png" alt="Preset Statut" width="360"><br><b>Statut</b><br>Votre écoute, comme un statut.</td>
    <td align="center"><img src="docs/images/shell.png" alt="Preset Shell" width="360"><br><b>Shell</b><br>Pour les amoureux du terminal.</td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="docs/images/minimal.png" alt="Preset Minimal" width="300"><br><b>Minimal</b><br>L'essentiel, rien d'autre.</td>
  </tr>
</table>

### La collection matérielle

Trois objets à poser sur l'écran, en finition **aluminium** ou **graphite**.

<table>
  <tr>
    <td align="center"><img src="docs/images/turntable.png" alt="Preset Platine" width="380"><br><b>Platine</b><br>Le disque tourne, le bras avance avec le morceau.</td>
    <td align="center"><img src="docs/images/cassette.png" alt="Preset Cassette" width="380"><br><b>Cassette</b><br>Les bobines défilent, les aiguilles suivent le son.</td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="docs/images/ticket.png" alt="Preset Billet" width="420"><br><b>Billet</b><br>Chaque morceau est une place de concert.</td>
  </tr>
</table>

## Funky Mode

<div align="center">
<img src="docs/images/funky.png" alt="Funky Mode avec lasers et projecteurs" width="720">
</div>

Les bords de vos écrans s'illuminent et **réagissent au son réel** de votre
lecteur. Néon ou LED, couleurs de la pochette, lasers, projecteurs, stroboscope,
indicateur de tempo : dosez la fête comme vous l'entendez.

> ⚠️ Le Funky Mode produit des effets lumineux et des flashs. Il est déconseillé
> en cas de photosensibilité.

## À votre image, en direct

<div align="center">
<img src="docs/images/reglages.png" alt="Fenêtre de réglages" width="640">
</div>

- **Couleurs dynamiques** tirées de la pochette, calculées sur votre PC.
- Pochette carrée, canvas ou **vinyle qui tourne** ; lueur et fond flouté.
- Thème sombre ou clair, couleur d'accent, opacité, taille.
- Forme d'onde animée par **le son réel** de votre lecteur.

## Discret quand il faut

- Toujours au-dessus, déplaçable où vous voulez, **verrouillable**.
- **Click-through** : vos clics passent au travers.
- Se masque tout seul en pause, revient avec la musique.
- Démarre avec Windows si vous le souhaitez.
- Léger : une petite dizaine de mégaoctets de mémoire.

| Raccourci | Effet |
| --- | --- |
| `Ctrl` + `Alt` + `D` | Afficher / masquer le widget |
| `Ctrl` + `Alt` + `F` | Activer / couper le Funky Mode |

Tout le reste se trouve dans l'icône de la zone de notification.

## Vos données restent chez vous

Pas de compte, pas de serveur, pas de télémétrie. Le son est analysé en mémoire
pour les animations : il n'est ni enregistré, ni envoyé.

## Licence

Discify est un logiciel libre distribué sous licence
[GNU GPL v3](LICENSE.md) (`GPL-3.0-only`). Les polices incluses restent sous
leur propre licence [SIL OFL](assets/fonts).

Les curieux trouveront tous les détails dans la
[documentation technique](docs/TECHNICAL.md).

<div align="center">
<sub>Made with ❤️ and AI, fully brainstormed by a human</sub>
</div>

---

## Démarrer sur votre PC

Il faut Windows 10 (version 2004 ou plus récente) ou Windows 11,
[Rust](https://rustup.rs/) et les *Build Tools* Visual Studio (charge de travail
« Développement Desktop en C++ »).

```powershell
git clone https://github.com/Seoloon/discify.git
cd discify
cargo run --release      # compiler et lancer
cargo build --release    # produire target\release\discify.exe
```
