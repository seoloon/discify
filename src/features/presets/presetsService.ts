import { invoke } from "@tauri-apps/api/core";

export interface PresetsStateDto {
  active_preset_id: string;
  custom_presets: unknown[];
}

export async function getPresetsState(): Promise<PresetsStateDto> {
  return invoke<PresetsStateDto>("get_presets_state");
}

export async function setActivePreset(presetId: string): Promise<void> {
  return invoke("set_active_preset", { presetId });
}

export async function saveCustomPreset(preset: unknown): Promise<void> {
  return invoke("save_custom_preset", { preset });
}

export async function deleteCustomPreset(presetId: string): Promise<void> {
  return invoke("delete_custom_preset", { presetId });
}

export async function importPreset(json: string): Promise<unknown> {
  return invoke("import_preset", { json });
}
