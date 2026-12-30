<script setup lang="ts">
import { plus } from "@zerx-ui/core/glyphs";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarSeparator,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { Frame, Page, Search, UserRow, Workspace, glyphs } from "./_shared.ts";

const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];
</script>

<template>
  <Frame>
    <Sidebar>
      <SidebarHeader>
        <Workspace />
        <Search />
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton variant="outline">
              <template #icon><Icon :glyph="plus" /></template>
              New document
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Documents</SidebarGroupLabel>
          <SidebarMenu>
            <SidebarMenuItem v-for="(name, index) in documents" :key="name">
              <SidebarMenuButton :is-active="index === 0">
                <template #icon><Icon :glyph="glyphs.book" /></template>
                {{ name }}
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
      <SidebarSeparator />
      <SidebarFooter>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton>
              <template #icon><Icon :glyph="glyphs.users" /></template>
              Invite people
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
        <UserRow />
      </SidebarFooter>
    </Sidebar>
    <Page title="Product brief" />
  </Frame>
</template>
