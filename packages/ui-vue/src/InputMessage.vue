<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-message.css";
import { cx } from "@zerx-ui/core/attrs";
import { arrowDown, arrowUp, close, cornerDownLeft, image } from "@zerx-ui/core/glyphs";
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
  type QueuedMessage,
} from "@zerx-ui/core/input-message";
import * as layout from "@zerx-ui/core/primitives/layout";
import * as swap from "@zerx-ui/core/primitives/swap";
import { computed, provide, shallowRef, useId } from "vue";
import {
  surfaceKey,
  useBehavior,
  useControllable,
  useListening,
  useRenderedBehavior,
  vFieldValue,
} from "./adapter.ts";
import FileThumbnail from "./FileThumbnail.vue";
import Icon from "./Icon.vue";
import { inputMessageProps } from "./input-message.props.ts";
import LayoutItem from "./LayoutItem.vue";
import { indexed, useExiting } from "./list.ts";
import Tooltip from "./Tooltip.vue";
import TooltipGroup from "./TooltipGroup.vue";

const props = defineProps(inputMessageProps);
const emit = defineEmits<{
  "update:value": [value: string];
  valueChange: [value: string];
  send: [value: string, files: File[], meta?: { queuedId?: string }];
  stop: [];
  "update:files": [files: File[]];
  filesChange: [files: File[]];
  "update:queue": [queue: QueuedMessage[]];
  queueChange: [queue: QueuedMessage[]];
}>();
defineSlots<{ leftSlot?(): unknown; rightSlot?(): unknown }>();

// 输入框是第 2 层表面,插槽里的弹层在它之上抬高。
provide(surfaceKey, () => 2);

const NO_FILES: File[] = [];
const NO_QUEUE: QueuedMessage[] = [];
const NONE = {};
const FILE_LIST = { items: '[data-part="file"]' };
const QUEUE_LIST = { items: '[data-part="queue-row"]' };

const draft = useControllable(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const attached = useControllable(
  () => props.files,
  props.defaultFiles ?? NO_FILES,
  (next) => {
    emit("update:files", next);
    emit("filesChange", next);
  },
);
const waiting = useControllable(
  () => props.queue,
  props.defaultQueue ?? NO_QUEUE,
  (next) => {
    emit("update:queue", next);
    emit("queueChange", next);
  },
);
const dragging = shallowRef(false);

const filesWired = useListening("onFilesChange", "onUpdate:files");
const queueWired = useListening("onQueueChange", "onUpdate:queue");
const stoppable = useListening("onStop");
const attachable = computed(() => filesWired.value || props.defaultFiles !== undefined);
const queueable = computed(
  () => props.status !== undefined && (queueWired.value || props.defaultQueue !== undefined),
);

const ghostId = useId();
const suggestionsId = useId();

const composer = useRenderedBehavior(inputMessageBehavior, () => ({
  value: draft.value,
  onValueChange: (next: string) => (draft.value = next),
  files: attached.value,
  onFilesChange: attachable.value ? (next: File[]) => (attached.value = next) : undefined,
  queue: waiting.value,
  onQueueChange: queueable.value ? (next: QueuedMessage[]) => (waiting.value = next) : undefined,
  status: props.status,
  onSend: (value: string, files: File[], meta?: { queuedId?: string }) => emit("send", value, files, meta),
  onStop: stoppable.value ? () => emit("stop") : undefined,
  onDraggingChange: (next: boolean) => (dragging.value = next),
  disabled: props.disabled,
  minRows: props.minRows,
  maxRows: props.maxRows,
  clickToFocus: props.clickToFocus,
  accept: props.accept,
  maxFiles: props.maxFiles,
  history: props.history,
  suggestions: props.suggestions,
  placeholderSuggestion: props.placeholderSuggestion,
}));

const queued = useExiting(
  () => waiting.value,
  (item) => item.id,
);
const files = useExiting(() => attached.value, inputMessageFileKey);
const queueRegion = useBehavior(layout.regionBehavior, () => ({ open: waiting.value.length > 0 }));
const queueList = useBehavior(layout.behavior, () => QUEUE_LIST);
const filesRegion = useBehavior(layout.regionBehavior, () => ({ open: attached.value.length > 0 }));
const filesList = useBehavior(layout.behavior, () => FILE_LIST);
const suggestionsRegion = useBehavior(layout.regionBehavior, () => ({ open: draft.value === "", fade: false }));
const sendIcon = useBehavior(swap.behavior, () => NONE);

const send = computed(() =>
  inputMessageSend({
    status: props.status,
    value: draft.value,
    fileCount: attached.value.length,
    disabled: props.disabled,
    queueable: queueable.value,
    stoppable: stoppable.value,
    sendLabel: props.sendLabel,
  }),
);
const ghost = computed(() => Boolean(props.placeholderSuggestion) && draft.value === "" && !dragging.value);
const stopping = computed(() => send.value.mode === "stop");

/** 受控时父级没接受新值,也要重新渲染一次让文字退回去。 */
const revision = shallowRef(0);
function sync(): void {
  if (props.value !== undefined) revision.value++;
}
function onInput(event: Event): void {
  draft.value = (event.target as HTMLTextAreaElement).value;
  sync();
}
function field() {
  // 读一下 revision,它变化时指令才会重新写值。
  void revision.value;
  return { value: draft.value };
}
</script>

<template>
  <div v-bind="inputMessageAttrs(props)" :ref="composer.ref">
    <div v-if="queueable && props.showQueue" data-part="queue" :ref="queueRegion.ref">
      <div data-part="region-content">
        <div data-part="queue-list" data-zx-layout="" :ref="queueList.ref">
          <LayoutItem
            v-for="row in indexed(queued.entries.value)"
            :key="row.key"
            v-bind="queuedRowAttrs({ item: row.item, index: row.index, count: waiting.length })"
            :enter="queuedRowEnter"
            :exiting="row.exiting"
            @exited="queued.remove(row.key)"
          >
            <span v-if="row.item.files.length > 0" data-part="queue-files">
              <Icon :glyph="image" />{{ row.item.text ? row.item.files.length : "" }}
            </span>
            <span data-part="queue-text" dir="auto">{{ queuedMessageText(row.item) }}</span>
            <button type="button" data-part="queue-remove" :aria-label="`Remove queued message: ${queuedMessageText(row.item)}`">
              <Icon :glyph="close" :stroke-width="2" />
            </button>
          </LayoutItem>
        </div>
      </div>
    </div>
    <div v-if="attachable" data-part="attachments" :ref="filesRegion.ref">
      <div data-part="region-content">
        <TooltipGroup>
          <div data-part="file-list" data-zx-layout="" :ref="filesList.ref">
            <LayoutItem
              v-for="entry in files.entries.value"
              :key="entry.key"
              data-part="file"
              :data-key="entry.key"
              :enter="inputMessageFileEnter"
              :exiting="entry.exiting"
              @exited="files.remove(entry.key)"
            >
              <FileThumbnail :file="entry.item" :size="props.filePreviewSize" />
              <Tooltip content="Remove" side="top">
                <button type="button" data-part="file-remove" :aria-label="`Remove ${entry.item.name}`">
                  <Icon :glyph="close" :stroke-width="2" />
                </button>
              </Tooltip>
            </LayoutItem>
          </div>
        </TooltipGroup>
      </div>
    </div>
    <div data-part="field">
      <textarea
        data-part="textarea"
        dir="auto"
        :rows="props.minRows"
        :aria-label="props.label"
        :aria-describedby="cx(props.ariaDescribedby, ghost && ghostId) || undefined"
        :placeholder="inputMessagePlaceholder({ dragging, ghost, placeholder: props.placeholder })"
        v-field-value="field()"
        :disabled="props.disabled"
        @input="onInput"
        @compositionend="sync"
      ></textarea>
      <template v-if="ghost">
        <div data-part="ghost" aria-hidden="true">
          <div data-part="ghost-line">
            <span data-part="ghost-text">{{ props.placeholderSuggestion }}</span>
            <kbd data-part="ghost-key">Tab</kbd>
          </div>
        </div>
        <span data-part="sr" :id="ghostId">{{ `Suggested prompt: ${props.placeholderSuggestion}. Press Tab to fill it in.` }}</span>
      </template>
    </div>
    <div data-part="footer">
      <div data-part="left"><slot name="leftSlot" /></div>
      <div data-part="right">
        <slot name="rightSlot" />
        <button type="button" data-part="send" :data-mode="send.mode" :aria-label="send.label" :disabled="send.disabled">
          <span :ref="sendIcon.ref" class="zx-swap" data-part="send-icon">
            <span data-part="swap-item" :data-active="stopping ? undefined : ''"><Icon :glyph="arrowUp" /></span>
            <span data-part="swap-item" :data-active="stopping ? '' : undefined"><span data-part="stop"></span></span>
          </span>
        </button>
      </div>
    </div>
    <div v-if="props.suggestions && props.suggestions.length > 0" data-part="suggestions" :ref="suggestionsRegion.ref">
      <div data-part="region-content">
        <div data-part="listbox" role="listbox" aria-label="Suggested prompts">
          <div data-part="highlight" aria-hidden="true"></div>
          <div
            v-for="(text, index) in props.suggestions"
            :key="text"
            :id="`${suggestionsId}-${index}`"
            data-part="option"
            role="option"
            aria-selected="false"
            data-zx-item=""
          >
            <span data-part="option-text">{{ text }}</span>
            <span data-part="hint" aria-hidden="true">
              <Icon :glyph="cornerDownLeft" data-part="hint-enter" />
              <Icon :glyph="arrowDown" data-part="hint-down" />
            </span>
          </div>
        </div>
      </div>
    </div>
    <input v-if="attachable" type="file" data-part="file-input" tabindex="-1" hidden />
    <span data-part="sr" role="status" aria-live="polite"></span>
  </div>
</template>
