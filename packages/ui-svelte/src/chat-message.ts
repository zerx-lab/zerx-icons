import type { ChatMessageOptions } from "@zerx-ui/core/chat-message";
import type { ThumbnailFile } from "@zerx-ui/core/file-thumbnail";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { default as ChatMessage } from "./ChatMessage.svelte";
export type { ChatMessageFrom, ChatMessageSize } from "@zerx-ui/core/chat-message";

export type ChatMessageProps = HTMLAttributes<HTMLDivElement> &
  ChatMessageOptions & {
    files?: readonly ThumbnailFile[];
    time?: string | Snippet;
    actions?: Snippet;
    ref?: HTMLDivElement | null;
  };
