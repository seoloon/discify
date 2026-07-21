import type { Palette } from "../../types/palette";
import type { ThemeConfig } from "../../types/theme";

/** Extra shadow/glow strength derived from surface flags, not a raw theme field. */
function shadowValue(theme: ThemeConfig): string {
  return theme.surface.shadow ? "0 8px 24px rgba(0, 0, 0, 0.35)" : "none";
}

function borderStyle(theme: ThemeConfig): string {
  return theme.surface.borderWidth > 0 ? "solid" : "none";
}

function radiusValue(theme: ThemeConfig): string {
  if (theme.layout.shape === "pill") return "999px";
  if (theme.layout.shape === "square") return "0px";
  return `${theme.layout.borderRadius}px`;
}

/**
 * Applies scalar (color/size/effect) theme values as CSS custom properties
 * on `root`. Structural choices (orientation, art position, shape) are read
 * directly from the theme store by components instead, since they change
 * layout/markup rather than a single property value.
 */
export function applyTheme(root: HTMLElement, theme: ThemeConfig, palette: Palette | null) {
  const dynamic = theme.colors.dynamicColors && palette;
  const bg = dynamic ? palette!.dominant : theme.colors.background;
  const accent = dynamic ? palette!.accent : theme.colors.accent;
  const textPrimary = dynamic ? (palette!.is_dark ? "#ffffff" : "#141418") : theme.colors.textPrimary;
  const textSecondary = dynamic
    ? (palette!.is_dark ? "rgba(255,255,255,0.7)" : "rgba(20,20,24,0.7)")
    : theme.colors.textSecondary;
  const secondary = dynamic ? palette!.secondary : theme.colors.background;

  const vars: Record<string, string> = {
    "--discify-bg": bg,
    "--discify-bg-secondary": secondary,
    "--discify-text-primary": textPrimary,
    "--discify-text-secondary": textSecondary,
    "--discify-accent": accent,
    "--discify-opacity": String(theme.surface.opacity),
    "--discify-blur": `${theme.surface.blur}px`,
    "--discify-saturation": `${theme.surface.saturation}%`,
    "--discify-contrast": `${theme.surface.contrast}%`,
    "--discify-radius": radiusValue(theme),
    "--discify-border-width": `${theme.surface.borderWidth}px`,
    "--discify-border-style": borderStyle(theme),
    "--discify-border-color": theme.surface.borderColor,
    "--discify-shadow": shadowValue(theme),
    "--discify-glow": theme.surface.glow ? `0 0 ${16 * theme.effects.intensity}px ${accent}` : "none",
    "--discify-font-family": theme.typography.fontFamily,
    "--discify-title-size": `${theme.typography.titleSize}rem`,
    "--discify-artist-size": `${theme.typography.artistSize}rem`,
    "--discify-spacing": `${theme.typography.spacing}px`,
    "--discify-art-size": `${theme.layout.artSize}px`,
    "--discify-scale": String(theme.layout.scale),
    "--discify-anim-speed": String(1 / Math.max(0.1, theme.effects.animationSpeed)),
    "--discify-anim-intensity": String(theme.effects.intensity),
  };

  for (const [key, value] of Object.entries(vars)) {
    root.style.setProperty(key, value);
  }
}
