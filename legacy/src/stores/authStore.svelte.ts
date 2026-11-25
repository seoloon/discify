import type { AuthStatus } from "../types/auth";
import * as authService from "../features/auth/authService";

function createAuthStore() {
  let status = $state<AuthStatus>("checking");
  let clientId = $state("");
  let redirectUri = $state("");
  let error = $state<string | null>(null);

  async function init() {
    status = "checking";
    error = null;
    try {
      const [storedClientId, uri, authenticated] = await Promise.all([
        authService.getClientId(),
        authService.getRedirectUri(),
        authService.isAuthenticated(),
      ]);
      clientId = storedClientId ?? "";
      redirectUri = uri;
      status = authenticated ? "connected" : "disconnected";
    } catch (e) {
      status = "error";
      error = String(e);
    }
  }

  async function saveClientId(value: string) {
    await authService.setClientId(value);
    clientId = value;
  }

  async function login() {
    if (!clientId.trim()) {
      status = "error";
      error = "Renseignez votre Spotify Client ID avant de vous connecter.";
      return;
    }
    status = "connecting";
    error = null;
    try {
      await authService.login();
      status = "connected";
    } catch (e) {
      status = "error";
      error = String(e);
    }
  }

  async function logout() {
    try {
      await authService.logout();
    } finally {
      status = "disconnected";
    }
  }

  return {
    get status() {
      return status;
    },
    get clientId() {
      return clientId;
    },
    get redirectUri() {
      return redirectUri;
    },
    get error() {
      return error;
    },
    init,
    saveClientId,
    login,
    logout,
  };
}

export const authStore = createAuthStore();
