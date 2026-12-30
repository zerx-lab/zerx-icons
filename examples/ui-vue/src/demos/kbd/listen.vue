<script setup lang="ts">
import { Button, KbdGroup, useKeyboardShortcut } from "@zerx-ui/vue";
import { ref, useTemplateRef } from "vue";

const SAVE = "mod+s";
const scope = useTemplateRef<HTMLDivElement>("scope");
const saved = ref(0);

function save() {
  saved.value += 1;
}

useKeyboardShortcut(SAVE, save, { scope });
</script>

<template>
  <div ref="scope" style="display: flex; flex-direction: column; align-items: center; gap: 12px">
    <div style="display: flex; gap: 8px">
      <input
        aria-label="Title"
        value="Weekly notes"
        style="height: var(--zx-control); padding: 0 12px; border: 1px solid var(--zx-border); border-radius: var(--zx-radius-control); background: transparent; color: inherit; font: inherit"
      />
      <Button variant="secondary" @click="save">
        Save
        <template #trailingIcon>
          <KbdGroup :keys="SAVE" />
        </template>
      </Button>
    </div>
    <p aria-live="polite" style="margin: 0; font-size: 13px; color: var(--zx-muted-foreground)">
      {{ saved === 0 ? "Nothing saved yet" : `Saved ${saved} ${saved === 1 ? "time" : "times"}` }}
    </p>
  </div>
</template>
