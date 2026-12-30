import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-message.css";
import { cx } from "@zerx-ui/core/attrs";
import { arrowDown, arrowUp, close, cornerDownLeft, image, plus } from "@zerx-ui/core/glyphs";
import {
  inputMessageAttrs,
  inputMessageBehavior,
  inputMessageFileEnter,
  inputMessageFileKey,
  inputMessagePlaceholder,
  inputMessageSend,
  queuedMessageText,
  queuedRowAttrs,
  queuedRowEnter,
  type InputMessageSize,
  type InputMessageStatus,
  type QueuedMessage,
} from "@zerx-ui/core/input-message";
import * as layout from "@zerx-ui/core/primitives/layout";
import * as swap from "@zerx-ui/core/primitives/swap";
import { useId, useState, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { FileThumbnail } from "./file-thumbnail.tsx";
import { Icon } from "./icon.tsx";
import { useExiting } from "./list.ts";
import { SurfaceContext } from "./surface.ts";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

export type { InputMessageSize, InputMessageStatus, QueuedMessage } from "@zerx-ui/core/input-message";

const NO_FILES: File[] = [];
const NO_QUEUE: QueuedMessage[] = [];
const queuedKey = (item: QueuedMessage) => item.id;
const FILE_LIST = { items: '[data-part="file"]' };
const QUEUE_LIST = { items: '[data-part="queue-row"]' };

export interface InputMessageProps
  extends Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onChange" | "children"> {
  size?: InputMessageSize;
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  onSend?: (value: string, files: File[], meta?: { queuedId?: string }) => void;
  placeholder?: string;
  label?: string;
  leftSlot?: ReactNode;
  rightSlot?: ReactNode;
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
  ref?: Ref<HTMLDivElement>;
}

function QueueRow({
  entry,
  index,
  count,
  onExited,
}: {
  entry: layout.ListEntry<QueuedMessage>;
  index: number;
  count: number;
  onExited: (key: string) => void;
}): ReactNode {
  const [ref] = useBehavior(layout.itemBehavior, {
    ...queuedRowEnter,
    exiting: entry.exiting,
    onExitComplete: () => onExited(entry.key),
  });
  const { item } = entry;
  const text = queuedMessageText(item);
  return (
    <div {...reactProps(queuedRowAttrs({ item, index, count }))} ref={ref}>
      {item.files.length > 0 && (
        <span data-part="queue-files">
          <Icon glyph={image} />
          {item.text && item.files.length}
        </span>
      )}
      <span data-part="queue-text" dir="auto">
        {text}
      </span>
      <button type="button" data-part="queue-remove" aria-label={`Remove queued message: ${text}`}>
        <Icon glyph={close} strokeWidth={2} />
      </button>
    </div>
  );
}

function Queue({
  entries,
  count,
  onExited,
}: {
  entries: readonly layout.ListEntry<QueuedMessage>[];
  count: number;
  onExited: (key: string) => void;
}): ReactNode {
  const [regionRef] = useBehavior(layout.regionBehavior, { open: count > 0 });
  const [listRef] = useBehavior(layout.behavior, QUEUE_LIST);
  let index = 0;
  return (
    <div data-part="queue" ref={regionRef}>
      <div data-part="region-content">
        <div data-part="queue-list" data-zx-layout="" ref={listRef}>
          {entries.map((entry) => (
            <QueueRow
              key={entry.key}
              entry={entry}
              index={entry.exiting ? index : index++}
              count={count}
              onExited={onExited}
            />
          ))}
        </div>
      </div>
    </div>
  );
}

function AttachedFile({
  entry,
  size,
  onExited,
}: {
  entry: layout.ListEntry<File>;
  size: number;
  onExited: (key: string) => void;
}): ReactNode {
  const [ref] = useBehavior(layout.itemBehavior, {
    ...inputMessageFileEnter,
    exiting: entry.exiting,
    onExitComplete: () => onExited(entry.key),
  });
  return (
    <div data-part="file" data-key={entry.key} ref={ref}>
      <FileThumbnail file={entry.item} size={size} />
      <Tooltip content="Remove" side="top">
        <button type="button" data-part="file-remove" aria-label={`Remove ${entry.item.name}`}>
          <Icon glyph={close} strokeWidth={2} />
        </button>
      </Tooltip>
    </div>
  );
}

function Attachments({ files, size }: { files: File[]; size: number }): ReactNode {
  const [entries, remove] = useExiting(files, inputMessageFileKey);
  const [regionRef] = useBehavior(layout.regionBehavior, { open: files.length > 0 });
  const [listRef] = useBehavior(layout.behavior, FILE_LIST);
  return (
    <div data-part="attachments" ref={regionRef}>
      <div data-part="region-content">
        <TooltipGroup>
          <div data-part="file-list" data-zx-layout="" ref={listRef}>
            {entries.map((entry) => (
              <AttachedFile key={entry.key} entry={entry} size={size} onExited={remove} />
            ))}
          </div>
        </TooltipGroup>
      </div>
    </div>
  );
}

function Suggestions({ items, open }: { items: readonly string[]; open: boolean }): ReactNode {
  const id = useId();
  const [regionRef] = useBehavior(layout.regionBehavior, { open, fade: false });
  return (
    <div data-part="suggestions" ref={regionRef}>
      <div data-part="region-content">
        <div data-part="listbox" role="listbox" aria-label="Suggested prompts">
          <div data-part="highlight" aria-hidden="true" />
          {items.map((text, index) => (
            <div key={text} id={`${id}-${index}`} data-part="option" role="option" aria-selected="false" data-zx-item="">
              <span data-part="option-text">{text}</span>
              <span data-part="hint" aria-hidden="true">
                <Icon glyph={cornerDownLeft} data-part="hint-enter" />
                <Icon glyph={arrowDown} data-part="hint-down" />
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

export function InputMessage({
  size,
  value,
  defaultValue = "",
  onValueChange,
  onSend,
  placeholder,
  label = "Message",
  leftSlot,
  rightSlot,
  disabled,
  minRows = 1,
  maxRows = 8,
  clickToFocus = true,
  sendLabel,
  files,
  defaultFiles,
  onFilesChange,
  accept,
  maxFiles,
  filePreviewSize = 80,
  status,
  onStop,
  queue,
  defaultQueue,
  onQueueChange,
  showQueue = true,
  history,
  placeholderSuggestion,
  suggestions,
  className,
  "aria-describedby": describedBy,
  ref,
  ...props
}: InputMessageProps): ReactNode {
  const [draft, setDraft] = useControllable(value, defaultValue, onValueChange);
  const [attached, setAttached] = useControllable(files, defaultFiles ?? NO_FILES, onFilesChange);
  const [waiting, setWaiting] = useControllable(queue, defaultQueue ?? NO_QUEUE, onQueueChange);
  const [dragging, setDragging] = useState(false);
  const attachable = onFilesChange !== undefined || defaultFiles !== undefined;
  const queueable = status !== undefined && (onQueueChange !== undefined || defaultQueue !== undefined);
  const ghostId = useId();

  const [behaviorRef] = useBehavior(inputMessageBehavior, {
    value: draft,
    onValueChange: setDraft,
    files: attached,
    onFilesChange: attachable ? setAttached : undefined,
    queue: waiting,
    onQueueChange: queueable ? setWaiting : undefined,
    status,
    onSend,
    onStop,
    onDraggingChange: setDragging,
    disabled,
    minRows,
    maxRows,
    clickToFocus,
    accept,
    maxFiles,
    history,
    suggestions,
    placeholderSuggestion,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const [swapRef] = useBehavior(swap.behavior, {});
  const [queued, removeQueued] = useExiting(waiting, queuedKey);

  const send = inputMessageSend({
    status,
    value: draft,
    fileCount: attached.length,
    disabled,
    queueable,
    stoppable: onStop !== undefined,
    sendLabel,
  });
  const ghost = Boolean(placeholderSuggestion) && draft === "" && !dragging;
  const stopping = send.mode === "stop";
  const attrs = reactProps(inputMessageAttrs({ size, disabled, clickToFocus }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      {/* 输入框是第 2 层表面,插槽里的弹层在它之上抬高。 */}
      <SurfaceContext value={2}>
        {queueable && showQueue && <Queue entries={queued} count={waiting.length} onExited={removeQueued} />}
        {attachable && <Attachments files={attached} size={filePreviewSize} />}
        <div data-part="field">
          <textarea
            data-part="textarea"
            dir="auto"
            rows={minRows}
            aria-label={label}
            aria-describedby={cx(describedBy, ghost && ghostId) || undefined}
            placeholder={inputMessagePlaceholder({ dragging, ghost, placeholder })}
            value={draft}
            disabled={disabled}
            onChange={(event) => setDraft(event.currentTarget.value)}
          />
          {ghost && (
            <>
              <div data-part="ghost" aria-hidden="true">
                <div data-part="ghost-line">
                  <span data-part="ghost-text">{placeholderSuggestion}</span>
                  <kbd data-part="ghost-key">Tab</kbd>
                </div>
              </div>
              <span data-part="sr" id={ghostId}>
                Suggested prompt: {placeholderSuggestion}. Press Tab to fill it in.
              </span>
            </>
          )}
        </div>
        <div data-part="footer">
          <div data-part="left">{leftSlot}</div>
          <div data-part="right">
            {rightSlot}
            <button type="button" data-part="send" data-mode={send.mode} aria-label={send.label} disabled={send.disabled}>
              <span ref={swapRef} className="zx-swap" data-part="send-icon">
                <span data-part="swap-item" data-active={stopping ? undefined : ""}>
                  <Icon glyph={arrowUp} />
                </span>
                <span data-part="swap-item" data-active={stopping ? "" : undefined}>
                  <span data-part="stop" />
                </span>
              </span>
            </button>
          </div>
        </div>
        {suggestions && suggestions.length > 0 && <Suggestions items={suggestions} open={draft === ""} />}
        {attachable && <input type="file" data-part="file-input" tabIndex={-1} hidden />}
        <span data-part="sr" role="status" aria-live="polite" />
      </SurfaceContext>
    </div>
  );
}

export interface InputMessageAttachProps extends Omit<ButtonProps, "variant" | "size" | "label" | "href"> {
  accept?: string;
  label?: string;
}

export function InputMessageAttach({ accept, label = "Attach files", children, ...props }: InputMessageAttachProps): ReactNode {
  return (
    <Tooltip content={label}>
      <Button {...props} variant="ghost" size="icon-compact" label={label} data-part="attach" data-accept={accept}>
        {children ?? <Icon glyph={plus} />}
      </Button>
    </Tooltip>
  );
}
