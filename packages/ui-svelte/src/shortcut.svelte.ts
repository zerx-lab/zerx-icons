import type { Behavior } from "@zerx-ui/core/behavior";
import { isMacPlatform, keyboardShortcutBehavior, type KeyboardShortcutOptions } from "@zerx-ui/core/kbd";
import { untrack } from "svelte";
import { shortcutPlatformContext } from "./context";

export type KeyboardShortcutSettings = Pick<KeyboardShortcutOptions, "enabled" | "scope" | "repeat">;

/**
 * 监听与 `KbdGroup` 相同写法的组合键,在组件初始化时调用。
 * 要随状态变化的 `shortcut` 与 `options` 传函数。
 */
export function useKeyboardShortcut(
  shortcut: string | null | (() => string | null),
  handler: (event: KeyboardEvent) => void,
  options: KeyboardShortcutSettings | (() => KeyboardShortcutSettings) = {},
): void {
  let instance: Behavior<KeyboardShortcutOptions> | undefined;
  $effect(() => {
    const next: KeyboardShortcutOptions = {
      ...(typeof options === "function" ? options() : options),
      shortcut: typeof shortcut === "function" ? shortcut() : shortcut,
      handler,
    };
    untrack(() => {
      if (instance) instance.update(next);
      else instance = keyboardShortcutBehavior(window, next);
    });
  });
  $effect(() => () => instance?.destroy());
}

/**
 * 键帽按哪个平台画:服务端与水合时用 `ShortcutPlatform` 的 `mac`(默认 Mac),
 * 挂载后按实际平台。在组件初始化时调用。
 */
export function useMacPlatform(): { readonly current: boolean } {
  const fallback = shortcutPlatformContext.get();
  let mounted = $state(false);
  $effect(() => {
    mounted = true;
  });
  return {
    get current() {
      return mounted ? isMacPlatform() : (fallback?.() ?? true);
    },
  };
}
