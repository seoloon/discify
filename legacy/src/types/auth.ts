export type AuthStatus = "checking" | "disconnected" | "connecting" | "connected" | "error";

export interface AuthState {
  status: AuthStatus;
  clientId: string;
  redirectUri: string;
  error: string | null;
}
