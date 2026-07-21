# Discify — Spotify Desktop Widget — Design

Date: 2026-07-21
Status: Approved (spec provided in full by user; see "Origin" below)

## Origin

The user supplied a complete, highly detailed French-language product/technical
spec for a Tauri v2 + Rust + Spotify desktop widget, including explicit
instructions to make reasonable decisions without asking non-blocking
questions. This document restates that spec in structured form, resolves the
technical decisions it left open, and records the platform/API constraints
that shape the implementation. It is the spec of record for planning
purposes; the original user prompt remains the authoritative feature list.

## Product summary

A floating, always-on-top, movable, themeable Spotify "now playing" widget
desktop app, plus a settings window and a system tray icon. Two windows:
`widget` (transparent, undecorated, draggable, lockable, optionally
click-through) and `settings` (preset/theme editor, account, performance,
import/export). Real Spotify account connection via OAuth 2.0 Authorization
Code + PKCE, no client secret embedded. Adaptive polling of playback state
with local progress interpolation between polls. Theming engine (CSS
variables + versioned JSON presets), dynamic color extraction from album art,
GPU-friendly decorative animations. Windows/macOS/Linux via Tauri v2, with
documented per-OS limitations.

## Key technical constraints (ground truth, not assumptions)

- **No realtime push API.** Spotify exposes no public WebSocket/SSE for
  playback state. `GET /v1/me/player` and `/v1/me/player/currently-playing`
  must be polled. Rate limiting is an undocumented rolling window; on `429`
  the `Retry-After` header (seconds) must be honored exactly, plus
  exponential backoff on network errors.
- **Premium gating.** `PUT/POST /v1/me/player/{play,pause,next,previous,
  seek,volume,shuffle,repeat,transfer}` (loosely — actual verbs/paths per
  current Spotify docs) require Premium + an active device. Free accounts or
  no active device yield `403`/`404`. This is not bypassable and must be
  surfaced in the UI, not hidden or faked.
- **Redirect URI.** Spotify's app dashboard validation currently accepts only
  `https://` or loopback `http://127.0.0.1:<port>/...` redirect URIs —
  custom URI schemes (`discify://callback`) are not reliably accepted. The
  desktop OAuth flow therefore binds a short-lived local HTTP listener on
  `127.0.0.1` (ephemeral or fixed port) to receive the authorization code,
  rather than a custom protocol handler.
- **No raw audio signal.** No spectrum/beat data is available from the public
  API. Any "reactive" visual effect is procedural, driven only by play/pause
  state, progress, duration, track-change events, and album-art color
  extraction — and must be labeled as such, never presented as true audio
  analysis.
- **Linux/Wayland risk.** Programmatic window positioning and true
  always-on-top are not guaranteed by the Wayland protocol and depend on the
  compositor (e.g. GNOME Wayland is notably restrictive); X11 is the
  reliable target on Linux. click-through (`set_ignore_cursor_events`) support
  is also compositor-dependent on Linux. This will be documented as a known
  limitation, not silently assumed to work.
- **Windows/macOS** have full Tauri v2 support for transparency, decorations
  off, always-on-top, click-through, tray, and global shortcuts.

## Framework decision

**Svelte + Vite + TypeScript** (no SvelteKit — plain SPA is sufficient for a
two-window desktop app with no routing needs beyond two entry points).
Chosen over React because the prompt's own criterion is "lightest
maintainable option," and a widget that continuously re-renders an
interpolated progress value benefits from Svelte's compiled, targeted DOM
updates over React's VDOM diffing — smaller bundle, lower idle CPU, faster
startup.

## Architecture

### Backend (Rust / `src-tauri/src/`)
- `spotify/auth.rs` — PKCE flow, loopback listener, token exchange/refresh
- `spotify/client.rs` — HTTP client, request building
- `spotify/models.rs` — typed Spotify API response models
- `spotify/playback.rs` — playback state polling orchestration, adaptive interval
- `spotify/rate_limit.rs` — 429/Retry-After handling, backoff
- `storage/secure_tokens.rs` — `keyring` crate wrapper (Credential Manager / Keychain / Secret Service)
- `storage/settings.rs` — versioned settings persistence + migrations
- `window/widget.rs` — widget window lifecycle, always-on-top, click-through, lock
- `window/position.rs` — per-monitor position persistence + restoration
- `tray.rs` — tray icon + menu
- `commands.rs` — typed `#[tauri::command]` surface exposed to frontend
- `errors.rs` — unified error type

### Frontend (`src/`)
- `features/auth`, `features/player`, `features/widget`, `features/settings`,
  `features/presets`, `features/devices`
- `components/`, `stores/` (separate Spotify-remote-state store vs.
  UI/preferences store), `services/` (Tauri command wrappers, no direct
  fetch to Spotify from the frontend), `styles/` (CSS variables/theme
  engine), `types/`

No tokens or secrets ever cross into the frontend; the frontend only calls
typed Tauri commands and receives already-sanitized playback/UI data.

## Phasing

Implementation proceeds in the phases the user specified (skeleton → auth →
player/polling → widget → theming/presets → stabilization/tests/docs), each
validated before moving to the next, per the user's own acceptance-checkpoint
process. This spec covers the full scope; each phase gets its own
implementation-plan pass rather than one monolithic plan, given the size.

## Acceptance criteria

As enumerated by the user in section 20 of the original prompt: real Spotify
login, tokens never exposed to frontend/logs, accurate now-playing display
with smooth resyncing interpolation, working controls where Premium/device
allow, widget stays on top / draggable / lockable / position-restoring,
live-applied presets, disableable effects, no crashes on network/API errors,
and a README sufficient for another developer to build and run the project.
