<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { PhysicalPosition } from "@tauri-apps/api/dpi";
  import { playerStore } from "../stores/playerStore.svelte";
  import { windowStore } from "../stores/windowStore.svelte";
  import { appearanceStore } from "../stores/appearanceStore.svelte";
  import { paletteStore } from "../stores/paletteStore.svelte";
  import { applyAppearance } from "../features/appearance/applyAppearance";
  import { setWidgetSize } from "../features/widget/windowService";
  import NowPlaying from "../features/player/NowPlaying.svelte";

  let rootEl: HTMLElement;

  // Mirrors storage::settings::SIZE_SCALE_RANGE on the backend.
  const SIZE_SCALE_MIN = 0.75;
  const SIZE_SCALE_MAX = 1.75;

  type Corner = "nw" | "ne" | "sw" | "se";
  const CORNERS: Corner[] = ["nw", "ne", "sw", "se"];

  // Dragging is implemented entirely ourselves (pointer capture + explicit
  // setPosition calls) instead of relying on Tauri's built-in
  // data-tauri-drag-region/start_dragging, which invokes the OS's native
  // title-bar-drag modal loop — that path never actually moved the window
  // in testing (even after fixing a missing permission for it), and gives
  // no visibility into why. This version is fully under our control: no
  // native modal loop, no attribute-detection edge cases, just mouse delta
  // -> window position, scaled for DPI.
  let dragState: { startScreenX: number; startScreenY: number; startWinX: number; startWinY: number } | null = null;

  function isInteractive(el: EventTarget | null): boolean {
    if (!(el instanceof HTMLElement)) return false;
    return el.closest("button, input, a, select, textarea, [role='button']") !== null;
  }

  async function handlePointerDown(e: PointerEvent) {
    if (windowStore.locked) return;
    if (e.button !== 0) return;
    if (isInteractive(e.target)) return;

    const win = getCurrentWindow();
    const pos = await win.outerPosition();
    const scale = window.devicePixelRatio || 1;
    dragState = {
      startScreenX: e.screenX * scale,
      startScreenY: e.screenY * scale,
      startWinX: pos.x,
      startWinY: pos.y,
    };
    rootEl.setPointerCapture(e.pointerId);
  }

  function handlePointerMove(e: PointerEvent) {
    if (!dragState) return;
    const scale = window.devicePixelRatio || 1;
    const dx = e.screenX * scale - dragState.startScreenX;
    const dy = e.screenY * scale - dragState.startScreenY;
    void getCurrentWindow().setPosition(
      new PhysicalPosition(Math.round(dragState.startWinX + dx), Math.round(dragState.startWinY + dy)),
    );
  }

  function handlePointerUp(e: PointerEvent) {
    if (!dragState) return;
    dragState = null;
    try {
      rootEl.releasePointerCapture(e.pointerId);
    } catch {
      // capture may already be released (e.g. pointercancel fired first)
    }
  }

  // Corner resize: uniform scale only, no independent-axis edge resize —
  // stretching a single dimension would distort a layout preset's fixed
  // proportions (album art size, panel ratios, etc). Grabbing a corner
  // scales from the *opposite* corner, which stays visually fixed, exactly
  // like the move-drag above: pointer capture + explicit setPosition/
  // setSize calls, no native OS resize involved (disabled entirely, see
  // tauri.conf.json + window/widget.rs::init).
  let resizeState: {
    corner: Corner;
    anchorPhysX: number;
    anchorPhysY: number;
    baseLogicalWidth: number;
    baseLogicalHeight: number;
    basePhysDiagonal: number;
    dpr: number;
    lastScale: number;
  } | null = null;

  async function handleResizePointerDown(e: PointerEvent, corner: Corner) {
    if (windowStore.locked || !windowStore.resizable) return;
    if (e.button !== 0) return;
    e.stopPropagation();

    // Capture the target and set pointer capture synchronously, before any
    // `await` — `e.currentTarget` is nulled out by the browser once the
    // event finishes dispatching, so using it after an `await` silently
    // fails (throws, uncaught, inside this async handler). That left
    // resizeState assigned below but pointer capture never actually
    // established: the corner div stopped receiving pointermove the
    // instant the cursor moved off its 14px hit box, so pointerup never
    // fired either, and resizeState stayed a stale "zombie" — reawakened by
    // any later stray pointermove over that corner (e.g. just hovering it
    // again) using the old anchor, snapping the window back and distorting
    // its size. The existing move-drag above avoids this same trap by
    // capturing on the stable `rootEl` reference instead of `e.currentTarget`.
    const target = e.currentTarget as HTMLElement;
    target.setPointerCapture(e.pointerId);

    const win = getCurrentWindow();
    const pos = await win.outerPosition();
    const dpr = window.devicePixelRatio || 1;
    const baseLogicalWidth = layout.windowSize.width;
    const baseLogicalHeight = layout.windowSize.height;
    const basePhysWidth = baseLogicalWidth * dpr * windowStore.sizeScale;
    const basePhysHeight = baseLogicalHeight * dpr * windowStore.sizeScale;

    // The anchor is the corner opposite the one grabbed — it must stay put.
    const anchorPhysX = corner === "nw" || corner === "sw" ? pos.x + basePhysWidth : pos.x;
    const anchorPhysY = corner === "nw" || corner === "ne" ? pos.y + basePhysHeight : pos.y;

    resizeState = {
      corner,
      anchorPhysX,
      anchorPhysY,
      baseLogicalWidth,
      baseLogicalHeight,
      basePhysDiagonal: Math.hypot(baseLogicalWidth * dpr, baseLogicalHeight * dpr),
      dpr,
      lastScale: windowStore.sizeScale,
    };
  }

  function handleResizePointerMove(e: PointerEvent) {
    if (!resizeState) return;
    const { corner, anchorPhysX, anchorPhysY, baseLogicalWidth, baseLogicalHeight, basePhysDiagonal, dpr } =
      resizeState;

    const pointerPhysX = e.screenX * dpr;
    const pointerPhysY = e.screenY * dpr;
    const distance = Math.hypot(pointerPhysX - anchorPhysX, pointerPhysY - anchorPhysY);
    const scale = Math.min(SIZE_SCALE_MAX, Math.max(SIZE_SCALE_MIN, distance / basePhysDiagonal));
    resizeState.lastScale = scale;
    liveSizeScale = scale;

    const newLogicalWidth = Math.round(baseLogicalWidth * scale);
    const newLogicalHeight = Math.round(baseLogicalHeight * scale);
    const newPhysWidth = newLogicalWidth * dpr;
    const newPhysHeight = newLogicalHeight * dpr;

    const newX = corner === "nw" || corner === "sw" ? anchorPhysX - newPhysWidth : anchorPhysX;
    const newY = corner === "nw" || corner === "ne" ? anchorPhysY - newPhysHeight : anchorPhysY;

    void getCurrentWindow().setPosition(new PhysicalPosition(Math.round(newX), Math.round(newY)));
    setWidgetSize(newLogicalWidth, newLogicalHeight).catch((e) => {
      console.error("Échec du redimensionnement du widget :", e);
    });
  }

  function handleResizePointerUp(e: PointerEvent) {
    if (!resizeState) return;
    const finalScale = resizeState.lastScale;
    resizeState = null;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {
      // capture may already be released (e.g. pointercancel fired first)
    }
    liveSizeScale = null;
    void windowStore.setSizeScale(finalScale);
  }

  // During a drag, the window is resized live (above) but windowStore.sizeScale
  // only updates once the drag ends and the final value is persisted — without
  // this, the visual transform (effectiveScale below) would lag a whole drag
  // behind the actual window size. Mirrors resizeState.lastScale live, cleared
  // back to null on release so the persisted store value takes back over.
  let liveSizeScale = $state<number | null>(null);
  let effectiveScale = $derived(liveSizeScale ?? windowStore.sizeScale);

  let appearance = $derived(appearanceStore.settings);
  let layout = $derived(appearanceStore.layout);
  // macOS/Shell/Discord layouts render their own full-bleed card (window
  // chrome, terminal, status card) rather than sitting on the outer
  // widget's padded background — give them the whole area to themselves.
  let isChromeLayout = $derived(["macos", "shell", "discord"].includes(layout.id));
  let albumArtUrl = $derived(playerStore.raw?.item?.album.images[0]?.url ?? null);

  $effect(() => {
    void paletteStore.syncForUrl(appearance.magic_colors ? albumArtUrl : null);
  });

  $effect(() => {
    if (rootEl) applyAppearance(rootEl, appearance, paletteStore.current);
  });

  // The window otherwise stays stuck at whatever size it happened to be —
  // resize it to fit whenever the layout template changes, or once the
  // persisted size scale finishes loading (it starts at 1 and is corrected
  // shortly after mount by windowStore.init()).
  let lastAppliedKey: string | null = null;
  $effect(() => {
    const scale = windowStore.sizeScale;
    const key = `${layout.id}:${scale}`;
    if (key !== lastAppliedKey) {
      lastAppliedKey = key;
      setWidgetSize(Math.round(layout.windowSize.width * scale), Math.round(layout.windowSize.height * scale)).catch(
        (e) => {
          console.error("Échec du redimensionnement du widget :", e);
        },
      );
    }
  });

  // Mirrors the fade+scale-down/up the backend's hide-on-pause automation
  // plays before/after the native window actually hides or reappears (see
  // `spotify::playback::VISIBILITY_EVENT` — its `REVEAL_ANIM` duration must
  // match the CSS transition below), so the widget eases in and out instead
  // of instantly popping.
  let revealPhase = $state<"visible" | "hidden">("visible");
  let unlistenVisibility: UnlistenFn | null = null;

  onMount(() => {
    void playerStore.init();
    void windowStore.init();
    void appearanceStore.init();
    void listen<{ type: "hiding" | "shown" }>("widget://visibility", (e) => {
      revealPhase = e.payload.type === "hiding" ? "hidden" : "visible";
    }).then((fn) => {
      unlistenVisibility = fn;
    });
  });

  onDestroy(() => {
    playerStore.dispose();
    windowStore.dispose();
    appearanceStore.dispose();
    unlistenVisibility?.();
  });

  let copiedError = $state(false);

  async function copyAndDismissError() {
    if (!playerStore.controlError) return;
    try {
      await navigator.clipboard.writeText(playerStore.controlError);
      copiedError = true;
    } catch {
      // clipboard access can fail silently in some webview contexts; the
      // text is still visible on screen either way
    }
    setTimeout(() => {
      copiedError = false;
      playerStore.dismissControlError();
    }, 900);
  }
</script>

<main
  bind:this={rootEl}
  class="viewport"
  class:locked={windowStore.locked}
  class:reveal-hidden={revealPhase === "hidden"}
  onpointerdown={handlePointerDown}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerUp}
  onpointercancel={handlePointerUp}
>
  {#if windowStore.resizable && !windowStore.locked}
    {#each CORNERS as corner (corner)}
      <!-- Mouse-only drag handle, same rationale as the whole-widget
           drag-to-move above: no sensible ARIA role or keyboard equivalent
           for a pointer-based corner resize. -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="resize-handle {corner}"
        onpointerdown={(e) => handleResizePointerDown(e, corner)}
        onpointermove={handleResizePointerMove}
        onpointerup={handleResizePointerUp}
        onpointercancel={handleResizePointerUp}
      ></div>
    {/each}
  {/if}

  <!--
    Fixed at the layout's *native* pixel size and scaled visually via
    `transform` — never resized/reflowed by CSS itself. A resize that instead
    let the window grow and relied on flexbox to redistribute the extra space
    only stretched whatever happened to have flex-grow (usually nothing),
    leaving dead blank gaps and fixed-px elements (album art, fonts, padding)
    unchanged — "half-working" resize, width looking fine (stretches via
    align-items:stretch) while height visibly didn't. A transform scales
    every pixel of the preset uniformly, so the preset's exact look is
    preserved at any size — this IS the "locked ratio" the corner-resize
    feature is for. The actual OS window is still resized to
    nativeSize*scale (below/effect) so this transformed box exactly fills it.
  -->
  <div
    class="widget"
    class:chrome={isChromeLayout}
    style={`width: ${layout.windowSize.width}px; height: ${layout.windowSize.height}px; transform: scale(${effectiveScale});`}
  >
    {#if playerStore.controlError}
      <button class="error-banner" onclick={copyAndDismissError} title="Cliquer pour copier, puis fermer">
        <span class="error-text">{playerStore.controlError}</span>
        <span class="error-action">{copiedError ? "Copié ✓" : "Copier ✕"}</span>
      </button>
    {/if}

    {#if playerStore.status === "playing" || playerStore.status === "paused"}
      <NowPlaying />
    {:else if playerStore.status === "idle"}
      <p class="hint">Aucune lecture en cours sur Spotify.</p>
    {:else if playerStore.status === "error"}
      <p class="hint error">{playerStore.errorMessage}</p>
    {:else}
      <p class="hint">En attente de connexion Spotify…</p>
    {/if}
  </div>
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
  }

  /* #app (index.html's mount point) needs an explicit height too — a
     percentage height only resolves against a containing block that itself
     has a definite height, otherwise it degrades to `auto`. That never
     mattered before: .widget used to be the top-level element with its
     actual content in normal flow, so its "auto" height still matched its
     content. Now .viewport is the top-level element and its only children
     (.widget, the resize handles) are position:absolute — excluded from
     normal-flow content sizing — so with an indeterminate ancestor chain,
     .viewport's height:100% collapsed to 0 and overflow:hidden made
     everything invisible. */
  :global(#app) {
    width: 100%;
    height: 100%;
  }

  .viewport {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    -webkit-user-select: none;
    user-select: none;
    touch-action: none;
    cursor: grab;
    opacity: 1;
    transform: scale(1);
    /* Must match spotify::playback::REVEAL_ANIM on the backend. */
    transition: opacity 240ms ease, transform 240ms ease;
  }

  /* Applied right before the backend hides the window on pause, and cleared
     right after it shows it back — see the `widget://visibility` listener. */
  .viewport.reveal-hidden {
    opacity: 0;
    transform: scale(0.85);
  }

  .viewport:active {
    cursor: grabbing;
  }

  .viewport.locked {
    cursor: default;
  }

  .widget {
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: top left;
    display: flex;
    flex-direction: column;
    font-family: system-ui, sans-serif;
    color: var(--discify-text-primary, #fff);
    background: var(--discify-bg, rgba(20, 20, 24, 0.96));
    border-radius: 12px;
    padding: 10px 14px;
    box-sizing: border-box;
    transition: background-color 0.3s ease;
    overflow: hidden;
  }

  .widget.chrome {
    padding: 0;
    background: transparent;
  }

  .hint {
    margin: 0;
    padding: 10px 14px;
    box-sizing: border-box;
    opacity: 0.6;
    font-size: 0.85rem;
    color: var(--discify-text-secondary, inherit);
  }

  .hint.error {
    color: #ff8a8a;
    opacity: 0.9;
  }

  .resize-handle {
    position: absolute;
    width: 14px;
    height: 14px;
    z-index: 10;
    touch-action: none;
  }

  .resize-handle.nw {
    top: 0;
    left: 0;
    cursor: nwse-resize;
  }

  .resize-handle.ne {
    top: 0;
    right: 0;
    cursor: nesw-resize;
  }

  .resize-handle.sw {
    bottom: 0;
    left: 0;
    cursor: nesw-resize;
  }

  .resize-handle.se {
    bottom: 0;
    right: 0;
    cursor: nwse-resize;
  }

  .error-banner {
    position: absolute;
    top: 4px;
    left: 8px;
    right: 8px;
    display: flex;
    align-items: center;
    gap: 6px;
    background: rgba(226, 33, 52, 0.94);
    color: #fff;
    font: inherit;
    font-size: 0.68rem;
    padding: 4px 6px 4px 8px;
    border: none;
    border-radius: 6px;
    z-index: 5;
    cursor: pointer;
    text-align: left;
  }

  .error-text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .error-action {
    flex-shrink: 0;
    opacity: 0.85;
    font-size: 0.62rem;
    background: rgba(255, 255, 255, 0.18);
    padding: 1px 5px;
    border-radius: 4px;
  }
</style>
