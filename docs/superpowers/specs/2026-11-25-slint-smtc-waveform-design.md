# Discify : migration Slint + SMTC + vraie waveform

## Intent
Discify est lourd (Tauri + Svelte) et dépend de l'API Spotify (latence, login, rate limit). On passe à Slint (UI native, RAM minimale), à la session média Windows (SMTC, réactif) et à une waveform réelle calculée sur l'audio.

## Goals
- Parité visuelle et fonctionnelle : 7 layouts, 4 formes de pochette, glow, flou, couleurs dynamiques, Funky Mode (sliders, strobe, beat-4), fenêtre de réglages, position/lock/click-through/raccourci global/tray/auto-hide en pause/autostart.
- Source de lecture : SMTC filtré sur Spotify, Deezer, Apple Music, YouTube Music (app).
- Waveform réelle : capture WASAPI par processus (process loopback) de l'appli détectée.

## Non-goals
- Nouveaux designs (Claude Design, plus tard).
- macOS/Linux (SMTC et WASAPI sont Windows-only).

## Retiré (décidé)
Volume, sélecteur d'appareil, login OAuth, Client ID, Premium, keyring, reqwest/tiny_http.

## Anti-goals
Régression visuelle d'un layout ; RAM idle supérieure à l'ancienne version.

## Approche (choisie : A)
Branche `slint`, réécriture par phases, Tauri/Svelte supprimés au fur et à mesure :
1. Backend SMTC (métadonnées, pochette, position, contrôles, filtre AppUserModelId).
2. Fenêtre Slint, layout Compact : transparence, always-on-top, drag, lock, click-through, tray, raccourci.
3. 6 autres layouts, formes de pochette, glow, flou (précalculé en Rust).
4. Réglages, Funky Mode, persistance (settings.json existant conservé).
5. Waveform réelle (process loopback + FFT ~60 Hz).
Rejetées : B (projet dupliqué), C (état réécrit deux fois).

## Calls du builder
Renderer Slint (Skia vs software) choisi par mesure de RAM ; crate `windows` pour SMTC/WASAPI ; palette.rs, storage/settings, window/position réutilisés.
