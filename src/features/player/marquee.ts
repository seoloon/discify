/**
 * Svelte action for a `<div class="clip"><span>text</span></div>` pair:
 * measures whether the inner content overflows the outer box and, if so,
 * toggles `.is-overflowing` and sets `--marquee-shift` to the exact pixel
 * distance the inner element needs to translate to reveal the tail end.
 */
export function marqueeClip(node: HTMLElement) {
  function check() {
    const overflow = node.scrollWidth - node.clientWidth;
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
