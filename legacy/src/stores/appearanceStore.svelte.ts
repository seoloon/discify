import { listen } from "@tauri-apps/api/event";
import type { AppearanceSettings, CoverShape, FunkyColorSource, PlayerLayoutId, ThemeMode } from "../types/appearance";
import * as appearanceService from "../features/appearance/appearanceService";
import { findLayout } from "../features/appearance/layouts";

const CHANGED_EVENT = "appearance://changed";

const DEFAULTS: AppearanceSettings = {
  player_layout: "compact",
  cover_shape: "square",
  cover_glow: false,
  cover_blur: false,
  magic_colors: true,
  dynamic_background: true,
  theme_mode: "dark",
  tint_color: "#1db954",
  opacity: 0.96,
  funky_mode: false,
  funky_mode_color_source: "cover",
  funky_mode_custom_color: "#ec4899",
  funky_mode_intensity: 1.0,
  funky_mode_speed: 1.0,
  funky_mode_beat_emphasis: 1.6,
  funky_mode_beat_emphasis_enabled: true,
  funky_mode_strobe: false,
  funky_mode_burn_eyes: false,
};

function createAppearanceStore() {
  let settings = $state<AppearanceSettings>({ ...DEFAULTS });
  let unlisten: (() => void) | null = null;

  async function init() {
    try {
      settings = await appearanceService.getAppearance();
    } catch {
      // keep defaults
    }
    unlisten = await listen<AppearanceSettings>(CHANGED_EVENT, (e) => {
      settings = e.payload;
    });
  }

  function dispose() {
    unlisten?.();
    unlisten = null;
  }

  // Every setter updates local state immediately (so the window that made
  // the change — usually settings — feels instant) and lets the
  // appearance://changed event keep the *other* window in sync.
  async function setPlayerLayout(value: PlayerLayoutId) {
    settings = { ...settings, player_layout: value };
    await appearanceService.setPlayerLayout(value);
  }

  async function setCoverShape(value: CoverShape) {
    settings = { ...settings, cover_shape: value };
    await appearanceService.setCoverShape(value);
  }

  async function setCoverGlow(value: boolean) {
    settings = { ...settings, cover_glow: value };
    await appearanceService.setCoverGlow(value);
  }

  async function setCoverBlur(value: boolean) {
    settings = { ...settings, cover_blur: value };
    await appearanceService.setCoverBlur(value);
  }

  async function setMagicColors(value: boolean) {
    settings = { ...settings, magic_colors: value };
    await appearanceService.setMagicColors(value);
  }

  async function setDynamicBackground(value: boolean) {
    settings = { ...settings, dynamic_background: value };
    await appearanceService.setDynamicBackground(value);
  }

  async function setThemeMode(value: ThemeMode) {
    settings = { ...settings, theme_mode: value };
    await appearanceService.setThemeMode(value);
  }

  async function setTintColor(value: string) {
    settings = { ...settings, tint_color: value };
    await appearanceService.setTintColor(value);
  }

  let opacityDebounce: ReturnType<typeof setTimeout> | undefined;
  async function setOpacity(value: number) {
    settings = { ...settings, opacity: value };
    clearTimeout(opacityDebounce);
    opacityDebounce = setTimeout(() => {
      void appearanceService.setOpacity(value);
    }, 150);
  }

  async function setFunkyMode(value: boolean) {
    settings = { ...settings, funky_mode: value };
    await appearanceService.setFunkyMode(value);
  }

  async function setFunkyColorSource(value: FunkyColorSource) {
    settings = { ...settings, funky_mode_color_source: value };
    await appearanceService.setFunkyColorSource(value);
  }

  async function setFunkyCustomColor(value: string) {
    settings = { ...settings, funky_mode_custom_color: value };
    await appearanceService.setFunkyCustomColor(value);
  }

  let intensityDebounce: ReturnType<typeof setTimeout> | undefined;
  async function setFunkyIntensity(value: number) {
    settings = { ...settings, funky_mode_intensity: value };
    clearTimeout(intensityDebounce);
    intensityDebounce = setTimeout(() => {
      void appearanceService.setFunkyIntensity(value);
    }, 150);
  }

  let speedDebounce: ReturnType<typeof setTimeout> | undefined;
  async function setFunkySpeed(value: number) {
    settings = { ...settings, funky_mode_speed: value };
    clearTimeout(speedDebounce);
    speedDebounce = setTimeout(() => {
      void appearanceService.setFunkySpeed(value);
    }, 150);
  }

  let beatEmphasisDebounce: ReturnType<typeof setTimeout> | undefined;
  async function setFunkyBeatEmphasis(value: number) {
    settings = { ...settings, funky_mode_beat_emphasis: value };
    clearTimeout(beatEmphasisDebounce);
    beatEmphasisDebounce = setTimeout(() => {
      void appearanceService.setFunkyBeatEmphasis(value);
    }, 150);
  }

  async function setFunkyBeatEmphasisEnabled(value: boolean) {
    settings = { ...settings, funky_mode_beat_emphasis_enabled: value };
    await appearanceService.setFunkyBeatEmphasisEnabled(value);
  }

  async function setFunkyStrobe(value: boolean) {
    settings = { ...settings, funky_mode_strobe: value };
    await appearanceService.setFunkyStrobe(value);
  }

  async function setFunkyBurnEyes(value: boolean) {
    settings = { ...settings, funky_mode_burn_eyes: value };
    await appearanceService.setFunkyBurnEyes(value);
  }

  return {
    get settings() {
      return settings;
    },
    get layout() {
      return findLayout(settings.player_layout);
    },
    init,
    dispose,
    setPlayerLayout,
    setCoverShape,
    setCoverGlow,
    setCoverBlur,
    setMagicColors,
    setDynamicBackground,
    setThemeMode,
    setTintColor,
    setOpacity,
    setFunkyMode,
    setFunkyColorSource,
    setFunkyCustomColor,
    setFunkyIntensity,
    setFunkySpeed,
    setFunkyBeatEmphasis,
    setFunkyBeatEmphasisEnabled,
    setFunkyStrobe,
    setFunkyBurnEyes,
  };
}

export const appearanceStore = createAppearanceStore();
