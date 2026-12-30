<script setup lang="ts">
import { plus, search } from "@zerx-ui/core/glyphs";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupActions,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { Callouts, Frame, IconAction, Page, UserRow, Workspace, glyphs } from "./_shared.ts";

const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];
</script>

<template>
  <Frame>
    <Sidebar>
      <SidebarHeader>
        <div data-part="bar">
          <Workspace />
          <IconAction label="Search" :glyph="search" />
          <IconAction label="New document" :glyph="plus" />
        </div>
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
      <SidebarFooter>
        <Callouts />
        <div data-part="bar">
          <UserRow />
          <SidebarGroupActions>
            <IconAction label="Invite people" :glyph="glyphs.users" />
            <IconAction label="Favorites" :glyph="glyphs.star" />
          </SidebarGroupActions>
        </div>
      </SidebarFooter>
    </Sidebar>
    <Page title="Product brief" />
  </Frame>
</template>
