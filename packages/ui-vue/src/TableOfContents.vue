<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/table-of-contents.css";
import { tocAttrs, tocBehavior, tocLinkAttrs } from "@zerx-ui/core/table-of-contents";
import { shallowRef } from "vue";
import { useBehavior } from "./adapter.ts";
import { tableOfContentsProps, type TableOfContentsItem } from "./table-of-contents.props.ts";
import Tooltip from "./Tooltip.vue";

const props = defineProps(tableOfContentsProps);
const emit = defineEmits<{ "update:activeId": [id: string | null]; activeChange: [id: string | null] }>();
defineSlots<{ label?(props: { item: TableOfContentsItem }): unknown }>();

const cut = shallowRef<string | null>(null);
function onActiveChange(id: string | null): void {
  emit("update:activeId", id);
  emit("activeChange", id);
}
function onCutChange(id: string | null): void {
  cut.value = id;
}
// `items` 复制一份:原地增删时行为也能收到更新,并能和上一次的比较。
const toc = useBehavior(tocBehavior, () => ({
  items: [...props.items],
  side: props.side,
  activeId: props.activeId,
  onActiveChange,
  onCutChange,
}));
</script>

<template>
  <nav v-if="props.items.length" v-bind="tocAttrs({ label: props.label, side: props.side })" :ref="toc.ref">
    <div data-part="panel">
      <div data-part="surface" aria-hidden="true"></div>
      <div data-part="viewport">
        <div data-part="list">
          <div data-part="highlight" aria-hidden="true"></div>
          <ul>
            <li v-for="item in props.items" :key="item.id">
              <Tooltip
                :side="props.side === 'left' ? 'right' : 'left'"
                :hoverable="false"
                :open="cut === item.id ? undefined : false"
              >
                <a :href="`#${item.id}`" v-bind="tocLinkAttrs({ id: item.id, level: item.level })">
                  <span data-part="bar" aria-hidden="true"></span>
                  <span data-part="label">
                    <span aria-hidden="true"><slot name="label" :item="item">{{ item.label }}</slot></span>
                    <span><slot name="label" :item="item">{{ item.label }}</slot></span>
                  </span>
                </a>
                <template #content><slot name="label" :item="item">{{ item.label }}</slot></template>
              </Tooltip>
            </li>
          </ul>
        </div>
      </div>
    </div>
  </nav>
</template>
