import type { Preset, ThemeConfig } from "../../types/theme";
import { PRESET_SCHEMA_VERSION } from "../../types/theme";
import { defaultTheme } from "./defaultTheme";

function theme(overrides: {
  colors?: Partial<ThemeConfig["colors"]>;
  layout?: Partial<ThemeConfig["layout"]>;
  surface?: Partial<ThemeConfig["surface"]>;
  typography?: Partial<ThemeConfig["typography"]>;
  effects?: Partial<ThemeConfig["effects"]>;
  visibility?: Partial<ThemeConfig["visibility"]>;
}): ThemeConfig {
  return {
    colors: { ...defaultTheme.colors, ...overrides.colors },
    layout: { ...defaultTheme.layout, ...overrides.layout },
    surface: { ...defaultTheme.surface, ...overrides.surface },
    typography: { ...defaultTheme.typography, ...overrides.typography },
    effects: { ...defaultTheme.effects, ...overrides.effects },
    visibility: { ...defaultTheme.visibility, ...overrides.visibility },
  };
}

export const BUILT_IN_PRESETS: Preset[] = [
  {
    id: "minimal",
    name: "Minimal",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Épuré, sans effets, discret.",
    builtin: true,
    theme: theme({}),
  },
  {
    id: "glassmorphism",
    name: "Glassmorphism",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Verre dépoli translucide avec flou d'arrière-plan.",
    builtin: true,
    theme: theme({
      colors: { background: "#ffffff", textPrimary: "#1a1a1a", textSecondary: "#4a4a4a" },
      layout: { shape: "card", borderRadius: 18 },
      surface: { opacity: 0.25, blur: 24, borderWidth: 1, borderColor: "#ffffff", shadow: true },
    }),
  },
  {
    id: "amoled",
    name: "AMOLED",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Noir pur, contraste maximal, économe sur écrans OLED.",
    builtin: true,
    theme: theme({
      colors: { background: "#000000", textPrimary: "#ffffff", textSecondary: "#888888", accent: "#1db954" },
      layout: { shape: "square", borderRadius: 4 },
      surface: { opacity: 1, blur: 0, shadow: false, borderWidth: 0 },
    }),
  },
  {
    id: "neon",
    name: "Neon",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Lueurs vives, pulsation en lecture.",
    builtin: true,
    theme: theme({
      colors: { background: "#0a0a12", textPrimary: "#f5f5f5", textSecondary: "#9d9dc9", accent: "#ff2ec4" },
      layout: { shape: "rounded", borderRadius: 14 },
      surface: { opacity: 0.85, borderWidth: 1, borderColor: "#ff2ec4", glow: true },
      effects: { pulseOnPlay: true, albumGlow: true, progressGlow: true, intensity: 0.9 },
    }),
  },
  {
    id: "compact",
    name: "Compact",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Très réduit, l'essentiel seulement.",
    builtin: true,
    theme: theme({
      layout: { artSize: 32, scale: 0.85, borderRadius: 8 },
      typography: { titleSize: 0.75, artistSize: 0.65, spacing: 2 },
      visibility: { shuffle: false, repeat: false, volume: false },
    }),
  },
  {
    id: "album-art-focus",
    name: "Album Art Focus",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "La pochette prend toute la place.",
    builtin: true,
    theme: theme({
      layout: { orientation: "vertical", artPosition: "top", artSize: 160, shape: "card", borderRadius: 16 },
      surface: { shadow: true },
      typography: { titleSize: 0.95, artistSize: 0.8 },
    }),
  },
  {
    id: "dynamic-gradient",
    name: "Dynamic Gradient",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Couleurs extraites de la pochette, dégradé animé.",
    builtin: true,
    theme: theme({
      colors: { dynamicColors: true },
      surface: { gradient: true, opacity: 0.9 },
      effects: { albumGlow: true, intensity: 0.7 },
    }),
  },
  {
    id: "retro",
    name: "Retro",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Tons chauds, esthétique vinyle.",
    builtin: true,
    theme: theme({
      colors: { background: "#2b1c12", textPrimary: "#f4e3c1", textSecondary: "#c9a876", accent: "#e08c3e" },
      layout: { shape: "card", borderRadius: 10 },
      surface: { borderWidth: 2, borderColor: "#e08c3e", opacity: 0.9 },
      typography: { fontFamily: "Georgia, 'Times New Roman', serif" },
      effects: { vinylMode: true },
    }),
  },
  {
    id: "soft-pastel",
    name: "Soft Pastel",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Doux, tons pastel, faible contraste.",
    builtin: true,
    theme: theme({
      colors: { background: "#f3e8f7", textPrimary: "#4a3b52", textSecondary: "#8d7a96", accent: "#c8a2d8" },
      layout: { shape: "pill", borderRadius: 30 },
      surface: { opacity: 0.9, shadow: true },
    }),
  },
  {
    id: "streamer-overlay",
    name: "Streamer Overlay",
    schemaVersion: PRESET_SCHEMA_VERSION,
    description: "Pensé pour la capture OBS : lisible, sans contrôles.",
    builtin: true,
    theme: theme({
      colors: { background: "#000000", textPrimary: "#ffffff", textSecondary: "#dddddd", accent: "#1db954" },
      layout: { borderRadius: 8, scale: 1.15 },
      surface: { opacity: 0.55, blur: 0, shadow: false },
      typography: { titleSize: 1, artistSize: 0.85 },
      effects: { progressGlow: true },
      visibility: { controls: false, shuffle: false, repeat: false, volume: false, device: false },
    }),
  },
];

export function findBuiltInPreset(id: string): Preset | undefined {
  return BUILT_IN_PRESETS.find((p) => p.id === id);
}
