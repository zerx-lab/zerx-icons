<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import Search from "./_Search.svelte";
  import { glyphs } from "./_shared.ts";
  import UserRow from "./_UserRow.svelte";
  import Workspace from "./_Workspace.svelte";

  const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];
</script>

<Frame>
  <Sidebar>
    <SidebarHeader>
      <Workspace />
      <Search />
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton variant="outline">
            {#snippet icon()}
              <Icon glyph={plus} />
            {/snippet}
            New document
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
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
    <SidebarSeparator />
    <SidebarFooter>
      <SidebarMenu>
        <SidebarMenuItem>
          <SidebarMenuButton>
            {#snippet icon()}
              <Icon glyph={glyphs.users} />
            {/snippet}
            Invite people
          </SidebarMenuButton>
        </SidebarMenuItem>
      </SidebarMenu>
      <UserRow />
    </SidebarFooter>
  </Sidebar>
  <Page title="Product brief" />
</Frame>
