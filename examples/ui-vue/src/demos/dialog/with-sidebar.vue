<script setup lang="ts">
import {
  Button,
  Dialog,
  DIALOG_SETTINGS,
  DIALOG_SR_ONLY,
  DialogContent,
  DialogDescription,
  dialogScrollAttrs,
  dialogSettingsAttrs,
  DialogTitle,
  DialogTrigger,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
} from "@zerx-ui/vue";
import { computed, ref } from "vue";

const sections = {
  General: {
    summary: "How the app starts and behaves.",
    rows: [
      ["Launch at login", "Open the app when you sign in."],
      ["Restore windows", "Reopen what you had open last time."],
      ["Spell checking", "Underline misspelled words as you type."],
    ],
  },
  Notifications: {
    summary: "What is worth interrupting you for.",
    rows: [
      ["Mentions", "Someone writes your name."],
      ["Replies", "Someone answers one of your threads."],
      ["Weekly digest", "A summary every Monday morning."],
    ],
  },
  Privacy: {
    summary: "What others can see about you.",
    rows: [
      ["Read receipts", "Show when you have read a message."],
      ["Online status", "Show when you are active."],
      ["Usage data", "Share anonymous statistics."],
    ],
  },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];
const section = ref<Section>("General");
const current = computed(() => sections[section.value]);
</script>

<template>
  <Dialog>
    <DialogTrigger as-child>
      <Button variant="secondary">Open settings</Button>
    </DialogTrigger>
    <DialogContent size="xl" :class="DIALOG_SETTINGS">
      <div v-bind="dialogSettingsAttrs('aside')">
        <div v-bind="dialogSettingsAttrs('aside-header')">
          <DialogTitle>Settings</DialogTitle>
          <DialogDescription :class="DIALOG_SR_ONLY">Preferences for this workspace.</DialogDescription>
        </div>
        <SidebarProvider
          :persist="false"
          :shortcut="null"
          :mobile-breakpoint="0"
          width="13rem"
          style="flex: 1; min-height: 0; --sidebar-height: 100%"
        >
          <Sidebar collapsible="none" :bordered="false">
            <SidebarContent>
              <SidebarGroup>
                <SidebarMenu>
                  <SidebarMenuItem v-for="name in names" :key="name">
                    <SidebarMenuButton :is-active="name === section" @click="section = name">
                      {{ name }}
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                </SidebarMenu>
              </SidebarGroup>
            </SidebarContent>
          </Sidebar>
        </SidebarProvider>
      </div>
      <div v-bind="dialogSettingsAttrs('main')">
        <div v-bind="dialogSettingsAttrs('header')">
          <div v-bind="dialogSettingsAttrs('narrow')">
            <h2>Settings</h2>
            <select v-model="section" aria-label="Section">
              <option v-for="name in names" :key="name">{{ name }}</option>
            </select>
          </div>
          <h3 v-bind="dialogSettingsAttrs('heading')">{{ section }}</h3>
          <p v-bind="dialogSettingsAttrs('subheading')">{{ current.summary }}</p>
        </div>
        <div v-bind="dialogScrollAttrs()">
          <div :key="section">
            <div v-for="[label, description] in current.rows" :key="label" v-bind="dialogSettingsAttrs('row')">
              <div v-bind="dialogSettingsAttrs('row-text')">
                <div v-bind="dialogSettingsAttrs('label')">{{ label }}</div>
                <div v-bind="dialogSettingsAttrs('description')">{{ description }}</div>
              </div>
              <input type="checkbox" :aria-label="label" checked />
            </div>
          </div>
        </div>
      </div>
    </DialogContent>
  </Dialog>
</template>
