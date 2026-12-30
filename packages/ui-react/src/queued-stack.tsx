import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/queued-stack.css";
import { cx } from "@zerx-ui/core/attrs";
import { chevronDown, close, cornerDownLeft, pencil } from "@zerx-ui/core/glyphs";
import { queuedMessageText, type InputMessageSize, type QueuedMessage } from "@zerx-ui/core/input-message";
import {
  queuedCardAttrs,
  queuedStackAttrs,
  queuedStackBehavior,
  queuedStackLabel,
} from "@zerx-ui/core/queued-stack";
import type { HTMLAttributes, ReactNode, Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { FileThumbnail } from "./file-thumbnail.tsx";
import { Icon } from "./icon.tsx";
import { useExiting } from "./list.ts";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

export { queuedStackHeight } from "@zerx-ui/core/queued-stack";

const queuedKey = (item: QueuedMessage) => item.id;

export interface QueuedStackProps extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
  queue: QueuedMessage[];
  onQueueChange?: (queue: QueuedMessage[]) => void;
  onEdit?: (item: QueuedMessage) => void;
  onRemove?: (item: QueuedMessage) => void;
  bottom?: number;
  morphToMessage?: boolean;
  size?: InputMessageSize;
  ref?: Ref<HTMLDivElement>;
}

function Card({
  item,
  index,
  count,
  exiting,
}: {
  item: QueuedMessage;
  index: number;
  count: number;
  exiting: boolean;
}): ReactNode {
  const text = queuedMessageText(item);
  return (
    <div {...reactProps(queuedCardAttrs({ item, index, count }))} data-exiting={exiting ? "" : undefined}>
      {item.files.length > 0 && (
        <span data-part="card-files">
          {item.files.slice(0, 3).map((file, position) => (
            <FileThumbnail key={position} file={file} />
          ))}
          {item.files.length > 3 && <span data-part="more">+{item.files.length - 3}</span>}
        </span>
      )}
      <span data-part="card-text" dir="auto">
        {text}
      </span>
      <span data-part="card-actions">
        <Tooltip content="Edit" side="top">
          <button type="button" data-part="card-edit" aria-label={`Edit queued message: ${text}`}>
            <Icon glyph={pencil} />
          </button>
        </Tooltip>
        <Tooltip content="Remove" side="top">
          <button type="button" data-part="card-remove" aria-label={`Remove queued message: ${text}`}>
            <Icon glyph={close} />
          </button>
        </Tooltip>
      </span>
    </div>
  );
}

export function QueuedStack({
  queue,
  onQueueChange,
  onEdit,
  onRemove,
  bottom = 0,
  morphToMessage,
  size,
  className,
  style,
  ref,
  ...props
}: QueuedStackProps): ReactNode {
  const [entries, remove] = useExiting(queue, queuedKey);
  const [behaviorRef] = useBehavior(queuedStackBehavior, {
    queue,
    onQueueChange,
    onEdit,
    onRemove,
    morphToMessage,
    onExitComplete: remove,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(queuedStackAttrs({ size }));
  const count = queue.length;
  let index = 0;

  return (
    <div
      {...props}
      {...attrs}
      className={cx(attrs.className, className)}
      style={{ insetBlockEnd: bottom, ...style }}
      ref={rootRef}
    >
      <TooltipGroup>
        <div data-part="stack">
          <div data-part="slot">
            <span data-part="total" aria-hidden="true">
              {count}
            </span>
            <Tooltip content={queuedStackLabel(count)} side="left">
              <span data-part="indicator">
                <Icon glyph={cornerDownLeft} strokeWidth={2} />
              </span>
            </Tooltip>
            <Tooltip content="Collapse" side="left">
              <button type="button" data-part="collapse-stack" aria-label="Collapse queued messages">
                <Icon glyph={chevronDown} />
              </button>
            </Tooltip>
          </div>
          {entries.map((entry) => (
            <Card
              key={entry.key}
              item={entry.item}
              index={entry.exiting ? index : index++}
              count={count}
              exiting={entry.exiting}
            />
          ))}
        </div>
      </TooltipGroup>
    </div>
  );
}
