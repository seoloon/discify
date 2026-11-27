# Technical documentation

Discify is a native Windows application: Rust + [Slint](https://slint.dev/)
(software renderer). No webview and no account; the only network access is the
update check.

## Architecture

```
src/
  media/          Windows media session (SMTC): track, cover, progress
  audio/          WASAPI loopback of the player process, FFT, bass onsets
  app.rs          connects playback, audio and UI
  widget_window   visibility, dragging, lock, click-through, size, position
  settings*       settings.json and the settings window
  update*.rs      self-update from GitHub Releases and its restart prompt
  funky.rs        Funky Mode overlays (one per monitor)
  layouts.rs      the 10 presets and their geometry
  palette.rs      colors extracted from the cover
  tray, hotkeys, autostart, win32
ui/               Slint UI (presets in ui/layouts)
docs/design/      visual reference mock-ups (in French)
```

- **Allowed sources**: SMTC sessions whose AUMID contains `spotify`, `deezer`,
  `applemusic` or `youtubemusic`. Others are ignored.
- **Audio**: *process loopback* limited to the process tree of the player on
  display (hence the Windows 10 2004 minimum). Capture only runs when the visible
  widget needs it or Funky Mode is on. Without capture, Funky Mode follows a
  simulated tempo.

## Settings

`%APPDATA%\com.seoloon.discify\settings.json`, written atomically. Files from the
former (Tauri) version load unchanged. An unreadable file is renamed
`settings.json.invalid` and defaults are used.

Launch with Windows uses the registry value
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Discify`.

## Updates

At startup (unless **Auto-check on startup** is off), or from **Settings >
System**, Discify:

1. asks `api.github.com` for the latest release of `seoloon/discify`;
2. stops there unless its tag `vX.Y.Z` is newer than the running version
   (drafts and pre-releases are not "latest" and are never installed);
3. downloads the `discify.exe` asset from that repository and checks it against
   the SHA-256 digest GitHub publishes for it;
4. renames the running executable to `discify.exe.old` and puts the new one in
   its place;
5. asks whether to **Restart now** or wait for the **Next launch** (Settings >
   System keeps a **Restart now** button). The new version deletes the old file.

The checksum protects against a corrupted download, not against a compromised
GitHub account: releases are not signed. The folder holding `discify.exe` must be
writable by the user.

### Publishing a release

Bump `version` in `Cargo.toml` and the version numbers in `assets/discify.rc`,
commit and push, then:

```powershell
cargo test
.\installer\build.ps1
gh release create v0.4.0 target\release\Discify-setup.exe target\release\discify.exe --title v0.4.0 --generate-notes
```

The tag must match the Cargo version. `Discify-setup.exe` is for first
installs; `discify.exe` (that exact name) is what installed copies update from.

## Installer

`installer\discify.nsi` (NSIS 3) installs for the current user only, into
`%LOCALAPPDATA%\Discify`, so that updates need no administrator rights. It adds a
Start menu shortcut and an entry in Windows' installed apps, whose version the
app refreshes after updating itself. It installs over the former Tauri version.
Uninstalling keeps the settings in `%APPDATA%`.

Build both files with `.\installer\build.ps1`.

## Building

Requirements: Windows 10 2004+, a recent stable Rust (2024 edition), Visual Studio
*Build Tools* with "Desktop development with C++".

```powershell
cargo test
cargo test -- --ignored   # also checks the update download (needs the network)
cargo build --release
```

The result is a single file, `target\release\discify.exe`. The GPL v3 text and the
fonts' OFL licenses are embedded in it as resources.

`slint` and `slint-build` are pinned to `=1.19.1`: widget scaling relies on
internal details. Re-check resizing before any upgrade.

### Development tools

```powershell
discify --settings                       # open the settings window at launch
cargo run --example smtc_dump            # print the media sessions
cargo run --example design_shot -- <dir> <preset> <theme> [variant]
cargo run --example settings_shot -- <dir> <section>
cargo run --release --example funky_shot -- <dir> <state>
```

The last three produce screenshots to compare with the mock-ups
(`SLINT_SCALE_FACTOR=2` for the reference scale).

## Performance

Indicative figures from the development machine, Windows 11; percentages are of a
single core.

| Situation | Private memory | CPU |
| --- | --- | --- |
| Widget (app in normal use) | ~8.5 MB (private working set) | ~0 % when sampled |
| Cassette preset playing (rendering only) | ~6 MB | ~3 % |
| Hardware presets paused (rendering only) | ~6 MB | < 1 % |
| Funky Mode neon / LED | — | ~20 to 28 % |
| Funky Mode with lasers | ~30 MB | ~60 % |

Rendering is entirely in software: Funky Mode, lasers especially, costs far more
than the widget. No measured comparison with the former Tauri version exists.

## Known limitations

- The notification area icon picks its color at startup: a theme or DPI change
  needs a restart.
- The Windows "animations" setting is read again when the appearance is
  reapplied, not instantly.
- Time digits are not tabular.

## Antivirus

The executable is unsigned. It combines autostart, global shortcuts, audio
capture, self-update and transparent windows on every screen: a heuristic scan may
flag it by mistake. The real fix is signing the binary (Authenticode certificate,
Azure Trusted Signing, or SignPath.io for open source). Meanwhile, report the
false positive to the antivirus vendor.

## License

`GPL-3.0-only`, full text in [LICENSE.md](../LICENSE.md). Slint is used under its
GPL v3 license. The fonts in `assets/fonts` remain under SIL OFL 1.1; Rust
libraries keep their own licenses.
