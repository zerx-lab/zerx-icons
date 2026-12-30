import { nextTick, watch } from "vue";

/**
 * Vue 按 key 重排时可能搬动焦点所在的节点,浏览器随即丢掉焦点:`source` 变化引起的补丁之后放回去。
 * 在 `setup` 里调用。
 */
export function useKeptFocus(source: () => unknown): void {
  watch(source, () => {
    const focused = document.activeElement;
    if (!(focused instanceof HTMLElement) || focused === document.body) return;
    void nextTick(() => {
      if (focused.isConnected && document.activeElement === document.body) focused.focus({ preventScroll: true });
    });
  });
}
