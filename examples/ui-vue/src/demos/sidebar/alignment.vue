<script setup lang="ts">
import { chevronRight, dots, filter, pin, plus, search, sliders } from "@zerx-ui/core/glyphs";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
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
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { Frame, IconAction, Page, UserRow, Workspace, glyphs } from "./_shared.ts";
</script>

<template>
  <Frame>
    <Sidebar>
      <SidebarHeader>
        <div data-part="bar">
          <Workspace />
          <IconAction label="Search" :glyph="search" />
          <IconAction label="New page" :glyph="plus" />
        </div>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup collapsible>
          <SidebarGroupLabel>One action</SidebarGroupLabel>
          <SidebarGroupAction label="New page">
            <Icon :glyph="plus" />
          </SidebarGroupAction>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton>
                <template #icon><Icon :glyph="glyphs.inbox" /></template>
                Count
              </SidebarMenuButton>
              <SidebarMenuBadge>24</SidebarMenuBadge>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton>
                <template #icon><Icon :glyph="glyphs.folder" /></template>
                Action
              </SidebarMenuButton>
              <SidebarMenuAction label="Options">
                <Icon :glyph="dots" />
              </SidebarMenuAction>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton aria-expanded="true">
                <template #icon><Icon :glyph="glyphs.book" /></template>
                Children
                <span data-part="row-chevron" data-open="" aria-hidden="true">
                  <Icon :glyph="chevronRight" />
                </span>
              </SidebarMenuButton>
              <SidebarMenuSub>
                <SidebarMenuSubItem>
                  <SidebarMenuSubButton is-active>Sub page with count</SidebarMenuSubButton>
                  <SidebarMenuBadge>3</SidebarMenuBadge>
                </SidebarMenuSubItem>
                <SidebarMenuSubItem>
                  <SidebarMenuSubButton>Sub page with action</SidebarMenuSubButton>
                  <SidebarMenuAction label="Pin">
                    <Icon :glyph="pin" />
                  </SidebarMenuAction>
                </SidebarMenuSubItem>
              </SidebarMenuSub>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
        <SidebarGroup collapsible>
          <SidebarGroupLabel>Three actions</SidebarGroupLabel>
          <SidebarGroupActions>
            <IconAction label="Filter" :glyph="filter" />
            <IconAction label="Display options" :glyph="sliders" />
            <IconAction label="Add" :glyph="plus" />
          </SidebarGroupActions>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton>
                <template #icon><Icon :glyph="glyphs.star" /></template>
                Count and action
              </SidebarMenuButton>
              <SidebarMenuAction label="Options">
                <Icon :glyph="dots" />
              </SidebarMenuAction>
              <SidebarMenuBadge>7</SidebarMenuBadge>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton>
                <template #icon><Icon :glyph="glyphs.users" /></template>
                Three actions
              </SidebarMenuButton>
              <SidebarMenuActions>
                <SidebarMenuAction label="Pin">
                  <Icon :glyph="pin" />
                </SidebarMenuAction>
                <SidebarMenuAction label="Filter">
                  <Icon :glyph="filter" />
                </SidebarMenuAction>
                <SidebarMenuAction label="Options">
                  <Icon :glyph="dots" />
                </SidebarMenuAction>
              </SidebarMenuActions>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <div data-part="bar">
          <UserRow />
          <IconAction label="Preferences" :glyph="sliders" />
        </div>
      </SidebarFooter>
    </Sidebar>
    <Page title="Alignment" note="Every trailing icon, from the header to the footer, lands on the same columns." />
  </Frame>
</template>
