import type { MessageScrollerOptions } from "@zerx-ui/core/message-scroller";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { default as MessageScroller } from "./MessageScroller.svelte";
export { default as MessageScrollerButton } from "./MessageScrollerButton.svelte";
export { default as MessageScrollerContent } from "./MessageScrollerContent.svelte";
export { default as MessageScrollerItem } from "./MessageScrollerItem.svelte";

/** `bind:this` 拿到的组件实例。 */
export interface MessageScrollerHandle {
  scrollToEnd: () => void;
}

export type MessageScrollerProps = HTMLAttributes<HTMLDivElement> &
  Pick<MessageScrollerOptions, "autoScroll" | "peek" | "onAtEndChange"> & {
    label?: string;
    children?: Snippet;
    ref?: HTMLDivElement | null;
  };

export type MessageScrollerContentProps = HTMLAttributes<HTMLDivElement> & {
  busy?: boolean;
  ref?: HTMLDivElement | null;
};

export type MessageScrollerItemProps = HTMLAttributes<HTMLDivElement> & {
  anchor?: boolean;
  ref?: HTMLDivElement | null;
};

export interface MessageScrollerButtonProps {
  label?: string;
}
