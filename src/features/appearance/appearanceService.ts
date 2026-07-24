import { invoke } from "@tauri-apps/api/core";
import type { AppearanceSettings, CoverShape, FunkyColorSource, PlayerLayoutId, ThemeMode } from "../../types/appearance";

export async function getAppearance(): Promise<AppearanceSettings> {
  return invoke<AppearanceSettings>("get_appearance");
}

export async function setPlayerLayout(value: PlayerLayoutId): Promise<void> {
  return invoke("set_player_layout", { value });
}

export async function setCoverShape(value: CoverShape): Promise<void> {
  return invoke("set_cover_shape", { value });
}

export async function setCoverGlow(value: boolean): Promise<void> {
  return invoke("set_cover_glow", { value });
}

export async function setCoverBlur(value: boolean): Promise<void> {
  return invoke("set_cover_blur", { value });
}

export async function setMagicColors(value: boolean): Promise<void> {
  return invoke("set_magic_colors", { value });
}

export async function setDynamicBackground(value: boolean): Promise<void> {
  return invoke("set_dynamic_background", { value });
}

export async function setThemeMode(value: ThemeMode): Promise<void> {
  return invoke("set_theme_mode", { value });
}

export async function setTintColor(value: string): Promise<void> {
  return invoke("set_tint_color", { value });
}

export async function setOpacity(value: number): Promise<void> {
  return invoke("set_opacity", { value });
}

export async function setFunkyMode(value: boolean): Promise<void> {
  return invoke("set_funky_mode", { value });
}

export async function setFunkyColorSource(value: FunkyColorSource): Promise<void> {
  return invoke("set_funky_color_source", { value });
}

export async function setFunkyCustomColor(value: string): Promise<void> {
  return invoke("set_funky_custom_color", { value });
}

export async function setFunkyIntensity(value: number): Promise<void> {
  return invoke("set_funky_intensity", { value });
}

export async function setFunkySpeed(value: number): Promise<void> {
  return invoke("set_funky_speed", { value });
}

export async function setFunkyBeatEmphasis(value: number): Promise<void> {
  return invoke("set_funky_beat_emphasis", { value });
}

export async function setFunkyBeatEmphasisEnabled(value: boolean): Promise<void> {
  return invoke("set_funky_beat_emphasis_enabled", { value });
}

export async function setFunkyStrobe(value: boolean): Promise<void> {
  return invoke("set_funky_strobe", { value });
}

export async function setFunkyBurnEyes(value: boolean): Promise<void> {
  return invoke("set_funky_burn_eyes", { value });
}
