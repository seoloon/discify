import { invoke } from "@tauri-apps/api/core";
import type { WindowSettings } from "../../types/window";

export async function getWindowBehavior(): Promise<WindowSettings> {
  return invoke<WindowSettings>("get_window_behavior");
}

export async function setWidgetLocked(locked: boolean): Promise<void> {
  return invoke("set_widget_locked", { locked });
}

export async function setWidgetClickThrough(enabled: boolean): Promise<void> {
  return invoke("set_widget_click_through", { enabled });
}

export async function setWidgetResizable(enabled: boolean): Promise<void> {
  return invoke("set_widget_resizable", { enabled });
}
