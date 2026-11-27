<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/lockup-on-dark.svg">
  <img src="assets/brand/lockup-on-light.svg" alt="Discify" width="320">
</picture>

### Your music, right on your desktop.

A floating player for Windows that shows what you are listening to,<br>
in whatever style you like.

**No account to connect. No key to create. Launch it and it plays along.**

<br>

<img src="docs/images/compact.png" alt="Compact preset" width="360">

</div>

---

## Works with your player

**Spotify · Deezer · Apple Music · YouTube Music** (desktop apps).

Discify reads what Windows already knows: title, artist, cover and progress. If
several players are running at once, you choose which one wins.

## Ten styles, one favourite

<table>
  <tr>
    <td align="center"><img src="docs/images/gallery.png" alt="Gallery preset" width="240"><br><b>Gallery</b><br>The cover, big.</td>
    <td align="center"><img src="docs/images/boxy.png" alt="Boxy preset" width="340"><br><b>Boxy</b><br>Crisp blocks in the colors of the album.<br><br><img src="docs/images/macos.png" alt="macOS preset" width="340"><br><b>macOS</b><br>Clean and bright.</td>
  </tr>
  <tr>
    <td align="center"><img src="docs/images/discord.png" alt="Status preset" width="360"><br><b>Status</b><br>Your listening, as a status card.</td>
    <td align="center"><img src="docs/images/shell.png" alt="Shell preset" width="360"><br><b>Shell</b><br>For terminal lovers.</td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="docs/images/minimal.png" alt="Minimal preset" width="300"><br><b>Minimal</b><br>The essentials, nothing else.</td>
  </tr>
</table>

### The hardware collection

Three objects for your screen, in **aluminium** or **graphite**.

<table>
  <tr>
    <td align="center"><img src="docs/images/turntable.png" alt="Turntable preset" width="380"><br><b>Turntable</b><br>The record spins and the arm follows the track.</td>
    <td align="center"><img src="docs/images/cassette.png" alt="Cassette preset" width="380"><br><b>Cassette</b><br>The reels turn and the needles follow the sound.</td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="docs/images/ticket.png" alt="Ticket preset" width="420"><br><b>Ticket</b><br>Every track is a concert ticket.</td>
  </tr>
</table>

## Funky Mode

<div align="center">
<img src="docs/images/funky.png" alt="Funky Mode with lasers and spotlights" width="720">
</div>

The edges of your screens light up and **react to the actual sound** of your
player. Neon or LED, cover colors, lasers, spotlights, strobe, tempo indicator:
turn the party up as far as you like.

> ⚠️ Funky Mode produces light effects and flashes. It is not advised if you are
> photosensitive.

## Make it yours, live

<div align="center">
<img src="docs/images/settings.png" alt="Settings window" width="640">
</div>

- **Dynamic colors** taken from the cover, computed on your PC.
- Square, canvas or **spinning vinyl** cover; glow and blurred background.
- Dark or light theme, accent color, opacity, size.
- A waveform driven by **the actual sound** of your player.

## Out of the way when you need it

- Always on top, movable anywhere, **lockable**.
- **Click-through**: your clicks go right through it.
- Hides itself when paused and comes back with the music.
- Starts with Windows if you want it to.
- **Updates itself** quietly from GitHub Releases; you choose when to restart.
- Light: around ten megabytes of memory.

| Shortcut | Action |
| --- | --- |
| `Ctrl` + `Alt` + `D` | Show / hide the widget |
| `Ctrl` + `Alt` + `F` | Turn Funky Mode on / off |

Everything else lives in the notification area icon.

## Your data stays with you

No account, no server of ours, no telemetry. Sound is analysed in memory for the
animations: it is never recorded or sent. The only network access is the update
check against GitHub; you can turn the automatic one off in **Settings > System**.

## License

Discify is free software released under the [GNU GPL v3](LICENSE.md)
(`GPL-3.0-only`). The bundled fonts remain under their own
[SIL OFL](assets/fonts) license.

Curious? All the details are in the
[technical documentation](docs/TECHNICAL.md).

<div align="center">
<sub>Made with ❤️ and AI, fully brainstormed by a human</sub>
</div>

---

## Install

Download `Discify-setup.exe` from the
[latest release](https://github.com/Seoloon/discify/releases/latest) and run it.
It installs for your user only, with no administrator rights.

## Build it yourself

You need Windows 10 (version 2004 or later) or Windows 11,
[Rust](https://rustup.rs/) and the Visual Studio *Build Tools* ("Desktop
development with C++" workload).

```powershell
git clone https://github.com/Seoloon/discify.git
cd discify
cargo run --release      # build and run
cargo build --release    # produce target\release\discify.exe
```
