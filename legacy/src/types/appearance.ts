export type PlayerLayoutId = "compact" | "boxy" | "gallery" | "minimal" | "macos" | "shell" | "discord";
export type CoverShape = "square" | "canvas" | "vinyl" | "none";
export type ThemeMode = "dark" | "light";
export type FunkyColorSource = "cover" | "random" | "solid";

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
  funky_mode: boolean;
  funky_mode_color_source: FunkyColorSource;
  /** Only meaningful while funky_mode_color_source is "solid". */
  funky_mode_custom_color: string;
  /** Overall glow strength multiplier. */
  funky_mode_intensity: number;
  /** Tempo multiplier applied on top of the per-track pseudo-BPM. */
  funky_mode_speed: number;
  /** How much stronger the beat-4 downbeat flash is than the other beats. */
  funky_mode_beat_emphasis: number;
  /** Turns the beat-4 downbeat emphasis on/off entirely. */
  funky_mode_beat_emphasis_enabled: boolean;
  /** Hard on/off flash instead of a smooth eased pulse. */
  funky_mode_strobe: boolean;
  /** Rotating laser beams + drifting spotlight cones layered on top. */
  funky_mode_burn_eyes: boolean;
}
