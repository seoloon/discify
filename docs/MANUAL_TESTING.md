# Manual tests

`cargo test` covers the pure logic (settings, source selection, audio analysis,
geometry, Funky Mode, update checks). What follows depends on a real player,
monitors and Windows: check it by hand before a release.

## Playback

- [ ] Nothing playing: "Nothing playing".
- [ ] Spotify, Deezer, Apple Music, YouTube Music: title, artist, cover, smooth
      progress.
- [ ] Pause, resume, seek, track change.
- [ ] Close and reopen the player while playing: no crash, the waveform falls flat
      and comes back.
- [ ] A player that is not allowed (browser, VLC) is ignored.
- [ ] Two players: "Last started" then "List order", with no cover or waveform left
      over from the other one.
- [ ] Disabling a source in the Sources tab takes effect at once.

## Appearance

- [ ] All 10 presets in dark, light and dynamic colors.
- [ ] Turntable, Cassette, Ticket in aluminium and graphite; record, arm, reels,
      needles, "PAUSED" stamp, stub on track change.
- [ ] Square, canvas, vinyl, no cover; glow; blurred background.
- [ ] Missing or tiny cover: the accent color takes over.
- [ ] Windows animations off: hardware presets stay still.
- [ ] The waveform follows the player's sound, not other applications.

## Window

- [ ] Dragging, lock, click-through.
- [ ] Corner resizing, "Original size".
- [ ] Hide when paused with its delay, back on resume.
- [ ] Quit and relaunch: same position, size and settings.
- [ ] Unplug the widget's monitor: it returns to a visible one.
- [ ] Several monitors with different scaling (DPI).
- [ ] Every notification area menu entry.
- [ ] `Ctrl+Alt+D` and `Ctrl+Alt+F`.
- [ ] Launch with Windows on, then off.
- [ ] "Reload widget".

## Updates

- [ ] No newer release: "You're up to date."
- [ ] Offline: "Update failed: ..." and the app keeps working.
- [ ] Publish a newer release: "Check for updates" installs it and the restart
      prompt appears.
- [ ] "Restart now": one tray icon, shortcuts work, the System tab shows the new
      version, `discify.exe.old` is gone.
- [ ] "Next launch": nothing restarts; the System tab offers "Restart now"; the
      next launch runs the new version.
- [ ] Auto-check on: download and install happen silently at startup, then the
      prompt appears. Off: nothing is fetched.
- [ ] Launch with Windows still works after an update.

## Installer

- [ ] Fresh install: no UAC prompt, Start menu shortcut, "Launch Discify" works.
- [ ] Install over a running copy, and over the former Tauri version.
- [ ] Windows Settings > Apps shows Discify with the right version, also after a
      self-update.
- [ ] Uninstall (app running, with Launch with Windows on): files, shortcut and
      startup entry gone, settings kept.

## Funky Mode

- [ ] Neon and LED; cover, random and solid colors.
- [ ] Intensity, speed, 4th beat accent, strobe, lasers, tempo indicator.
- [ ] Reacts to real music; calms down on pause and in silence.
- [ ] Clicks pass through the overlays; one overlay per monitor.
- [ ] Windows animations off: no motion, no flash.

## Resources

- [ ] Memory and CPU paused, playing, then in Funky Mode (Task Manager); compare
      with [TECHNICAL.md](TECHNICAL.md#performance).
