<script setup lang="ts">
import { ContextMenu, ContextMenuContent, ContextMenuTrigger, DropdownSeparator, MenuItem } from "@zerx-ui/vue";
import { ref } from "vue";

const files = ["brief.md", "budget.xlsx", "launch-plan.pdf", "logo.svg"];

const list =
  "width: 280px; max-width: 100%; padding: 4px; border: 1px solid var(--zx-border); border-radius: var(--zx-radius-container); font-size: 13px; user-select: none";

/** 右键命中的行;菜单打开后才点亮。 */
let hit = "";
const file = ref("");
const open = ref(false);

function filter(target: Element): boolean {
  const row = target.closest<HTMLElement>("[data-file]");
  hit = row?.dataset.file ?? "";
  return row !== null;
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 348px">
    <ContextMenu @open-change="open = $event">
      <ContextMenuTrigger :style="list" :filter="filter" @open="file = hit">
        <div style="padding: 6px 8px; color: var(--zx-muted-foreground)">Only file rows open the menu</div>
        <div
          v-for="name in files"
          :key="name"
          :data-file="name"
          tabindex="0"
          :style="{
            padding: '8px',
            borderRadius: 'var(--zx-radius-item)',
            background: open && file === name ? 'var(--zx-hover)' : undefined,
          }"
        >
          {{ name }}
        </div>
      </ContextMenuTrigger>
      <ContextMenuContent :width="192">
        <MenuItem value="open" label="Open" />
        <MenuItem value="rename" label="Rename" />
        <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
        <DropdownSeparator />
        <MenuItem value="delete" label="Delete" destructive />
      </ContextMenuContent>
    </ContextMenu>
  </div>
</template>
