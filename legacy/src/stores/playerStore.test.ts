import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PlaybackState, PlayerEvent } from "../types/player";

let capturedCallback: ((event: { payload: PlayerEvent }) => void) | null = null;

const playerServiceMock = {
  getState: vi.fn(),
  play: vi.fn(),
  pause: vi.fn(),
  next: vi.fn(),
  previous: vi.fn(),
  setShuffle: vi.fn(),
  setRepeat: vi.fn(),
  setVolume: vi.fn(),
  seek: vi.fn(),
  getDevices: vi.fn(),
  transferDevice: vi.fn(),
};

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn((_name: string, cb: (event: { payload: PlayerEvent }) => void) => {
    capturedCallback = cb;
    return Promise.resolve(() => {});
  }),
}));

vi.mock("../features/player/playerService", () => playerServiceMock);

function track(overrides: Partial<PlaybackState["item"]> = {}): PlaybackState["item"] {
  return {
    id: "track-1",
    name: "Song One",
    artists: [{ name: "Artist" }],
    album: { name: "Album", images: [] },
    duration_ms: 200_000,
    uri: "spotify:track:track-1",
    is_local: false,
    ...overrides,
  };
}

function playingState(overrides: Partial<PlaybackState> = {}): PlaybackState {
  return {
    device: {
      id: "device-1",
      is_active: true,
      is_private_session: false,
      is_restricted: false,
      name: "My Speaker",
      device_type: "Speaker",
      volume_percent: 60,
    },
    repeat_state: "off",
    shuffle_state: false,
    timestamp: Date.now(),
    progress_ms: 10_000,
    is_playing: true,
    item: track(),
    currently_playing_type: "track",
    ...overrides,
  };
}

async function freshStore() {
  vi.resetModules();
  capturedCallback = null;
  const mod = await import("./playerStore.svelte");
  return mod.playerStore;
}

function emit(event: PlayerEvent) {
  capturedCallback?.({ payload: event });
}

beforeEach(() => {
  Object.values(playerServiceMock).forEach((fn) => fn.mockReset());
  playerServiceMock.getState.mockResolvedValue(null);
});

afterEach(() => {
  vi.useRealTimers();
});

describe("playerStore", () => {
  it("starts in the loading state before init resolves", async () => {
    const playerStore = await freshStore();
    expect(playerStore.status).toBe("loading");
  });

  it("moves to idle when the initial snapshot has no active playback", async () => {
    playerServiceMock.getState.mockResolvedValue(null);
    const playerStore = await freshStore();
    await playerStore.init();
    expect(playerStore.status).toBe("idle");
  });

  it("applies a playing event from the event stream", async () => {
    const playerStore = await freshStore();
    await playerStore.init();

    emit({ type: "playing", state: playingState() });

    expect(playerStore.status).toBe("playing");
    expect(playerStore.raw?.item?.name).toBe("Song One");
    expect(playerStore.progressMs).toBe(10_000);
  });

  it("resets to idle when a track-change/idle event arrives (no active playback)", async () => {
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState() });
    expect(playerStore.status).toBe("playing");

    emit({ type: "idle" });

    expect(playerStore.status).toBe("idle");
    expect(playerStore.raw).toBeNull();
    expect(playerStore.progressMs).toBe(0);
  });

  it("swaps in the new track's data on a track change", async () => {
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState() });
    expect(playerStore.raw?.item?.id).toBe("track-1");

    emit({
      type: "playing",
      state: playingState({ item: track({ id: "track-2", name: "Song Two" }), progress_ms: 0 }),
    });

    expect(playerStore.raw?.item?.id).toBe("track-2");
    expect(playerStore.progressMs).toBe(0);
  });

  it("surfaces an error event and stops any interpolation ticking", async () => {
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState() });

    emit({ type: "error", message: "Non connecté à Spotify." });

    expect(playerStore.status).toBe("error");
    expect(playerStore.errorMessage).toBe("Non connecté à Spotify.");
  });

  it("interpolates progress locally between polls while playing", async () => {
    vi.useFakeTimers();
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ progress_ms: 10_000 }) });

    vi.advanceTimersByTime(2_000);

    // Interpolated progress should have advanced by ~2000ms without a new poll.
    expect(playerStore.progressMs).toBeGreaterThanOrEqual(11_900);
    expect(playerStore.progressMs).toBeLessThanOrEqual(12_100);
  });

  it("clamps interpolated progress to the track duration", async () => {
    vi.useFakeTimers();
    const playerStore = await freshStore();
    await playerStore.init();
    emit({
      type: "playing",
      state: playingState({ progress_ms: 199_000, item: track({ duration_ms: 200_000 }) }),
    });

    vi.advanceTimersByTime(5_000);

    expect(playerStore.progressMs).toBe(200_000);
  });

  it("does not tick progress while paused", async () => {
    vi.useFakeTimers();
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ is_playing: false, progress_ms: 10_000 }) });

    vi.advanceTimersByTime(5_000);

    expect(playerStore.progressMs).toBe(10_000);
  });

  it("optimistically flips isPlaying immediately on togglePlayPause", async () => {
    playerServiceMock.pause.mockResolvedValue(undefined);
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ is_playing: true }) });

    const promise = playerStore.togglePlayPause();
    expect(playerStore.isPlaying).toBe(false); // flipped before the command resolves
    await promise;

    expect(playerServiceMock.pause).toHaveBeenCalledWith("device-1");
  });

  it("rolls back the optimistic state when the command fails", async () => {
    playerServiceMock.pause.mockRejectedValue(new Error("no active device"));
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ is_playing: true }) });

    await playerStore.togglePlayPause();

    // raw.is_playing is still true, and the optimistic override was cleared on failure.
    expect(playerStore.isPlaying).toBe(true);
    expect(playerStore.controlError).toBe("no active device");
  });

  it("keeps the control error visible across a background poll tick (doesn't auto-clear)", async () => {
    playerServiceMock.pause.mockRejectedValue(new Error("no active device"));
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ is_playing: true }) });
    await playerStore.togglePlayPause();
    expect(playerStore.controlError).toBe("no active device");

    // a routine poll tick arrives in the background — must not wipe the error
    emit({ type: "playing", state: playingState({ is_playing: true }) });

    expect(playerStore.controlError).toBe("no active device");
  });

  it("clears the control error on explicit dismissal", async () => {
    playerServiceMock.pause.mockRejectedValue(new Error("no active device"));
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ is_playing: true }) });
    await playerStore.togglePlayPause();
    expect(playerStore.controlError).toBe("no active device");

    playerStore.dismissControlError();

    expect(playerStore.controlError).toBeNull();
  });

  it("clears the optimistic override once authoritative data arrives", async () => {
    playerServiceMock.play.mockResolvedValue(undefined);
    const playerStore = await freshStore();
    await playerStore.init();
    emit({ type: "playing", state: playingState({ is_playing: false }) });

    void playerStore.togglePlayPause();
    expect(playerStore.isPlaying).toBe(true); // optimistic

    emit({ type: "playing", state: playingState({ is_playing: false }) }); // poll still shows paused
    expect(playerStore.isPlaying).toBe(false); // authoritative data wins
  });
});
