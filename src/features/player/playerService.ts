import { invoke } from "@tauri-apps/api/core";
import type { Device, PlaybackState } from "../../types/player";

export async function getState(): Promise<PlaybackState | null> {
  return invoke<PlaybackState | null>("player_get_state");
}

export async function play(deviceId?: string): Promise<void> {
  return invoke("player_play", { deviceId });
}

export async function pause(deviceId?: string): Promise<void> {
  return invoke("player_pause", { deviceId });
}

export async function next(deviceId?: string): Promise<void> {
  return invoke("player_next", { deviceId });
}

export async function previous(deviceId?: string): Promise<void> {
  return invoke("player_previous", { deviceId });
}

export async function seek(positionMs: number, deviceId?: string): Promise<void> {
  return invoke("player_seek", { positionMs, deviceId });
}

export async function setVolume(volumePercent: number, deviceId?: string): Promise<void> {
  return invoke("player_set_volume", { volumePercent, deviceId });
}

export async function setShuffle(state: boolean, deviceId?: string): Promise<void> {
  return invoke("player_set_shuffle", { state, deviceId });
}

export async function setRepeat(mode: string, deviceId?: string): Promise<void> {
  return invoke("player_set_repeat", { mode, deviceId });
}

export async function getDevices(): Promise<Device[]> {
  return invoke<Device[]>("player_get_devices");
}

export async function transferDevice(deviceId: string, play: boolean): Promise<void> {
  return invoke("player_transfer_device", { deviceId, play });
}
