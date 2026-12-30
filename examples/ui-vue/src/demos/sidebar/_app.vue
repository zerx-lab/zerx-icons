<script setup lang="ts">
/** 几个布局示例共用的应用侧栏。 */
import { dots, plus } from "@zerx-ui/core/glyphs";
import { SIDEBAR_POPUP } from "@zerx-ui/core/sidebar";
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { ref } from "vue";
import { Search, UserRow, Workspace, glyphs } from "./_shared.ts";

const pages = [
  { name: "Home", icon: glyphs.home },
  { name: "Inbox", icon: glyphs.inbox, badge: 12 },
  { name: "Calendar", icon: glyphs.calendar },
  { name: "Analytics", icon: glyphs.chart },
];

const projects = ["Website redesign", "Mobile app", "Billing migration", "Customer research", "Quarterly planning"];

const current = ref("Home");
</script>

<template>
  <Sidebar>
    <SidebarHeader>
      <Workspace />
      <Search />
    </SidebarHeader>
    <SidebarContent>
      <SidebarGroup>
        <SidebarGroupLabel>Platform</SidebarGroupLabel>
        <SidebarMenu>
          <SidebarMenuItem v-for="page in pages" :key="page.name">
            <SidebarMenuButton :is-active="current === page.name" @click="current = page.name">
              <template #icon><Icon :glyph="page.icon" /></template>
              {{ page.name }}
            </SidebarMenuButton>
            <SidebarMenuBadge v-if="page.badge">{{ page.badge }}</SidebarMenuBadge>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarGroup>
      <SidebarGroup collapsible>
        <SidebarGroupLabel>Projects</SidebarGroupLabel>
        <SidebarGroupAction label="New project">
          <Icon :glyph="plus" />
        </SidebarGroupAction>
        <SidebarMenu>
          <SidebarMenuItem v-for="project in projects" :key="project">
            <SidebarMenuButton :is-active="current === project" @click="current = project">
              <template #icon><Icon :glyph="glyphs.folder" /></template>
              {{ project }}
            </SidebarMenuButton>
            <DropdownMenu>
              <DropdownTrigger>
                <SidebarMenuAction show-on-hover :aria-label="`Options for ${project}`">
                  <Icon :glyph="dots" />
                </SidebarMenuAction>
              </DropdownTrigger>
              <DropdownContent :class="SIDEBAR_POPUP" :width="240" :side-offset="4">
                <MenuItem value="rename" label="Rename" />
                <MenuItem value="share" label="Share" />
                <MenuItem value="delete" label="Delete" destructive />
              </DropdownContent>
            </DropdownMenu>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarGroup>
    </SidebarContent>
    <SidebarFooter>
      <UserRow />
    </SidebarFooter>
  </Sidebar>
</template>
