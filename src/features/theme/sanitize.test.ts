import { describe, expect, it } from "vitest";
import { sanitizePreset, sanitizeTheme } from "./sanitize";
import { defaultTheme } from "./defaultTheme";

describe("sanitizeTheme", () => {
  it("falls back to defaults entirely for non-object input", () => {
    expect(sanitizeTheme(null)).toEqual(defaultTheme);
    expect(sanitizeTheme("not an object")).toEqual(defaultTheme);
    expect(sanitizeTheme(42)).toEqual(defaultTheme);
  });

  it("accepts well-formed values", () => {
    const result = sanitizeTheme({
      colors: { background: "#112233", accent: "#abcdef", dynamicColors: true },
      layout: { shape: "pill", artSize: 80, scale: 1.5 },
      surface: { opacity: 0.5, blur: 10 },
      effects: { pulseOnPlay: true, intensity: 0.9 },
      visibility: { controls: false },
    });

    expect(result.colors.background).toBe("#112233");
    expect(result.colors.accent).toBe("#abcdef");
    expect(result.colors.dynamicColors).toBe(true);
    expect(result.layout.shape).toBe("pill");
    expect(result.layout.artSize).toBe(80);
    expect(result.effects.pulseOnPlay).toBe(true);
    expect(result.visibility.controls).toBe(false);
  });

  it("rejects invalid colors and falls back to the default", () => {
    const result = sanitizeTheme({
      colors: { background: "red", accent: "javascript:alert(1)" },
    });
    expect(result.colors.background).toBe(defaultTheme.colors.background);
    expect(result.colors.accent).toBe(defaultTheme.colors.accent);
  });

  it("rejects an unknown shape/orientation/artPosition enum value", () => {
    const result = sanitizeTheme({
      layout: { shape: "circle-explosion", orientation: "diagonal", artPosition: "center" },
    });
    expect(result.layout.shape).toBe(defaultTheme.layout.shape);
    expect(result.layout.orientation).toBe(defaultTheme.layout.orientation);
    expect(result.layout.artPosition).toBe(defaultTheme.layout.artPosition);
  });

  it("clamps out-of-range numeric values instead of accepting them as-is", () => {
    const result = sanitizeTheme({
      surface: { opacity: 50, blur: -10 },
      layout: { scale: 999, artSize: -100 },
      effects: { animationSpeed: 0, intensity: 5 },
    });
    expect(result.surface.opacity).toBeLessThanOrEqual(1);
    expect(result.surface.blur).toBeGreaterThanOrEqual(0);
    expect(result.layout.scale).toBeLessThanOrEqual(2);
    expect(result.layout.artSize).toBeGreaterThanOrEqual(16);
    expect(result.effects.animationSpeed).toBeGreaterThanOrEqual(0.25);
    expect(result.effects.intensity).toBeLessThanOrEqual(1);
  });

  it("rejects a font family outside the curated allowlist", () => {
    const result = sanitizeTheme({
      typography: { fontFamily: "url(javascript:alert(1))" },
    });
    expect(result.typography.fontFamily).toBe(defaultTheme.typography.fontFamily);
  });

  it("coerces non-boolean visibility/effect flags to their default instead of passing them through", () => {
    const result = sanitizeTheme({
      effects: { pulseOnPlay: "yes" },
      visibility: { controls: 1 },
    });
    expect(result.effects.pulseOnPlay).toBe(defaultTheme.effects.pulseOnPlay);
    expect(result.visibility.controls).toBe(defaultTheme.visibility.controls);
  });

  it("ignores unknown extra fields rather than including them in the output", () => {
    const result = sanitizeTheme({
      colors: { background: "#000000", maliciousField: "<script>alert(1)</script>" },
    });
    expect((result.colors as unknown as Record<string, unknown>).maliciousField).toBeUndefined();
  });
});

describe("sanitizePreset", () => {
  it("uses the fallback id when the input id is missing or malformed", () => {
    const preset = sanitizePreset({ name: "Mine", theme: {} }, "fallback-id");
    expect(preset.id).toBe("fallback-id");
  });

  it("rejects an id containing unsafe characters", () => {
    const preset = sanitizePreset({ id: "../../etc/passwd", name: "Mine" }, "fallback-id");
    expect(preset.id).toBe("fallback-id");
  });

  it("accepts a well-formed id", () => {
    const preset = sanitizePreset({ id: "my-preset-123", name: "Mine" }, "fallback-id");
    expect(preset.id).toBe("my-preset-123");
  });

  it("truncates an excessively long name and description", () => {
    const preset = sanitizePreset(
      { id: "a", name: "x".repeat(500), description: "y".repeat(500) },
      "fallback",
    );
    expect(preset.name.length).toBeLessThanOrEqual(80);
    expect(preset.description?.length).toBeLessThanOrEqual(200);
  });

  it("always stamps the current schema version regardless of input", () => {
    const preset = sanitizePreset({ id: "a", name: "b", schemaVersion: 999 }, "fallback");
    expect(preset.schemaVersion).toBe(1);
  });
});
