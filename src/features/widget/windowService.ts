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

export async function setWidgetSizeScale(scale: number): Promise<void> {
  return invoke("set_widget_size_scale", { scale });
}

export async function setWidgetHideOnPause(enabled: boolean): Promise<void> {
  return invoke("set_widget_hide_on_pause", { enabled });
}

export async function setWidgetHideOnPauseDelay(seconds: number): Promise<void> {
  return invoke("set_widget_hide_on_pause_delay", { seconds });
}

export async function setWidgetLaunchWithSpotify(enabled: boolean): Promise<void> {
  return invoke("set_widget_launch_with_spotify", { enabled });
}

export async function setWidgetSize(width: number, height: number): Promise<void> {
  return invoke("set_widget_size", { width, height });
}

export async function reloadWidget(): Promise<void> {
  return invoke("reload_widget");
}
