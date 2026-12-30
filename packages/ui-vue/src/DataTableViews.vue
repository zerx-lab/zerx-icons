<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { reorderBehavior, viewRenameBehavior, type DataTableView } from "@zerx-ui/core/data-table";
import { close } from "@zerx-ui/core/glyphs";
import * as collapse from "@zerx-ui/core/primitives/collapse";
import * as layout from "@zerx-ui/core/primitives/layout";
import { computed, shallowRef, watch } from "vue";
import { useBehavior, vFieldValue } from "./adapter.ts";
import { useKeptFocus } from "./data-table-focus.ts";
import { dataTableViewsProps } from "./data-table.props.ts";
import Icon from "./Icon.vue";
import Tabs from "./Tabs.vue";
import TabsItem from "./TabsItem.vue";
import TabsList from "./TabsList.vue";
import Tooltip from "./Tooltip.vue";

const props = defineProps(dataTableViewsProps);
/** `restore` 撤销这次删除。 */
const emit = defineEmits<{ delete: [view: DataTableView, restore: () => void] }>();

const ALL = "__all";
const renaming = shallowRef<{ id: string; draft: string } | null>(null);
const container = shallowRef<HTMLElement | null>(null);
let wasOpen = false;
const known = new Set(props.views.views.map((view) => view.id));
const reorder = useBehavior(reorderBehavior, () => ({
  items: "[data-reorder-id]",
  axis: "x" as const,
  line: () => container.value?.querySelector<HTMLElement>(':scope > [data-part="drop-line"]') ?? null,
  scroller: () => container.value,
  keys: true,
  onMove: props.views.move,
}));
const rename = useBehavior(viewRenameBehavior, () => ({ id: renaming.value?.id ?? null }));
useKeptFocus(() => props.views.views);
function setRoot(element: unknown): void {
  container.value = element as HTMLElement | null;
  reorder.ref(container.value);
  rename.ref(container.value);
}
/** 拖动或 `Alt + 方向键` 换序后标签滑到新位置。 */
const TAB_LAYOUT = { items: '[role="tab"]', tier: "moderate" } as const;
const tabs = useBehavior(layout.behavior, () => TAB_LAYOUT);
// 删掉最后一个视图后内容留到高度收完。
const saved = computed(() => props.views.views.length > 0);
const lingering = shallowRef(saved.value);
watch(saved, (value) => {
  if (value) lingering.value = true;
});
const shell = useBehavior(collapse.behavior, () => ({
  open: saved.value,
  tier: "moderate" as const,
  onCloseComplete: () => (lingering.value = false),
}));

// 刚存下的视图立即进入命名。
watch(
  () => [props.views.views, props.views.value] as const,
  ([views, value]) => {
    const view = views.find((each) => each.id === value);
    if (view && !known.has(view.id)) renaming.value = { id: view.id, draft: view.name };
    for (const each of views) known.add(each.id);
  },
);

function commit(): void {
  if (!renaming.value) return;
  const name = renaming.value.draft.trim();
  if (name) props.views.rename(renaming.value.id, name);
  renaming.value = null;
}
function remove(view: DataTableView): void {
  renaming.value = null;
  const restore = props.views.remove(view.id);
  emit("delete", view, restore);
}
const editing = computed(() =>
  renaming.value ? props.views.views.find((view) => view.id === renaming.value?.id) : undefined,
);

function onPointerdown(id: string): void {
  wasOpen = props.views.value === id;
}
function onClick(view: DataTableView): void {
  if (wasOpen) renaming.value = { id: view.id, draft: view.name };
  wasOpen = false;
}
function onDraft(event: Event): void {
  if (renaming.value) renaming.value = { id: renaming.value.id, draft: (event.target as HTMLInputElement).value };
}
function onBlur(event: FocusEvent): void {
  if ((event.relatedTarget as HTMLElement | null)?.dataset.part !== "delete") commit();
}
function onKeydown(event: KeyboardEvent): void {
  if (event.key === "Enter") commit();
  else if (event.key === "Escape") {
    event.stopPropagation();
    renaming.value = null;
  } else return;
  event.preventDefault();
}
</script>

<template>
  <div class="zx-data-table-views-collapse" data-part="collapse" :ref="shell.ref">
    <div data-part="collapse-content">
      <div
        v-if="saved || lingering"
        class="zx-data-table-views"
        :data-zx-size="props.size"
        :style="{ '--zx-dt-gutter': `${props.views.gutter}px` }"
        :ref="setRoot"
      >
        <Tabs :value="props.views.value ?? ALL" :size="props.size" @value-change="props.views.open($event === ALL ? null : $event)">
          <TabsList aria-label="Saved views" :ref="tabs.ref">
            <TabsItem :value="ALL" :label="props.firstLabel" />
            <!-- 改名时标签文字就是草稿,随输入变宽。 -->
            <TabsItem
              v-for="view in props.views.views"
              :key="view.id"
              :value="view.id"
              :label="renaming?.id === view.id ? renaming.draft || ' ' : view.name"
              :data-reorder-id="view.id"
              :data-renaming="renaming?.id === view.id ? '' : undefined"
              @pointerdown="onPointerdown(view.id)"
              @click="onClick(view)"
            />
          </TabsList>
        </Tabs>
        <template v-if="renaming && editing">
          <input
            v-field-value="{ value: renaming.draft }"
            data-part="rename"
            autofocus
            aria-label="View name"
            @focus="($event.target as HTMLInputElement).select()"
            @input="onDraft"
            @blur="onBlur"
            @keydown="onKeydown"
          />
          <Tooltip content="Delete view">
            <button type="button" data-part="delete" aria-label="Delete view" @pointerdown.prevent @click="remove(editing)">
              <Icon :glyph="close" />
            </button>
          </Tooltip>
        </template>
        <div data-part="drop-line" aria-hidden="true"></div>
      </div>
    </div>
  </div>
</template>
