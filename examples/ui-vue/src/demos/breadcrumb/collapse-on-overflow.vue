<script setup lang="ts">
import {
  BREADCRUMB_MENU,
  Breadcrumb,
  BreadcrumbButton,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
} from "@zerx-ui/vue";
import { ref } from "vue";

const steps = ["Home", "Workspace", "Projects", "Design system", "Components", "Breadcrumb"];
const MIN = 200;
const MAX = 560;

const hidden = ref(0);
const width = ref(420);
const resize = (next: number) => (width.value = Math.min(MAX, Math.max(MIN, next)));

function capture(event: PointerEvent): void {
  (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
}

function drag(event: PointerEvent): void {
  const handle = event.currentTarget as HTMLElement;
  if (!handle.hasPointerCapture(event.pointerId)) return;
  const frame = handle.parentElement as HTMLElement;
  resize(event.clientX - frame.getBoundingClientRect().left);
}

function nudge(event: KeyboardEvent): void {
  if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
  event.preventDefault();
  resize(width.value + (event.key === "ArrowLeft" ? -16 : 16));
}
</script>

<template>
  <div
    :style="{
      position: 'relative',
      width: `${width}px`,
      maxWidth: '100%',
      padding: '12px 20px 12px 12px',
      border: '1px dashed var(--zx-border)',
      borderRadius: 'var(--zx-radius-container)',
    }"
  >
    <Breadcrumb>
      <BreadcrumbList :count="steps.length" @hidden-change="hidden = $event">
        <BreadcrumbItem>
          <BreadcrumbLink href="#home">Home</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem v-if="hidden > 0">
          <DropdownMenu>
            <DropdownTrigger open-on-hover :close-delay="150">
              <BreadcrumbButton :label="`Show ${hidden} hidden steps`">
                <BreadcrumbEllipsis />
              </BreadcrumbButton>
            </DropdownTrigger>
            <DropdownContent :class="BREADCRUMB_MENU">
              <MenuItem v-for="name in steps.slice(1, hidden + 1)" :key="name" :value="name" :label="name" />
            </DropdownContent>
          </DropdownMenu>
        </BreadcrumbItem>
        <BreadcrumbItem v-for="name in steps.slice(hidden + 1, -1)" :key="name">
          <BreadcrumbLink :href="`#${name}`">{{ name }}</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbItem>
          <BreadcrumbPage>Breadcrumb</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize frame"
      :aria-valuenow="width"
      :aria-valuemin="MIN"
      :aria-valuemax="MAX"
      tabindex="0"
      style="position: absolute; top: 0; bottom: 0; right: -6px; width: 12px; cursor: col-resize; touch-action: none; display: flex; align-items: center; justify-content: center"
      @pointerdown="capture"
      @pointermove="drag"
      @keydown="nudge"
    >
      <span style="width: 4px; height: 24px; border-radius: 2px; background: var(--zx-neutral)"></span>
    </div>
  </div>
</template>
