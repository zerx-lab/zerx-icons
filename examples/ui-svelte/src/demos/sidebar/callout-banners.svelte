<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Callouts from "./_Callouts.svelte";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import { glyphs } from "./_shared.ts";
  import UserRow from "./_UserRow.svelte";
  import Workspace from "./_Workspace.svelte";
</script>

<Frame>
  <Sidebar>
    <SidebarHeader>
      <Workspace />
    </SidebarHeader>
    <SidebarContent>
      <SidebarGroup>
        {#snippet header()}
          <SidebarGroupLabel>Platform</SidebarGroupLabel>
        {/snippet}
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton isActive>
              {#snippet icon()}
                <Icon glyph={glyphs.home} />
              {/snippet}
              Home
            </SidebarMenuButton>
          </SidebarMenuItem>
          <SidebarMenuItem>
            <SidebarMenuButton>
              {#snippet icon()}
                <Icon glyph={glyphs.calendar} />
              {/snippet}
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
