import { beforeEach, describe, expect, it, vi } from "vitest";
import { defaultTheme } from "../features/theme/defaultTheme";

let capturedCallback: ((event: { payload: unknown }) => void) | null = null;

const presetsServiceMock = {
  getPresetsState: vi.fn(),
  setActivePreset: vi.fn(),
  saveCustomPreset: vi.fn(),
  deleteCustomPreset: vi.fn(),
  importPreset: vi.fn(),
};

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn((_name: string, cb: (event: { payload: unknown }) => void) => {
    capturedCallback = cb;
    return Promise.resolve(() => {});
  }),
}));

vi.mock("../features/presets/presetsService", () => presetsServiceMock);

async function freshStore() {
  vi.resetModules();
  capturedCallback = null;
  const mod = await import("./presetStore.svelte");
  return mod.presetStore;
}

beforeEach(() => {
  Object.values(presetsServiceMock).forEach((fn) => fn.mockReset());
  presetsServiceMock.getPresetsState.mockResolvedValue({ active_preset_id: "minimal", custom_presets: [] });
  presetsServiceMock.setActivePreset.mockResolvedValue(undefined);
  presetsServiceMock.saveCustomPreset.mockResolvedValue(undefined);
  presetsServiceMock.deleteCustomPreset.mockResolvedValue(undefined);
});

describe("presetStore", () => {
  it("defaults to the built-in minimal preset before init", async () => {
    const presetStore = await freshStore();
    expect(presetStore.activeId).toBe("minimal");
    expect(presetStore.activePresetIsBuiltIn).toBe(true);
  });

  it("selecting a different built-in preset changes the active theme", async () => {
    const presetStore = await freshStore();
    await presetStore.init();

    await presetStore.select("amoled");

    expect(presetStore.activeId).toBe("amoled");
    expect(presetStore.activeTheme.colors.background).toBe("#000000");
    expect(presetsServiceMock.setActivePreset).toHaveBeenCalledWith("amoled");
  });

  it("creates a custom preset from a theme and selects it", async () => {
    const presetStore = await freshStore();
    await presetStore.init();
    const theme = { ...defaultTheme, colors: { ...defaultTheme.colors, accent: "#123456" } };

    const id = await presetStore.createFromTheme("Mon thème", theme);

    expect(presetStore.activeId).toBe(id);
    expect(presetStore.activeTheme.colors.accent).toBe("#123456");
    expect(presetStore.activePresetIsBuiltIn).toBe(false);
    expect(presetsServiceMock.saveCustomPreset).toHaveBeenCalled();
  });

  it("duplicating a built-in preset creates an editable copy with the same theme", async () => {
    const presetStore = await freshStore();
    await presetStore.init();

    const id = await presetStore.duplicate("neon", "Neon (copie)");

    const original = presetStore.allPresets.find((p) => p.id === "neon")!;
    const copy = presetStore.allPresets.find((p) => p.id === id)!;
    expect(copy.theme).toEqual(original.theme);
    expect(copy.name).toBe("Neon (copie)");
    expect(presetStore.activePresetIsBuiltIn).toBe(false);
  });

  it("rejects renaming a built-in preset", async () => {
    const presetStore = await freshStore();
    await presetStore.init();
    await expect(presetStore.rename("minimal", "Hacked")).rejects.toThrow();
  });

  it("renames a custom preset", async () => {
    const presetStore = await freshStore();
    await presetStore.init();
    const id = await presetStore.createFromTheme("Original", defaultTheme);

    await presetStore.rename(id, "Renamed");

    expect(presetStore.allPresets.find((p) => p.id === id)?.name).toBe("Renamed");
  });

  it("removes a custom preset and falls back to minimal if it was active", async () => {
    const presetStore = await freshStore();
    await presetStore.init();
    const id = await presetStore.createFromTheme("Temp", defaultTheme);
    expect(presetStore.activeId).toBe(id);

    await presetStore.remove(id);

    expect(presetStore.activeId).toBe("minimal");
    expect(presetStore.allPresets.some((p) => p.id === id)).toBe(false);
  });

  it("exports a preset as parseable JSON containing its theme", async () => {
    const presetStore = await freshStore();
    await presetStore.init();

    const json = presetStore.exportJson("minimal");
    const parsed = JSON.parse(json);

    expect(parsed.id).toBe("minimal");
    expect(parsed.theme).toBeDefined();
  });

  it("imports a preset returned by the backend and sanitizes it before storing", async () => {
    presetsServiceMock.importPreset.mockResolvedValue({
      id: "imported-1",
      name: "Imported",
      theme: { colors: { accent: "not-a-color" } }, // must be sanitized, not stored raw
    });
    const presetStore = await freshStore();
    await presetStore.init();

    const id = await presetStore.importJson('{"id":"imported-1","name":"Imported"}');

    const imported = presetStore.allPresets.find((p) => p.id === id)!;
    expect(imported.name).toBe("Imported");
    expect(imported.theme.colors.accent).toBe(defaultTheme.colors.accent); // invalid color sanitized away
  });

  it("applies presets received from the presets://changed sync event", async () => {
    const presetStore = await freshStore();
    await presetStore.init();

    capturedCallback?.({
      payload: { active_preset_id: "retro", custom_presets: [] },
    });

    expect(presetStore.activeId).toBe("retro");
  });
});
