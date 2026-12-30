<script setup lang="ts">
import { check, dots, filter, pin, plus, search } from "@zerx-ui/core/glyphs";
import { SIDEBAR_POPUP } from "@zerx-ui/core/sidebar";
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupActions,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuActions,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { ref } from "vue";
import { Frame, IconAction, Page, Workspace, glyphs } from "./_shared.ts";

const threads = [
  { name: "Release notes for 4.0", status: "unread" },
  { name: "Onboarding checklist", status: "idle" },
  { name: "Search latency regression", status: "unread" },
  { name: "Design review", status: "idle" },
] as const;

const queues = [
  { name: "Assigned to me", icon: glyphs.inbox, count: 4 },
  { name: "Mentions", icon: glyphs.users, count: 18 },
  { name: "Starred", icon: glyphs.star, count: 2 },
];

const current = ref("Release notes for 4.0");
</script>

<template>
  <Frame>
    <Sidebar>
      <SidebarHeader>
        <Workspace />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Queues</SidebarGroupLabel>
          <SidebarGroupAction label="Search queues">
            <Icon :glyph="search" />
          </SidebarGroupAction>
          <SidebarMenu>
            <SidebarMenuItem v-for="queue in queues" :key="queue.name">
              <SidebarMenuButton :is-active="current === queue.name" @click="current = queue.name">
                <template #icon><Icon :glyph="queue.icon" /></template>
                {{ queue.name }}
              </SidebarMenuButton>
              <SidebarMenuBadge>{{ queue.count }}</SidebarMenuBadge>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
        <SidebarGroup collapsible>
          <SidebarGroupLabel>Threads</SidebarGroupLabel>
          <SidebarGroupActions>
            <IconAction label="Filter threads" :glyph="filter" />
            <IconAction label="New thread" :glyph="plus" />
          </SidebarGroupActions>
          <SidebarMenu>
            <SidebarMenuItem v-for="thread in threads" :key="thread.name">
              <SidebarMenuButton
                :status="current === thread.name ? 'active' : thread.status"
                @click="current = thread.name"
              >
                {{ thread.name }}
              </SidebarMenuButton>
              <SidebarMenuActions show-on-hover>
                <SidebarMenuAction label="Pin">
                  <Icon :glyph="pin" />
                </SidebarMenuAction>
                <SidebarMenuAction label="Resolve">
                  <Icon :glyph="check" />
                </SidebarMenuAction>
                <DropdownMenu>
                  <DropdownTrigger>
                    <SidebarMenuAction :aria-label="`More for ${thread.name}`">
                      <Icon :glyph="dots" />
                    </SidebarMenuAction>
                  </DropdownTrigger>
                  <DropdownContent :class="SIDEBAR_POPUP" :width="240" :side-offset="4">
                    <MenuItem value="rename" label="Rename" />
                    <MenuItem value="mute" label="Mute thread" />
                    <MenuItem value="delete" label="Delete" destructive />
                  </DropdownContent>
                </DropdownMenu>
              </SidebarMenuActions>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
    </Sidebar>
    <Page :title="current" />
  </Frame>
</template>
