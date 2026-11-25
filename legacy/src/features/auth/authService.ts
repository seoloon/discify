import { invoke } from "@tauri-apps/api/core";

export async function getClientId(): Promise<string | null> {
  return invoke<string | null>("get_spotify_client_id");
}

export async function setClientId(clientId: string): Promise<void> {
  return invoke("set_spotify_client_id", { clientId });
}

export async function getRedirectUri(): Promise<string> {
  return invoke<string>("get_spotify_redirect_uri");
}

export async function isAuthenticated(): Promise<boolean> {
  return invoke<boolean>("spotify_is_authenticated");
}

export async function login(): Promise<void> {
  return invoke("spotify_login");
}

export async function logout(): Promise<void> {
  return invoke("spotify_logout");
}
