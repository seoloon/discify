import { invoke } from "@tauri-apps/api/core";
import type { Palette } from "../../types/palette";

export async function getAlbumPalette(imageUrl: string): Promise<Palette> {
  return invoke<Palette>("get_album_palette", { imageUrl });
}
