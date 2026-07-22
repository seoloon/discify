export type PlayerLayoutId = "compact" | "boxy" | "gallery" | "minimal" | "macos" | "shell" | "discord";
export type CoverShape = "square" | "canvas" | "vinyl" | "none";
export type ThemeMode = "dark" | "light";

/** Live, global appearance settings — mirrors src-tauri/src/storage/settings.rs AppearanceSettings. */
export interface AppearanceSettings {
  player_layout: PlayerLayoutId;
  cover_shape: CoverShape;
  cover_glow: boolean;
  cover_blur: boolean;
  magic_colors: boolean;
  /** Only meaningful while magic_colors is on — see applyAppearance.ts. */
  dynamic_background: boolean;
  theme_mode: ThemeMode;
  tint_color: string;
  opacity: number;
}
