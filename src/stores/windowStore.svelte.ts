import { listen } from "@tauri-apps/api/event";
import type { WindowSettings } from "../types/window";
import * as windowService from "../features/widget/windowService";

const BEHAVIOR_EVENT = "window://behavior-changed";

function createWindowStore() {
  let locked = $state(false);
  let clickThrough = $state(false);
  let resizable = $state(true);

  let unlisten: (() => void) | null = null;

  function applySettings(settings: WindowSettings) {
    locked = settings.locked;
    clickThrough = settings.click_through;
    resizable = settings.resizable;
  }

  async function init() {
    try {
      applySettings(await windowService.getWindowBehavior());
    } catch {
      // keep defaults; the widget/settings window still functions
    }
    unlisten = await listen<WindowSettings>(BEHAVIOR_EVENT, (e) => applySettings(e.payload));
  }

  function dispose() {
    unlisten?.();
    unlisten = null;
  }

  async function setLocked(value: boolean) {
    locked = value;
    await windowService.setWidgetLocked(value);
  }

  async function setClickThrough(value: boolean) {
    clickThrough = value;
    await windowService.setWidgetClickThrough(value);
  }

  async function setResizable(value: boolean) {
    resizable = value;
    await windowService.setWidgetResizable(value);
  }

  return {
    get locked() {
      return locked;
    },
    get clickThrough() {
      return clickThrough;
    },
    get resizable() {
      return resizable;
    },
    init,
    dispose,
    setLocked,
    setClickThrough,
    setResizable,
  };
}

export const windowStore = createWindowStore();
