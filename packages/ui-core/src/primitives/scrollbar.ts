/**
 * 覆盖式滚动条:指针在容器上或正在滚动时出现,不占内容宽度。菜单与侧栏内容区共用。
 *
 * `track` 是 `[data-part="scrollbar"]`,里面一个 `[data-part="thumb"]`,是滚动容器 `viewport` 的兄弟;
 * 指针进出按两者的父元素算,父元素要是定位元素。样式在 `styles/base.css` 的 `[data-zx-scrollbar]`。
 * 原生滚动条由使用方在 `pointer: fine` 下藏掉;触屏不显示本条,用系统原生的。
 */
import { frame } from "../motion";
import { part } from "./dom";

export function behavior(track: HTMLElement, viewport: HTMLElement): { destroy(): void } {
  const thumb = part(track, "thumb");
  const host = track.parentElement ?? track;
  const events = new AbortController();
  const { signal } = events;
  let hovering = false;
  let dragging: { y: number; scroll: number } | null = null;
  let hideTimer: number | undefined;
  let cancelFrame: (() => void) | null = null;

  track.setAttribute("data-zx-scrollbar", "");

  function render(): void {
    cancelFrame = null;
    const { scrollTop, scrollHeight, clientHeight } = viewport;
    const overflow = scrollHeight - clientHeight;
    track.toggleAttribute("data-overflow", overflow > 1);
    if (!thumb || overflow <= 1) return;
    const length = track.clientHeight;
    const size = Math.max((clientHeight / scrollHeight) * length, 20);
    thumb.style.height = `${size}px`;
    thumb.style.translate = `0 ${(scrollTop / overflow) * (length - size)}px`;
  }

  function schedule(): void {
    cancelFrame ??= frame(render);
  }

  function show(): void {
    clearTimeout(hideTimer);
    track.setAttribute("data-visible", "");
  }

  function hideLater(): void {
    clearTimeout(hideTimer);
    if (hovering || dragging) return;
    hideTimer = window.setTimeout(() => track.removeAttribute("data-visible"), 160);
  }

  viewport.addEventListener(
    "scroll",
    () => {
      schedule();
      show();
      hideLater();
    },
    { passive: true, signal },
  );
  host.addEventListener(
    "pointerenter",
    (event) => {
      if (event.pointerType === "touch") return;
      hovering = true;
      schedule();
      show();
    },
    { signal },
  );
  host.addEventListener(
    "pointerleave",
    () => {
      hovering = false;
      hideLater();
    },
    { signal },
  );
  track.addEventListener(
    "pointerdown",
    (event) => {
      // 焦点留在原处(菜单里是当前行)。
      event.preventDefault();
      if (event.button !== 0 || !thumb) return;
      if (event.target !== thumb) {
        const toward = event.clientY < thumb.getBoundingClientRect().top ? -1 : 1;
        viewport.scrollBy({ top: toward * viewport.clientHeight });
        return;
      }
      dragging = { y: event.clientY, scroll: viewport.scrollTop };
      thumb.setPointerCapture(event.pointerId);
    },
    { signal },
  );
  track.addEventListener(
    "pointermove",
    (event) => {
      if (!dragging || !thumb) return;
      const room = track.clientHeight - thumb.offsetHeight;
      if (room <= 0) return;
      const overflow = viewport.scrollHeight - viewport.clientHeight;
      viewport.scrollTop = dragging.scroll + ((event.clientY - dragging.y) * overflow) / room;
    },
    { signal },
  );
  track.addEventListener(
    "lostpointercapture",
    () => {
      dragging = null;
      hideLater();
    },
    { signal },
  );

  const resize = new ResizeObserver(schedule);
  resize.observe(viewport);
  for (const child of viewport.children) resize.observe(child);

  return {
    destroy() {
      events.abort();
      resize.disconnect();
      clearTimeout(hideTimer);
      cancelFrame?.();
    },
  };
}
