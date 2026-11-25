import { listen } from "@tauri-apps/api/event";
import type { PlaybackState, PlayerEvent } from "../types/player";
import * as playerService from "../features/player/playerService";

type PlayerStatus = "loading" | "idle" | "playing" | "paused" | "error";

const SYNC_TICK_MS = 250;

function createPlayerStore() {
  let raw = $state<PlaybackState | null>(null);
  let status = $state<PlayerStatus>("loading");
  let errorMessage = $state<string | null>(null);
  // Separate from errorMessage (connection/poll-level) so the background
  // poller — which runs every few seconds regardless of user action —
  // doesn't wipe a control failure before the user has had a chance to
  // read or copy it. Cleared only by a new action or explicit dismissal.
  let controlError = $state<string | null>(null);
  let interpolatedProgressMs = $state(0);
  // Local override applied immediately on user action, cleared as soon as
  // authoritative data arrives (success) or the action fails (rollback).
  let optimisticIsPlaying = $state<boolean | null>(null);
  let pendingAction = $state(false);

  let syncedAtMs = 0;
  let tickHandle: ReturnType<typeof setInterval> | null = null;
  let unlisten: (() => void) | null = null;

  function stopTicking() {
    if (tickHandle !== null) {
      clearInterval(tickHandle);
      tickHandle = null;
    }
  }

  function startTicking() {
    stopTicking();
    tickHandle = setInterval(() => {
      if (!raw || !raw.is_playing) return;
      const duration = raw.item?.duration_ms ?? 0;
      const elapsed = performance.now() - syncedAtMs;
      interpolatedProgressMs = Math.min((raw.progress_ms ?? 0) + elapsed, duration);
    }, SYNC_TICK_MS);
  }

  function applyEvent(event: PlayerEvent) {
    optimisticIsPlaying = null; // authoritative data always wins over an optimistic guess

    if (event.type === "playing") {
      raw = event.state;
      syncedAtMs = performance.now();
      interpolatedProgressMs = event.state.progress_ms ?? 0;
      status = event.state.is_playing ? "playing" : "paused";
      errorMessage = null;
      if (event.state.is_playing) {
        startTicking();
      } else {
        stopTicking();
      }
    } else if (event.type === "idle") {
      raw = null;
      status = "idle";
      errorMessage = null;
      interpolatedProgressMs = 0;
      stopTicking();
    } else {
      status = "error";
      errorMessage = event.message;
      stopTicking();
    }
  }

  async function init() {
    try {
      const snapshot = await playerService.getState();
      if (snapshot) {
        applyEvent({ type: "playing", state: snapshot });
      } else {
        status = "idle";
      }
    } catch {
      // the background poller reports errors via the event stream shortly after
    }

    unlisten = await listen<PlayerEvent>("player://update", (e) => applyEvent(e.payload));
  }

  function dispose() {
    stopTicking();
    unlisten?.();
    unlisten = null;
  }

  function dismissControlError() {
    controlError = null;
  }

  async function runAction(action: () => Promise<void>) {
    pendingAction = true;
    try {
      await action();
      controlError = null;
      // Don't wait for the next scheduled poll (up to a few seconds away)
      // to confirm the change — refetch immediately so the UI reflects
      // reality right away instead of feeling laggy/unresponsive.
      try {
        const snapshot = await playerService.getState();
        applyEvent(snapshot ? { type: "playing", state: snapshot } : { type: "idle" });
      } catch {
        // the background poller will pick it up on its own next tick
      }
    } catch (e) {
      optimisticIsPlaying = null;
      controlError = e instanceof Error ? e.message : String(e);
    } finally {
      pendingAction = false;
    }
  }

  function activeDeviceId(): string | undefined {
    return raw?.device.id ?? undefined;
  }

  async function togglePlayPause() {
    const currentlyPlaying = optimisticIsPlaying ?? raw?.is_playing ?? false;
    const target = !currentlyPlaying;
    optimisticIsPlaying = target;
    await runAction(() =>
      target ? playerService.play(activeDeviceId()) : playerService.pause(activeDeviceId()),
    );
  }

  async function skipNext() {
    await runAction(() => playerService.next(activeDeviceId()));
  }

  async function skipPrevious() {
    await runAction(() => playerService.previous(activeDeviceId()));
  }

  async function toggleShuffle() {
    const target = !(raw?.shuffle_state ?? false);
    await runAction(() => playerService.setShuffle(target, activeDeviceId()));
  }

  async function cycleRepeat() {
    const order = ["off", "context", "track"] as const;
    const currentIndex = order.indexOf((raw?.repeat_state as (typeof order)[number]) ?? "off");
    const next = order[(currentIndex + 1) % order.length];
    await runAction(() => playerService.setRepeat(next, activeDeviceId()));
  }

  async function setVolume(volumePercent: number) {
    await runAction(() => playerService.setVolume(volumePercent, activeDeviceId()));
  }

  async function seekTo(positionMs: number) {
    interpolatedProgressMs = positionMs;
    syncedAtMs = performance.now();
    if (raw) raw.progress_ms = positionMs;
    await runAction(() => playerService.seek(positionMs, activeDeviceId()));
  }

  return {
    get raw() {
      return raw;
    },
    get status() {
      return status;
    },
    get errorMessage() {
      return errorMessage;
    },
    get controlError() {
      return controlError;
    },
    get progressMs() {
      return interpolatedProgressMs;
    },
    get isPlaying() {
      return optimisticIsPlaying ?? raw?.is_playing ?? false;
    },
    get pendingAction() {
      return pendingAction;
    },
    init,
    dispose,
    dismissControlError,
    togglePlayPause,
    skipNext,
    skipPrevious,
    toggleShuffle,
    cycleRepeat,
    setVolume,
    seekTo,
  };
}

export const playerStore = createPlayerStore();
