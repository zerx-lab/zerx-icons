<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import IconAction from "./_IconAction.svelte";
  import { glyphs } from "./_shared.ts";
  import UserRow from "./_UserRow.svelte";
  import Workspace from "./_Workspace.svelte";
</script>

<Frame>
  <Sidebar>
    <SidebarHeader>
      <div data-part="bar">
        <Workspace />
        <IconAction label="Search" glyph={search} />
        <IconAction label="New page" glyph={plus} />
      </div>
    </SidebarHeader>
    <SidebarContent>
      <SidebarGroup collapsible>
        {#snippet header()}
          <SidebarGroupLabel>One action</SidebarGroupLabel>
          <SidebarGroupAction label="New page">
            <Icon glyph={plus} />
          </SidebarGroupAction>
        {/snippet}
        <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton>
                {#snippet icon()}
                  <Icon glyph={glyphs.inbox} />
                {/snippet}
                Count
              </SidebarMenuButton>
              <SidebarMenuBadge>24</SidebarMenuBadge>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton>
                {#snippet icon()}
                  <Icon glyph={glyphs.folder} />
                {/snippet}
                Action
              </SidebarMenuButton>
              <SidebarMenuAction label="Options">
                <Icon glyph={dots} />
              </SidebarMenuAction>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton aria-expanded>
                {#snippet icon()}
                  <Icon glyph={glyphs.book} />
                {/snippet}
                Children
                {#snippet trailing()}
                  <span data-part="row-chevron" data-open="" aria-hidden="true">
                    <Icon glyph={chevronRight} />
                  </span>
                {/snippet}
              </SidebarMenuButton>
              <SidebarMenuSub>
                <SidebarMenuSubItem>
                  <SidebarMenuSubButton isActive>Sub page with count</SidebarMenuSubButton>
                  <SidebarMenuBadge>3</SidebarMenuBadge>
                </SidebarMenuSubItem>
                <SidebarMenuSubItem>
                  <SidebarMenuSubButton>Sub page with action</SidebarMenuSubButton>
                  <SidebarMenuAction label="Pin">
                    <Icon glyph={pin} />
                  </SidebarMenuAction>
                </SidebarMenuSubItem>
              </SidebarMenuSub>
            </SidebarMenuItem>
        </SidebarMenu>
      </SidebarGroup>
      <SidebarGroup collapsible>
        {#snippet header()}
          <SidebarGroupLabel>Three actions</SidebarGroupLabel>
          <SidebarGroupActions>
            <IconAction label="Filter" glyph={filter} />
            <IconAction label="Display options" glyph={sliders} />
            <IconAction label="Add" glyph={plus} />
          </SidebarGroupActions>
        {/snippet}
        <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton>
                {#snippet icon()}
                  <Icon glyph={glyphs.star} />
                {/snippet}
                Count and action
              </SidebarMenuButton>
              <SidebarMenuAction label="Options">
                <Icon glyph={dots} />
              </SidebarMenuAction>
              <SidebarMenuBadge>7</SidebarMenuBadge>
            </SidebarMenuItem>
            <SidebarMenuItem>
              <SidebarMenuButton>
                {#snippet icon()}
                  <Icon glyph={glyphs.users} />
                {/snippet}
                Three actions
              </SidebarMenuButton>
              <SidebarMenuActions>
                <SidebarMenuAction label="Pin">
                  <Icon glyph={pin} />
                </SidebarMenuAction>
                <SidebarMenuAction label="Filter">
                  <Icon glyph={filter} />
                </SidebarMenuAction>
                <SidebarMenuAction label="Options">
                  <Icon glyph={dots} />
                </SidebarMenuAction>
              </SidebarMenuActions>
            </SidebarMenuItem>
        </SidebarMenu>
      </SidebarGroup>
    </SidebarContent>
    <SidebarFooter>
      <div data-part="bar">
        <UserRow />
        <IconAction label="Preferences" glyph={sliders} />
      </div>
    </SidebarFooter>
  </Sidebar>
  <Page title="Alignment" note="Every trailing icon, from the header to the footer, lands on the same columns." />
</Frame>
