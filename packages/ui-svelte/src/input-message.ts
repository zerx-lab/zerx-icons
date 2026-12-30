import type { InputMessageSize, InputMessageStatus, QueuedMessage } from "@zerx-ui/core/input-message";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";
import type { ButtonProps } from "./button";

export { default as InputMessage } from "./InputMessage.svelte";
export { default as InputMessageAttach } from "./InputMessageAttach.svelte";
export type { InputMessageSize, InputMessageStatus, QueuedMessage } from "@zerx-ui/core/input-message";

export type InputMessageProps = Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onchange" | "children"> & {
  size?: InputMessageSize;
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  onSend?: (value: string, files: File[], meta?: { queuedId?: string }) => void;
  placeholder?: string;
  label?: string;
  leftSlot?: Snippet;
  rightSlot?: Snippet;
  disabled?: boolean;
  minRows?: number;
  maxRows?: number;
  clickToFocus?: boolean;
  sendLabel?: string;
  files?: File[];
  defaultFiles?: File[];
  onFilesChange?: (files: File[]) => void;
  accept?: string;
  maxFiles?: number;
  filePreviewSize?: number;
  status?: InputMessageStatus;
  onStop?: () => void;
  queue?: QueuedMessage[];
  defaultQueue?: QueuedMessage[];
  onQueueChange?: (queue: QueuedMessage[]) => void;
  showQueue?: boolean;
  history?: readonly string[];
  placeholderSuggestion?: string;
  suggestions?: readonly string[];
  ref?: HTMLDivElement | null;
};

export type InputMessageAttachProps = Omit<ButtonProps, "variant" | "size" | "label" | "href"> & {
  accept?: string;
  label?: string;
};
