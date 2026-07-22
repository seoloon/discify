import { listen } from "@tauri-apps/api/event";
import type { WindowSettings } from "../types/window";
import * as windowService from "../features/widget/windowService";

const BEHAVIOR_EVENT = "window://behavior-changed";

function createWindowStore() {
  let locked = $state(false);
  let clickThrough = $state(false);
  let resizable = $state(true);
  let sizeScale = $state(1);
  let hideOnPause = $state(false);
  let hideOnPauseDelaySeconds = $state(30);
  let launchWithSpotify = $state(false);

  let unlisten: (() => void) | null = null;

  function applySettings(settings: WindowSettings) {
    locked = settings.locked;
    clickThrough = settings.click_through;
    resizable = settings.resizable;
    sizeScale = settings.size_scale;
    hideOnPause = settings.hide_on_pause;
    hideOnPauseDelaySeconds = settings.hide_on_pause_delay_seconds;
    launchWithSpotify = settings.launch_with_spotify;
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

  // Called once at the end of a corner-drag resize (see App.svelte) — the
  // live size during the drag is already applied directly via setWidgetSize,
  // this just persists the final scale so it survives layout switches/restarts.
  async function setSizeScale(value: number) {
    sizeScale = value;
    await windowService.setWidgetSizeScale(value);
  }

  async function setHideOnPause(value: boolean) {
    hideOnPause = value;
    await windowService.setWidgetHideOnPause(value);
  }

  let delayDebounce: ReturnType<typeof setTimeout> | undefined;
  async function setHideOnPauseDelay(seconds: number) {
    hideOnPauseDelaySeconds = seconds;
    clearTimeout(delayDebounce);
    delayDebounce = setTimeout(() => {
      void windowService.setWidgetHideOnPauseDelay(seconds);
    }, 300);
  }

  async function setLaunchWithSpotify(value: boolean) {
    launchWithSpotify = value;
    await windowService.setWidgetLaunchWithSpotify(value);
  }

  async function reloadWidget() {
    await windowService.reloadWidget();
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
    get sizeScale() {
      return sizeScale;
    },
    get hideOnPause() {
      return hideOnPause;
    },
    get hideOnPauseDelaySeconds() {
      return hideOnPauseDelaySeconds;
    },
    get launchWithSpotify() {
      return launchWithSpotify;
    },
    init,
    dispose,
    setLocked,
    setClickThrough,
    setResizable,
    setSizeScale,
    setHideOnPause,
    setHideOnPauseDelay,
    setLaunchWithSpotify,
    reloadWidget,
  };
}

export const windowStore = createWindowStore();
