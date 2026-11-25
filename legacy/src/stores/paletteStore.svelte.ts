import type { Palette } from "../types/palette";
import { getAlbumPalette } from "../features/theme/paletteService";

function createPaletteStore() {
  let current = $state<Palette | null>(null);
  let lastUrl: string | null = null;
  let requestSeq = 0;

  async function syncForUrl(url: string | null) {
    if (url === lastUrl) return;
    lastUrl = url;

    if (!url) {
      current = null;
      return;
    }

    const seq = ++requestSeq;
    try {
      const palette = await getAlbumPalette(url);
      // Ignore stale responses if the track changed again while this was in flight.
      if (seq === requestSeq) {
        current = palette;
      }
    } catch {
      if (seq === requestSeq) {
        current = null;
      }
    }
  }

  return {
    get current() {
      return current;
    },
    syncForUrl,
  };
}

export const paletteStore = createPaletteStore();
