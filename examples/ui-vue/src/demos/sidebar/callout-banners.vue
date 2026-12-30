<script setup lang="ts">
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
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { Callouts, Frame, Page, UserRow, Workspace, glyphs } from "./_shared.ts";
</script>

<template>
  <Frame>
    <Sidebar>
      <SidebarHeader>
        <Workspace />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Platform</SidebarGroupLabel>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton is-active>
                <template #icon><Icon :glyph="glyphs.home" /></template>
                Home
              </SidebarMenuButton>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton>
                <template #icon><Icon :glyph="glyphs.calendar" /></template>
                Calendar
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <Callouts banner />
        <UserRow />
      </SidebarFooter>
    </Sidebar>
    <Page title="Home" note="Dismiss a banner to promote the one behind it." />
  </Frame>
</template>
