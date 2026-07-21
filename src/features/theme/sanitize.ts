import type { Preset, ThemeConfig } from "../../types/theme";
import { PRESET_SCHEMA_VERSION } from "../../types/theme";
import { defaultTheme } from "./defaultTheme";

const HEX_COLOR = /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/;
const ALLOWED_FONTS = [
  "system-ui, sans-serif",
  "Georgia, 'Times New Roman', serif",
  "'Courier New', monospace",
  "'Segoe UI', sans-serif",
];

function num(value: unknown, fallback: number, min: number, max: number): number {
  return typeof value === "number" && Number.isFinite(value)
    ? Math.min(max, Math.max(min, value))
    : fallback;
}

function bool(value: unknown, fallback: boolean): boolean {
  return typeof value === "boolean" ? value : fallback;
}

function color(value: unknown, fallback: string): string {
  return typeof value === "string" && HEX_COLOR.test(value) ? value : fallback;
}

function enumVal<T extends string>(value: unknown, allowed: readonly T[], fallback: T): T {
  return typeof value === "string" && (allowed as readonly string[]).includes(value)
    ? (value as T)
    : fallback;
}

function font(value: unknown, fallback: string): string {
  return typeof value === "string" && ALLOWED_FONTS.includes(value) ? value : fallback;
}

/**
 * Rebuilds a ThemeConfig field by field from untrusted input rather than
 * spreading it over the defaults — a blind `{...defaults, ...raw}` would let
 * unbounded numbers, arbitrary strings, or extra keys straight through into
 * CSS custom property values.
 */
export function sanitizeTheme(raw: unknown): ThemeConfig {
  const src = (typeof raw === "object" && raw !== null ? raw : {}) as Record<string, any>;
  const colors = src.colors ?? {};
  const layout = src.layout ?? {};
  const surface = src.surface ?? {};
  const typography = src.typography ?? {};
  const effects = src.effects ?? {};
  const visibility = src.visibility ?? {};

  return {
    colors: {
      background: color(colors.background, defaultTheme.colors.background),
      textPrimary: color(colors.textPrimary, defaultTheme.colors.textPrimary),
      textSecondary: color(colors.textSecondary, defaultTheme.colors.textSecondary),
      accent: color(colors.accent, defaultTheme.colors.accent),
      dynamicColors: bool(colors.dynamicColors, defaultTheme.colors.dynamicColors),
    },
    layout: {
      shape: enumVal(layout.shape, ["square", "rounded", "pill", "card"], defaultTheme.layout.shape),
      orientation: enumVal(layout.orientation, ["horizontal", "vertical"], defaultTheme.layout.orientation),
      artPosition: enumVal(layout.artPosition, ["left", "right", "top"], defaultTheme.layout.artPosition),
      artSize: num(layout.artSize, defaultTheme.layout.artSize, 16, 400),
      borderRadius: num(layout.borderRadius, defaultTheme.layout.borderRadius, 0, 100),
      scale: num(layout.scale, defaultTheme.layout.scale, 0.5, 2),
    },
    surface: {
      opacity: num(surface.opacity, defaultTheme.surface.opacity, 0, 1),
      blur: num(surface.blur, defaultTheme.surface.blur, 0, 40),
      saturation: num(surface.saturation, defaultTheme.surface.saturation, 0, 200),
      contrast: num(surface.contrast, defaultTheme.surface.contrast, 0, 200),
      shadow: bool(surface.shadow, defaultTheme.surface.shadow),
      borderWidth: num(surface.borderWidth, defaultTheme.surface.borderWidth, 0, 10),
      borderColor: color(surface.borderColor, defaultTheme.surface.borderColor),
      glow: bool(surface.glow, defaultTheme.surface.glow),
      gradient: bool(surface.gradient, defaultTheme.surface.gradient),
    },
    typography: {
      fontFamily: font(typography.fontFamily, defaultTheme.typography.fontFamily),
      titleSize: num(typography.titleSize, defaultTheme.typography.titleSize, 0.5, 2.5),
      artistSize: num(typography.artistSize, defaultTheme.typography.artistSize, 0.4, 2),
      spacing: num(typography.spacing, defaultTheme.typography.spacing, 0, 24),
    },
    effects: {
      animationSpeed: num(effects.animationSpeed, defaultTheme.effects.animationSpeed, 0.25, 3),
      intensity: num(effects.intensity, defaultTheme.effects.intensity, 0, 1),
      pulseOnPlay: bool(effects.pulseOnPlay, defaultTheme.effects.pulseOnPlay),
      vinylMode: bool(effects.vinylMode, defaultTheme.effects.vinylMode),
      marquee: bool(effects.marquee, defaultTheme.effects.marquee),
      albumGlow: bool(effects.albumGlow, defaultTheme.effects.albumGlow),
      progressGlow: bool(effects.progressGlow, defaultTheme.effects.progressGlow),
    },
    visibility: {
      albumArt: bool(visibility.albumArt, defaultTheme.visibility.albumArt),
      title: bool(visibility.title, defaultTheme.visibility.title),
      artist: bool(visibility.artist, defaultTheme.visibility.artist),
      album: bool(visibility.album, defaultTheme.visibility.album),
      progressBar: bool(visibility.progressBar, defaultTheme.visibility.progressBar),
      times: bool(visibility.times, defaultTheme.visibility.times),
      controls: bool(visibility.controls, defaultTheme.visibility.controls),
      shuffle: bool(visibility.shuffle, defaultTheme.visibility.shuffle),
      repeat: bool(visibility.repeat, defaultTheme.visibility.repeat),
      volume: bool(visibility.volume, defaultTheme.visibility.volume),
      device: bool(visibility.device, defaultTheme.visibility.device),
    },
  };
}

const ID_PATTERN = /^[a-z0-9-]{1,64}$/;

export function sanitizePreset(raw: unknown, fallbackId: string): Preset {
  const src = (typeof raw === "object" && raw !== null ? raw : {}) as Record<string, any>;
  const id = typeof src.id === "string" && ID_PATTERN.test(src.id) ? src.id : fallbackId;
  const name = typeof src.name === "string" && src.name.trim().length > 0
    ? src.name.trim().slice(0, 80)
    : "Preset importé";
  const description = typeof src.description === "string" ? src.description.slice(0, 200) : undefined;

  return {
    id,
    name,
    schemaVersion: PRESET_SCHEMA_VERSION,
    description,
    theme: sanitizeTheme(src.theme),
  };
}
