import type { KbdGroupOptions, KbdTone } from "@zerx-ui/core/kbd";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { default as Kbd } from "./Kbd.svelte";
export { default as KbdGroup } from "./KbdGroup.svelte";
export { default as ShortcutPlatform } from "./ShortcutPlatform.svelte";
export { useKeyboardShortcut, type KeyboardShortcutSettings } from "./shortcut.svelte";
export type { KbdTone };

export type KbdProps = HTMLAttributes<HTMLElement> & {
  tone?: KbdTone;
  ref?: HTMLElement | null;
};

export type KbdGroupProps = Omit<HTMLAttributes<HTMLSpanElement>, "children"> & {
  keys: KbdGroupOptions["keys"];
  tone?: KbdTone;
  ref?: HTMLSpanElement | null;
};

export interface ShortcutPlatformProps {
  /** 服务端渲染时按哪个平台显示;不传按 Mac。 */
  mac?: boolean;
  children?: Snippet;
}
