<script setup lang="ts">
import { chevronRight } from "@zerx-ui/core/glyphs";
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { ref } from "vue";
import { Frame, Page, Workspace, glyphs } from "./_shared.ts";

const sections = [
  { name: "Getting started", icon: glyphs.book, pages: ["Installation", "Project structure", "Deployment"] },
  { name: "Components", icon: glyphs.folder, pages: ["Accordion", "Breadcrumb", "Sidebar", "Toolbar"] },
  { name: "Team", icon: glyphs.users, pages: ["Members", "Roles", "Audit log"] },
  { name: "Billing", icon: glyphs.card, pages: ["Plan", "Invoices", "Payment methods"] },
];

const open = ref("Getting started");
const page = ref("Installation");
</script>

<template>
  <Frame>
    <Sidebar>
      <SidebarHeader>
        <Workspace />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Documentation</SidebarGroupLabel>
          <SidebarMenu>
            <SidebarMenuItem v-for="section in sections" :key="section.name">
              <SidebarMenuButton
                :aria-expanded="open === section.name"
                :is-active="open !== section.name && section.pages.includes(page)"
                @click="open = open === section.name ? '' : section.name"
              >
                <template #icon><Icon :glyph="section.icon" /></template>
                {{ section.name }}
                <span data-part="row-chevron" :data-open="open === section.name ? '' : undefined" aria-hidden="true">
                  <Icon :glyph="chevronRight" />
                </span>
              </SidebarMenuButton>
              <SidebarMenuSub :open="open === section.name">
                <SidebarMenuSubItem v-for="name in section.pages" :key="name">
                  <SidebarMenuSubButton
                    :href="`#${name.toLowerCase().replaceAll(' ', '-')}`"
                    :is-active="page === name"
                    @click.prevent="page = name"
                  >
                    {{ name }}
                  </SidebarMenuSubButton>
                </SidebarMenuSubItem>
              </SidebarMenuSub>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
    </Sidebar>
    <Page :title="page" />
  </Frame>
</template>
