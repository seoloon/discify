import { listen } from "@tauri-apps/api/event";
import type { Preset, ThemeConfig } from "../types/theme";
import { BUILT_IN_PRESETS, findBuiltInPreset } from "../features/theme/presets";
import { sanitizePreset } from "../features/theme/sanitize";
import * as presetsService from "../features/presets/presetsService";
import type { PresetsStateDto } from "../features/presets/presetsService";

const PRESETS_EVENT = "presets://changed";
const DEFAULT_PRESET_ID = "minimal";

function createPresetStore() {
  let activeId = $state(DEFAULT_PRESET_ID);
  let customPresets = $state<Preset[]>([]);
  let unlisten: (() => void) | null = null;

  function applyState(dto: PresetsStateDto) {
    activeId = dto.active_preset_id || DEFAULT_PRESET_ID;
    customPresets = dto.custom_presets.map((raw, i) => sanitizePreset(raw, `custom-${i}`));
  }

  async function init() {
    try {
      applyState(await presetsService.getPresetsState());
    } catch {
      // keep defaults (built-in "minimal") if the backend call fails
    }
    unlisten = await listen<PresetsStateDto>(PRESETS_EVENT, (e) => applyState(e.payload));
  }

  function dispose() {
    unlisten?.();
    unlisten = null;
  }

  function allPresets(): Preset[] {
    return [...BUILT_IN_PRESETS, ...customPresets];
  }

  function activePreset(): Preset {
    return allPresets().find((p) => p.id === activeId) ?? BUILT_IN_PRESETS[0];
  }

  async function select(id: string) {
    activeId = id;
    await presetsService.setActivePreset(id);
  }

  async function createFromTheme(name: string, theme: ThemeConfig): Promise<string> {
    const id = crypto.randomUUID();
    const preset: Preset = { id, name: name.trim() || "Preset personnalisé", schemaVersion: 1, theme };
    await presetsService.saveCustomPreset(preset);
    customPresets = [...customPresets, preset];
    await select(id);
    return id;
  }

  async function duplicate(id: string, newName: string): Promise<string> {
    const source = allPresets().find((p) => p.id === id);
    if (!source) throw new Error("Preset introuvable.");
    return createFromTheme(newName, structuredClone(source.theme));
  }

  async function rename(id: string, newName: string) {
    const preset = customPresets.find((p) => p.id === id);
    if (!preset) throw new Error("Seuls les presets personnalisés peuvent être renommés.");
    const updated = { ...preset, name: newName.trim() || preset.name };
    await presetsService.saveCustomPreset(updated);
    customPresets = customPresets.map((p) => (p.id === id ? updated : p));
  }

  async function updateTheme(id: string, theme: ThemeConfig) {
    const preset = customPresets.find((p) => p.id === id);
    if (!preset) throw new Error("Seuls les presets personnalisés peuvent être modifiés.");
    const updated = { ...preset, theme };
    await presetsService.saveCustomPreset(updated);
    customPresets = customPresets.map((p) => (p.id === id ? updated : p));
  }

  async function remove(id: string) {
    await presetsService.deleteCustomPreset(id);
    customPresets = customPresets.filter((p) => p.id !== id);
    if (activeId === id) {
      activeId = DEFAULT_PRESET_ID;
    }
  }

  function exportJson(id: string): string {
    const preset = allPresets().find((p) => p.id === id);
    if (!preset) throw new Error("Preset introuvable.");
    const { id: presetId, name, schemaVersion, description, theme } = preset;
    return JSON.stringify({ id: presetId, name, schemaVersion, description, theme }, null, 2);
  }

  async function importJson(json: string): Promise<string> {
    const raw = await presetsService.importPreset(json);
    const preset = sanitizePreset(raw, crypto.randomUUID());
    customPresets = [...customPresets.filter((p) => p.id !== preset.id), preset];
    return preset.id;
  }

  return {
    get activeId() {
      return activeId;
    },
    get customPresets() {
      return customPresets;
    },
    get allPresets() {
      return allPresets();
    },
    get activeTheme(): ThemeConfig {
      return activePreset().theme;
    },
    get activePresetIsBuiltIn(): boolean {
      return Boolean(findBuiltInPreset(activeId));
    },
    init,
    dispose,
    select,
    createFromTheme,
    duplicate,
    rename,
    updateTheme,
    remove,
    exportJson,
    importJson,
  };
}

export const presetStore = createPresetStore();
