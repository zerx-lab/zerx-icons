<script setup lang="ts">
import { TableOfContents } from "@zerx-ui/vue";
import { computed } from "vue";

const props = withDefaults(defineProps<{ side?: "left" | "right"; levels?: "2" | "3" }>(), { side: "left", levels: "3" });

const sections = [
  { id: "toc-playground-intro", label: "Introduction", level: 1 },
  { id: "toc-playground-concepts", label: "Core concepts", level: 1 },
  { id: "toc-playground-projects", label: "Projects", level: 2 },
  { id: "toc-playground-members", label: "Members and roles", level: 2 },
  { id: "toc-playground-guests", label: "Guest access", level: 3 },
  { id: "toc-playground-billing", label: "Billing", level: 1 },
  { id: "toc-playground-invoices", label: "Invoices", level: 2 },
  { id: "toc-playground-tax", label: "Tax numbers", level: 3 },
  { id: "toc-playground-support", label: "Support", level: 1 },
] as const;

const items = computed(() =>
  sections.map((section) => ({ ...section, level: Math.min(section.level, Number(props.levels)) as 1 | 2 | 3 })),
);
</script>

<template>
  <div style="position: relative; width: 100%; height: 380px">
    <article
      tabindex="-1"
      :style="{ height: '100%', overflowY: 'auto', padding: props.side === 'left' ? '0 24px 0 72px' : '0 72px 0 24px' }"
    >
      <section v-for="section in items" :key="section.id">
        <h2 :id="section.id" :style="{ margin: 0, padding: '24px 0 8px', fontSize: section.level === 1 ? '16px' : '14px' }">
          {{ section.label }}
        </h2>
        <p style="margin: 0; color: var(--zx-muted-foreground)">
          Everything in this section applies to every workspace. Settings made on a project take priority over
          the workspace defaults, and members see the change the next time the page loads.
        </p>
      </section>
    </article>
    <div :style="{ position: 'absolute', top: 0, bottom: 0, [props.side]: '24px', display: 'flex', alignItems: 'center' }">
      <TableOfContents :items="items" :side="props.side" />
    </div>
  </div>
</template>
