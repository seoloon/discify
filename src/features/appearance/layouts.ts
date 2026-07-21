import type { PlayerLayoutId } from "../../types/appearance";

export interface LayoutDefinition {
  id: PlayerLayoutId;
  name: string;
  description: string;
  badge?: string;
  orientation: "horizontal" | "vertical";
  artPosition: "left" | "right" | "top";
  showArt: boolean;
  artSize: number;
  showAlbum: boolean;
  showTimes: boolean;
  showControls: boolean;
  /** Window size the widget resizes to when this layout becomes active. */
  windowSize: { width: number; height: number };
}

export const LAYOUTS: LayoutDefinition[] = [
  {
    id: "compact",
    name: "Compact",
    description: "Pochette et texte sur une ligne, léger.",
    orientation: "horizontal",
    artPosition: "left",
    showArt: true,
    artSize: 44,
    showAlbum: false,
    showTimes: true,
    showControls: true,
    windowSize: { width: 320, height: 96 },
  },
  {
    id: "boxy",
    name: "Boxy",
    description: "Bloc carré, pochette proéminente.",
    orientation: "horizontal",
    artPosition: "left",
    showArt: true,
    artSize: 68,
    showAlbum: false,
    showTimes: false,
    showControls: true,
    windowSize: { width: 300, height: 112 },
  },
  {
    id: "gallery",
    name: "Gallery",
    description: "Grande pochette, texte minimal en dessous.",
    orientation: "vertical",
    artPosition: "top",
    showArt: true,
    artSize: 190,
    showAlbum: true,
    showTimes: true,
    showControls: true,
    windowSize: { width: 230, height: 330 },
  },
  {
    id: "minimal",
    name: "Minimal",
    badge: "New",
    description: "Juste le titre et une barre de progression.",
    orientation: "horizontal",
    artPosition: "left",
    showArt: false,
    artSize: 0,
    showAlbum: false,
    showTimes: false,
    showControls: false,
    windowSize: { width: 280, height: 46 },
  },
  {
    id: "macos",
    name: "macOS",
    description: "Style barre de contrôle macOS.",
    orientation: "horizontal",
    artPosition: "left",
    showArt: true,
    artSize: 40,
    showAlbum: false,
    showTimes: true,
    showControls: true,
    windowSize: { width: 320, height: 88 },
  },
  {
    id: "shell",
    name: "Shell",
    description: "Barre fine, tout tient sur une ligne.",
    orientation: "horizontal",
    artPosition: "left",
    showArt: true,
    artSize: 30,
    showAlbum: false,
    showTimes: false,
    showControls: true,
    windowSize: { width: 360, height: 64 },
  },
  {
    id: "discord",
    name: "Discord",
    description: "Carte façon statut Discord.",
    orientation: "horizontal",
    artPosition: "left",
    showArt: true,
    artSize: 56,
    showAlbum: true,
    showTimes: false,
    showControls: true,
    windowSize: { width: 300, height: 132 },
  },
];

export function findLayout(id: string): LayoutDefinition {
  return LAYOUTS.find((l) => l.id === id) ?? LAYOUTS[0];
}
