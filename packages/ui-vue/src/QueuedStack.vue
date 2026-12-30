<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/queued-stack.css";
import { chevronDown, close, cornerDownLeft, pencil } from "@zerx-ui/core/glyphs";
import { queuedMessageText, type QueuedMessage } from "@zerx-ui/core/input-message";
import { queuedCardAttrs, queuedStackAttrs, queuedStackBehavior, queuedStackLabel } from "@zerx-ui/core/queued-stack";
import { useListening, useRenderedBehavior } from "./adapter.ts";
import FileThumbnail from "./FileThumbnail.vue";
import Icon from "./Icon.vue";
import { indexed, useExiting } from "./list.ts";
import { queuedStackProps } from "./queued-stack.props.ts";
import Tooltip from "./Tooltip.vue";
import TooltipGroup from "./TooltipGroup.vue";

const props = defineProps(queuedStackProps);
const emit = defineEmits<{
  "update:queue": [queue: QueuedMessage[]];
  queueChange: [queue: QueuedMessage[]];
  edit: [item: QueuedMessage];
  remove: [item: QueuedMessage];
}>();

const cards = useExiting(
  () => props.queue,
  (item) => item.id,
);
// 没人接队列变化时不开拖动重排。
const reorderable = useListening("onQueueChange", "onUpdate:queue");
function change(next: QueuedMessage[]): void {
  emit("update:queue", next);
  emit("queueChange", next);
}
const stack = useRenderedBehavior(queuedStackBehavior, () => ({
  queue: props.queue,
  onQueueChange: reorderable.value ? change : undefined,
  onEdit: (item: QueuedMessage) => emit("edit", item),
  onRemove: (item: QueuedMessage) => emit("remove", item),
  morphToMessage: props.morphToMessage,
  onExitComplete: cards.remove,
}));
</script>

<template>
  <div v-bind="queuedStackAttrs(props)" :style="{ insetBlockEnd: `${props.bottom}px` }" :ref="stack.ref">
    <TooltipGroup>
      <div data-part="stack">
        <div data-part="slot">
          <span data-part="total" aria-hidden="true">{{ props.queue.length }}</span>
          <Tooltip :content="queuedStackLabel(props.queue.length)" side="left">
            <span data-part="indicator"><Icon :glyph="cornerDownLeft" :stroke-width="2" /></span>
          </Tooltip>
          <Tooltip content="Collapse" side="left">
            <button type="button" data-part="collapse-stack" aria-label="Collapse queued messages">
              <Icon :glyph="chevronDown" />
            </button>
          </Tooltip>
        </div>
        <div
          v-for="card in indexed(cards.entries.value)"
          :key="card.key"
          v-bind="queuedCardAttrs({ item: card.item, index: card.index, count: props.queue.length })"
          :data-exiting="card.exiting ? '' : undefined"
        >
          <span v-if="card.item.files.length > 0" data-part="card-files">
            <FileThumbnail v-for="(file, position) in card.item.files.slice(0, 3)" :key="position" :file="file" />
            <span v-if="card.item.files.length > 3" data-part="more">+{{ card.item.files.length - 3 }}</span>
          </span>
          <span data-part="card-text" dir="auto">{{ queuedMessageText(card.item) }}</span>
          <span data-part="card-actions">
            <Tooltip content="Edit" side="top">
              <button type="button" data-part="card-edit" :aria-label="`Edit queued message: ${queuedMessageText(card.item)}`">
                <Icon :glyph="pencil" />
              </button>
            </Tooltip>
            <Tooltip content="Remove" side="top">
              <button type="button" data-part="card-remove" :aria-label="`Remove queued message: ${queuedMessageText(card.item)}`">
                <Icon :glyph="close" />
              </button>
            </Tooltip>
          </span>
        </div>
      </div>
    </TooltipGroup>
  </div>
</template>
