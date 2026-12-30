import { cx } from "@zerx-ui/core/attrs";
import { chevronDown, close, cornerDownLeft, pencil } from "@zerx-ui/core/glyphs";
import { queuedMessageText, type InputMessageSize, type QueuedMessage } from "@zerx-ui/core/input-message";
import {
  queuedCardAttrs,
  queuedStackAttrs,
  queuedStackBehavior,
  queuedStackLabel,
} from "@zerx-ui/core/queued-stack";
import { For, Index, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { FileThumbnail } from "./file-thumbnail.tsx";
import { Icon } from "./icon.tsx";
import { createExiting } from "./list.ts";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/queued-stack.css";

export { queuedStackHeight } from "@zerx-ui/core/queued-stack";

const queuedKey = (item: QueuedMessage) => item.id;

export type QueuedStackProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "style"> & {
  queue: QueuedMessage[];
  onQueueChange?: (queue: QueuedMessage[]) => void;
  onEdit?: (item: QueuedMessage) => void;
  onRemove?: (item: QueuedMessage) => void;
  bottom?: number;
  morphToMessage?: boolean;
  size?: InputMessageSize;
  style?: JSX.CSSProperties;
};

function Card(props: { item: QueuedMessage; index: number; count: number; exiting: boolean }): JSX.Element {
  const text = () => queuedMessageText(props.item);
  return (
    <div
      {...domAttrs(queuedCardAttrs({ item: props.item, index: props.index, count: props.count }))}
      data-exiting={props.exiting ? "" : undefined}
    >
      <Show when={props.item.files.length > 0}>
        <span data-part="card-files">
          <Index each={props.item.files.slice(0, 3)}>{(file) => <FileThumbnail file={file()} />}</Index>
          <Show when={props.item.files.length > 3}>
            <span data-part="more">+{props.item.files.length - 3}</span>
          </Show>
        </span>
      </Show>
      <span data-part="card-text" dir="auto">
        {text()}
      </span>
      <span data-part="card-actions">
        <Tooltip content="Edit" side="top">
          <button type="button" data-part="card-edit" aria-label={`Edit queued message: ${text()}`}>
            <Icon glyph={pencil} />
          </button>
        </Tooltip>
        <Tooltip content="Remove" side="top">
          <button type="button" data-part="card-remove" aria-label={`Remove queued message: ${text()}`}>
            <Icon glyph={close} />
          </button>
        </Tooltip>
      </span>
    </div>
  );
}

export function QueuedStack(props: QueuedStackProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "queue",
    "onQueueChange",
    "onEdit",
    "onRemove",
    "bottom",
    "morphToMessage",
    "size",
    "class",
    "style",
    "ref",
  ]);
  const list = createExiting(() => local.queue, queuedKey);
  const behavior = createBehavior(queuedStackBehavior, () => {
    // 退场的卡片移除后也要重新排版。
    void list.keys();
    return {
      queue: local.queue,
      onQueueChange: local.onQueueChange,
      onEdit: local.onEdit,
      onRemove: local.onRemove,
      morphToMessage: local.morphToMessage,
      onExitComplete: list.remove,
    };
  });
  const count = () => local.queue.length;

  return (
    <div
      {...rest}
      {...domAttrs(queuedStackAttrs({ size: local.size }))}
      class={cx("zx-queued-stack", local.class)}
      style={{ "inset-block-end": `${local.bottom ?? 0}px`, ...local.style }}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <TooltipGroup>
        <div data-part="stack">
          <div data-part="slot">
            <span data-part="total" aria-hidden="true">
              {count()}
            </span>
            <Tooltip content={queuedStackLabel(count())} side="left">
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
          <For each={list.keys()}>
            {(key) => {
              const entry = list.entry(key);
              return (
                <Card item={entry().item} index={list.position(key)} count={count()} exiting={entry().exiting} />
              );
            }}
          </For>
        </div>
      </TooltipGroup>
    </div>
  );
}
