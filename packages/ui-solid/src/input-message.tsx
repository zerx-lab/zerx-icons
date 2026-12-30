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
import { createMemo, createSignal, createUniqueId, For, Show, splitProps, type JSX } from "solid-js";
import {
  createBehavior,
  createControllable,
  createTextValue,
  domAttrs,
  mergeRefs,
  SurfaceContext,
} from "./adapter.ts";
import { Button, type ButtonProps } from "./button.tsx";
import { FileThumbnail } from "./file-thumbnail.tsx";
import { Icon } from "./icon.tsx";
import { createExiting, type ExitingList } from "./list.ts";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-message.css";

export type { InputMessageSize, InputMessageStatus, QueuedMessage };

const NO_FILES: File[] = [];
const NO_QUEUE: QueuedMessage[] = [];
const queuedKey = (item: QueuedMessage) => item.id;

export type InputMessageProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onChange" | "children"> & {
  size?: InputMessageSize;
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  onSend?: (value: string, files: File[], meta?: { queuedId?: string }) => void;
  placeholder?: string;
  label?: string;
  leftSlot?: JSX.Element;
  rightSlot?: JSX.Element;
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
};

function QueueRow(props: {
  entry: layout.ListEntry<QueuedMessage>;
  index: number;
  count: number;
  onExited: (key: string) => void;
}): JSX.Element {
  const behavior = createBehavior(layout.itemBehavior, () => ({
    ...queuedRowEnter,
    exiting: props.entry.exiting,
    onExitComplete: () => props.onExited(props.entry.key),
  }));
  const text = () => queuedMessageText(props.entry.item);
  return (
    <div
      {...domAttrs(queuedRowAttrs({ item: props.entry.item, index: props.index, count: props.count }))}
      ref={behavior.ref}
    >
      <Show when={props.entry.item.files.length > 0}>
        <span data-part="queue-files">
          <Icon glyph={image} />
          {props.entry.item.text && props.entry.item.files.length}
        </span>
      </Show>
      <span data-part="queue-text" dir="auto">
        {text()}
      </span>
      <button type="button" data-part="queue-remove" aria-label={`Remove queued message: ${text()}`}>
        <Icon glyph={close} strokeWidth={2} />
      </button>
    </div>
  );
}

function Queue(props: { list: ExitingList<QueuedMessage>; count: number }): JSX.Element {
  const region = createBehavior(layout.regionBehavior, () => ({ open: props.count > 0 }));
  const flip = createBehavior(layout.behavior, () => ({ items: '[data-part="queue-row"]' }));
  return (
    <div data-part="queue" ref={region.ref}>
      <div data-part="region-content">
        <div data-part="queue-list" data-zx-layout="" ref={flip.ref}>
          <For each={props.list.keys()}>
            {(key) => {
              const entry = props.list.entry(key);
              return (
                <QueueRow
                  entry={entry()}
                  index={props.list.position(key)}
                  count={props.count}
                  onExited={props.list.remove}
                />
              );
            }}
          </For>
        </div>
      </div>
    </div>
  );
}

function AttachedFile(props: {
  entry: layout.ListEntry<File>;
  size: number;
  onExited: (key: string) => void;
}): JSX.Element {
  const behavior = createBehavior(layout.itemBehavior, () => ({
    ...inputMessageFileEnter,
    exiting: props.entry.exiting,
    onExitComplete: () => props.onExited(props.entry.key),
  }));
  return (
    <div data-part="file" data-key={props.entry.key} ref={behavior.ref}>
      <FileThumbnail file={props.entry.item} size={props.size} />
      <Tooltip content="Remove" side="top">
        <button type="button" data-part="file-remove" aria-label={`Remove ${props.entry.item.name}`}>
          <Icon glyph={close} strokeWidth={2} />
        </button>
      </Tooltip>
    </div>
  );
}

function Attachments(props: { files: File[]; size: number }): JSX.Element {
  const list = createExiting(() => props.files, inputMessageFileKey);
  const region = createBehavior(layout.regionBehavior, () => ({ open: props.files.length > 0 }));
  const flip = createBehavior(layout.behavior, () => ({ items: '[data-part="file"]' }));
  return (
    <div data-part="attachments" ref={region.ref}>
      <div data-part="region-content">
        <TooltipGroup>
          <div data-part="file-list" data-zx-layout="" ref={flip.ref}>
            <For each={list.keys()}>
              {(key) => {
                const entry = list.entry(key);
                return <AttachedFile entry={entry()} size={props.size} onExited={list.remove} />;
              }}
            </For>
          </div>
        </TooltipGroup>
      </div>
    </div>
  );
}

function Suggestions(props: { items: readonly string[]; open: boolean }): JSX.Element {
  const id = createUniqueId();
  const region = createBehavior(layout.regionBehavior, () => ({ open: props.open, fade: false }));
  return (
    <div data-part="suggestions" ref={region.ref}>
      <div data-part="region-content">
        <div data-part="listbox" role="listbox" aria-label="Suggested prompts">
          <div data-part="highlight" aria-hidden="true" />
          <For each={props.items}>
            {(text, index) => (
              <div id={`${id}-${index()}`} data-part="option" role="option" aria-selected="false" data-zx-item="">
                <span data-part="option-text">{text}</span>
                <span data-part="hint" aria-hidden="true">
                  <Icon glyph={cornerDownLeft} data-part="hint-enter" />
                  <Icon glyph={arrowDown} data-part="hint-down" />
                </span>
              </div>
            )}
          </For>
        </div>
      </div>
    </div>
  );
}

export function InputMessage(props: InputMessageProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "size",
    "value",
    "defaultValue",
    "onValueChange",
    "onSend",
    "placeholder",
    "label",
    "leftSlot",
    "rightSlot",
    "disabled",
    "minRows",
    "maxRows",
    "clickToFocus",
    "sendLabel",
    "files",
    "defaultFiles",
    "onFilesChange",
    "accept",
    "maxFiles",
    "filePreviewSize",
    "status",
    "onStop",
    "queue",
    "defaultQueue",
    "onQueueChange",
    "showQueue",
    "history",
    "placeholderSuggestion",
    "suggestions",
    "class",
    "aria-describedby",
    "ref",
  ]);
  const [draft, setDraft] = createControllable(
    () => local.value,
    local.defaultValue ?? "",
    (next) => local.onValueChange?.(next),
  );
  const [attached, setAttached] = createControllable(
    () => local.files,
    local.defaultFiles ?? NO_FILES,
    (next) => local.onFilesChange?.(next),
  );
  const [waiting, setWaiting] = createControllable(
    () => local.queue,
    local.defaultQueue ?? NO_QUEUE,
    (next) => local.onQueueChange?.(next),
  );
  const [dragging, setDragging] = createSignal(false);
  const attachable = () => local.onFilesChange !== undefined || local.defaultFiles !== undefined;
  const queueable = () =>
    local.status !== undefined && (local.onQueueChange !== undefined || local.defaultQueue !== undefined);
  const ghostId = createUniqueId();
  const text = createTextValue(draft, undefined, setDraft);
  const queued = createExiting(waiting, queuedKey);
  const minRows = () => local.minRows ?? 1;

  const behavior = createBehavior(inputMessageBehavior, () => ({
    value: draft(),
    onValueChange: setDraft,
    files: attached(),
    onFilesChange: attachable() ? setAttached : undefined,
    queue: waiting(),
    onQueueChange: queueable() ? setWaiting : undefined,
    status: local.status,
    onSend: local.onSend,
    onStop: local.onStop,
    onDraggingChange: setDragging,
    disabled: local.disabled,
    minRows: minRows(),
    maxRows: local.maxRows ?? 8,
    clickToFocus: local.clickToFocus ?? true,
    accept: local.accept,
    maxFiles: local.maxFiles,
    history: local.history,
    suggestions: local.suggestions,
    placeholderSuggestion: local.placeholderSuggestion,
  }));
  const swapping = createBehavior(swap.behavior, () => ({}));

  const send = createMemo(() =>
    inputMessageSend({
      status: local.status,
      value: draft(),
      fileCount: attached().length,
      disabled: local.disabled,
      queueable: queueable(),
      stoppable: local.onStop !== undefined,
      sendLabel: local.sendLabel,
    }),
  );
  const ghost = () => Boolean(local.placeholderSuggestion) && draft() === "" && !dragging();
  const stopping = () => send().mode === "stop";

  return (
    <div
      {...rest}
      {...domAttrs(
        inputMessageAttrs({ size: local.size, disabled: local.disabled, clickToFocus: local.clickToFocus }),
      )}
      class={cx("zx-input-message", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      {/* 输入框是第 2 层表面,插槽里的弹层在它之上抬高。 */}
      <SurfaceContext.Provider value={() => 2}>
        <Show when={queueable() && (local.showQueue ?? true)}>
          <Queue list={queued} count={waiting().length} />
        </Show>
        <Show when={attachable()}>
          <Attachments files={attached()} size={local.filePreviewSize ?? 80} />
        </Show>
        <div data-part="field">
          <textarea
            data-part="textarea"
            dir="auto"
            rows={minRows()}
            aria-label={local.label ?? "Message"}
            aria-describedby={cx(local["aria-describedby"], ghost() && ghostId) || undefined}
            placeholder={inputMessagePlaceholder({
              dragging: dragging(),
              ghost: ghost(),
              placeholder: local.placeholder,
            })}
            disabled={local.disabled}
            onInput={(event) => text.input(event.currentTarget.value)}
            ref={text.ref}
          >
            {text.initial}
          </textarea>
          <Show when={ghost()}>
            <div data-part="ghost" aria-hidden="true">
              <div data-part="ghost-line">
                <span data-part="ghost-text">{local.placeholderSuggestion}</span>
                <kbd data-part="ghost-key">Tab</kbd>
              </div>
            </div>
            <span data-part="sr" id={ghostId}>
              Suggested prompt: {local.placeholderSuggestion}. Press Tab to fill it in.
            </span>
          </Show>
        </div>
        <div data-part="footer">
          <div data-part="left">{local.leftSlot}</div>
          <div data-part="right">
            {local.rightSlot}
            <button
              type="button"
              data-part="send"
              data-mode={send().mode}
              aria-label={send().label}
              disabled={send().disabled}
            >
              <span ref={swapping.ref} class="zx-swap" data-part="send-icon">
                <span data-part="swap-item" data-active={stopping() ? undefined : ""}>
                  <Icon glyph={arrowUp} />
                </span>
                <span data-part="swap-item" data-active={stopping() ? "" : undefined}>
                  <span data-part="stop" />
                </span>
              </span>
            </button>
          </div>
        </div>
        <Show when={local.suggestions?.length}>
          <Suggestions items={local.suggestions as readonly string[]} open={draft() === ""} />
        </Show>
        <Show when={attachable()}>
          <input type="file" data-part="file-input" tabindex={-1} hidden />
        </Show>
        <span data-part="sr" role="status" aria-live="polite" />
      </SurfaceContext.Provider>
    </div>
  );
}

export type InputMessageAttachProps = Omit<ButtonProps, "variant" | "size" | "label" | "href"> & {
  accept?: string;
  label?: string;
};

export function InputMessageAttach(props: InputMessageAttachProps): JSX.Element {
  const [local, rest] = splitProps(props, ["accept", "label", "children"]);
  const label = () => local.label ?? "Attach files";
  return (
    <Tooltip content={label()}>
      <Button {...rest} variant="ghost" size="icon-compact" label={label()} data-part="attach" data-accept={local.accept}>
        {local.children ?? <Icon glyph={plus} />}
      </Button>
    </Tooltip>
  );
}
