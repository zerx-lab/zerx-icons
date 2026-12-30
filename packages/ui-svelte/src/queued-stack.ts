import type { InputMessageSize, QueuedMessage } from "@zerx-ui/core/input-message";
import type { HTMLAttributes } from "svelte/elements";

export { default as QueuedStack } from "./QueuedStack.svelte";
export { queuedStackHeight } from "@zerx-ui/core/queued-stack";

export type QueuedStackProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> & {
  queue: QueuedMessage[];
  onQueueChange?: (queue: QueuedMessage[]) => void;
  onEdit?: (item: QueuedMessage) => void;
  onRemove?: (item: QueuedMessage) => void;
  bottom?: number;
  morphToMessage?: boolean;
  size?: InputMessageSize;
  ref?: HTMLDivElement | null;
};
