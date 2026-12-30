<script setup lang="ts">
import {
  Button,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  Tooltip,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { computed, onMounted, onUnmounted, ref } from "vue";
import { Frame, glyphs } from "./_shared.ts";

const items = [
  { name: "Home", icon: glyphs.home },
  { name: "Inbox", icon: glyphs.inbox },
  { name: "Analytics", icon: glyphs.chart },
  { name: "Documents", icon: glyphs.book },
  { name: "Billing", icon: glyphs.card },
];

/** 前五步在图标栏上逐个找,后四步直接浮出完整侧栏。 */
const STEPS = 9;
const STEP = 900;

const caption = "margin: 0 0 8px; color: var(--zx-muted-foreground)";
const box = "height: 300px; overflow: hidden; border-radius: var(--zx-radius-container); box-shadow: var(--zx-shadow-2)";

const step = ref(0);
let timer: ReturnType<typeof setInterval> | undefined;
onMounted(() => {
  timer = setInterval(() => (step.value = (step.value + 1) % STEPS), STEP);
});
onUnmounted(() => clearInterval(timer));
const hunting = computed(() => step.value < items.length);
</script>

<template>
  <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 24px; width: 100%; height: 380px; padding: 16px">
    <div>
      <p :style="caption">Icon rail: hover each icon until you find Billing.</p>
      <div :style="box">
        <nav style="display: flex; flex-direction: column; align-items: center; gap: 4px; width: 52px; height: 100%; padding: 8px">
          <Tooltip v-for="(item, index) in items" :key="item.name" :content="item.name" side="right" :open="step === index">
            <Button variant="ghost" size="icon" :label="item.name" :active="step === index">
              <Icon :glyph="item.icon" />
            </Button>
          </Tooltip>
        </nav>
      </div>
    </div>
    <div>
      <p :style="caption">Peek: every name is there at once.</p>
      <div :style="box">
        <Frame :height="300" :open="!hunting" :shortcut="null" width="11rem">
          <Sidebar variant="floating" :rail="false">
            <SidebarContent>
              <SidebarGroup>
                <SidebarMenu>
                  <SidebarMenuItem v-for="item in items" :key="item.name">
                    <SidebarMenuButton :is-active="!hunting && item.name === 'Billing'">
                      <template #icon><Icon :glyph="item.icon" /></template>
                      {{ item.name }}
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                </SidebarMenu>
              </SidebarGroup>
            </SidebarContent>
          </Sidebar>
          <SidebarInset />
        </Frame>
      </div>
    </div>
  </div>
</template>
