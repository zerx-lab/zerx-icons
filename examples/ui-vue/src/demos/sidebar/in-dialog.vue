<script setup lang="ts">
import { DIALOG_SETTINGS, DIALOG_SR_ONLY, dialogScrollAttrs, dialogSettingsAttrs } from "@zerx-ui/core/dialog";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
  DialogTrigger,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { ref } from "vue";
import { glyphs } from "./_shared.ts";

const sections = {
  Profile: { icon: glyphs.users, rows: [["Display name", "Ada Lovelace"], ["Email", "ada@northwind.dev"]] },
  Schedule: { icon: glyphs.calendar, rows: [["Time zone", "Europe/London"], ["Week starts", "Monday"]] },
  Billing: { icon: glyphs.card, rows: [["Plan", "Team, 12 seats"], ["Next invoice", "1 February"]] },
} as const;

type Section = keyof typeof sections;

const names = Object.keys(sections) as Section[];

const section = ref<Section>("Profile");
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
          <DialogDescription :class="DIALOG_SR_ONLY">Account settings for this workspace.</DialogDescription>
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
                      <template #icon><Icon :glyph="sections[name].icon" /></template>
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
            <Select v-model:value="section">
              <SelectTrigger aria-label="Section" />
              <SelectContent>
                <SelectItem v-for="name in names" :key="name" :value="name" :label="name" />
              </SelectContent>
            </Select>
          </div>
          <h3 v-bind="dialogSettingsAttrs('heading')">{{ section }}</h3>
        </div>
        <div v-bind="dialogScrollAttrs()">
          <div :key="section">
            <div v-for="[label, value] in sections[section].rows" :key="label" v-bind="dialogSettingsAttrs('row')">
              <div v-bind="dialogSettingsAttrs('row-text')">
                <div v-bind="dialogSettingsAttrs('label')">{{ label }}</div>
                <div v-bind="dialogSettingsAttrs('description')">{{ value }}</div>
              </div>
              <Button variant="secondary">Change</Button>
            </div>
          </div>
        </div>
      </div>
    </DialogContent>
  </Dialog>
</template>
