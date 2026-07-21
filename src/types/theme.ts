export interface ThemeColors {
  background: string;
  textPrimary: string;
  textSecondary: string;
  accent: string;
  /** Use the extracted album-art palette instead of the fixed colors above. */
  dynamicColors: boolean;
}

export type ThemeShape = "square" | "rounded" | "pill" | "card";
export type ThemeOrientation = "horizontal" | "vertical";
export type ArtPosition = "left" | "right" | "top";

export interface ThemeLayout {
  shape: ThemeShape;
  orientation: ThemeOrientation;
  artPosition: ArtPosition;
  artSize: number;
  borderRadius: number;
  scale: number;
}

export interface ThemeSurface {
  opacity: number;
  blur: number;
  saturation: number;
  contrast: number;
  shadow: boolean;
  borderWidth: number;
  borderColor: string;
  glow: boolean;
  gradient: boolean;
}

export interface ThemeTypography {
  fontFamily: string;
  titleSize: number;
  artistSize: number;
  spacing: number;
}

export interface ThemeEffects {
  animationSpeed: number;
  intensity: number;
  pulseOnPlay: boolean;
  vinylMode: boolean;
  marquee: boolean;
  albumGlow: boolean;
  progressGlow: boolean;
}

export interface ThemeVisibility {
  albumArt: boolean;
  title: boolean;
  artist: boolean;
  album: boolean;
  progressBar: boolean;
  times: boolean;
  controls: boolean;
  shuffle: boolean;
  repeat: boolean;
  volume: boolean;
  device: boolean;
}

export interface ThemeConfig {
  colors: ThemeColors;
  layout: ThemeLayout;
  surface: ThemeSurface;
  typography: ThemeTypography;
  effects: ThemeEffects;
  visibility: ThemeVisibility;
}

export interface Preset {
  id: string;
  name: string;
  schemaVersion: number;
  description?: string;
  theme: ThemeConfig;
  builtin?: boolean;
}

export const PRESET_SCHEMA_VERSION = 1;
