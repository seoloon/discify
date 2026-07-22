/**
 * Svelte action for a `<div class="clip"><span>text</span></div>` pair:
 * measures whether the inner content overflows the outer box and, if so,
 * toggles `.is-overflowing` and sets `--marquee-shift` to the exact pixel
 * distance the inner element needs to translate to reveal the tail end.
 */
export function marqueeClip(node: HTMLElement) {
  function check() {
    // Compare the *inner* span's natural width against the outer box, not
    // node.scrollWidth itself. The "not overflowing yet" CSS state gives the
    // inner span `max-width: 100%`, which caps its own laid-out box to the
    // container's width — so node.scrollWidth (driven by that capped child
    // box) always equals node.clientWidth, and overflow never gets
    // detected. A child's scrollWidth is unaffected by its own max-width/
    // overflow, so it still reports the true, untruncated content width.
    const inner = node.firstElementChild as HTMLElement | null;
    if (!inner) return;
    const overflow = inner.scrollWidth - node.clientWidth;
    const overflowing = overflow > 1;
    node.classList.toggle("is-overflowing", overflowing);
    if (overflowing) {
      node.style.setProperty("--marquee-shift", `-${overflow + 12}px`);
    }
  }

  check();
  const ro = new ResizeObserver(check);
  ro.observe(node);

  return {
    update: check,
    destroy() {
      ro.disconnect();
    },
  };
}
