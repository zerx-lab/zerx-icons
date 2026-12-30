<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Callouts from "./_Callouts.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import IconAction from "./_IconAction.svelte";
  import { glyphs } from "./_shared.ts";
  import UserRow from "./_UserRow.svelte";
  import Workspace from "./_Workspace.svelte";

  const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];
</script>

<Frame>
  <Sidebar>
    <SidebarHeader>
      <div data-part="bar">
        <Workspace />
        <IconAction label="Search" glyph={search} />
        <IconAction label="New document" glyph={plus} />
      </div>
    </SidebarHeader>
    <SidebarContent>
      <SidebarGroup>
        {#snippet header()}
          <SidebarGroupLabel>Documents</SidebarGroupLabel>
        {/snippet}
        <SidebarMenu>
          {#each documents as name, index (name)}
            <SidebarMenuItem>
              <SidebarMenuButton isActive={index === 0}>
                {#snippet icon()}
                  <Icon glyph={glyphs.book} />
                {/snippet}
                {name}
              </SidebarMenuButton>
            </SidebarMenuItem>
          {/each}
        </SidebarMenu>
      </SidebarGroup>
    </SidebarContent>
    <SidebarFooter>
      <Callouts />
      <div data-part="bar">
        <UserRow />
        <SidebarGroupActions>
          <IconAction label="Invite people" glyph={glyphs.users} />
          <IconAction label="Favorites" glyph={glyphs.star} />
        </SidebarGroupActions>
      </div>
    </SidebarFooter>
  </Sidebar>
  <Page title="Product brief" />
</Frame>
