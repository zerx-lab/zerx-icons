<script lang="ts">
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
    type SidebarProps,
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Search from "./_Search.svelte";
  import { glyphs } from "./_shared.ts";
  import UserRow from "./_UserRow.svelte";
  import Workspace from "./_Workspace.svelte";

  /** 几个布局示例共用的应用侧栏。 */
  let props: SidebarProps = $props();

  const pages = [
    { name: "Home", icon: glyphs.home },
    { name: "Inbox", icon: glyphs.inbox, badge: 12 },
    { name: "Calendar", icon: glyphs.calendar },
    { name: "Analytics", icon: glyphs.chart },
  ];

  const projects = ["Website redesign", "Mobile app", "Billing migration", "Customer research", "Quarterly planning"];

  let current = $state("Home");
</script>

<Sidebar {...props}>
  <SidebarHeader>
    <Workspace />
    <Search />
  </SidebarHeader>
  <SidebarContent>
    <SidebarGroup>
      {#snippet header()}
        <SidebarGroupLabel>Platform</SidebarGroupLabel>
      {/snippet}
      <SidebarMenu>
        {#each pages as page (page.name)}
          <SidebarMenuItem>
            <SidebarMenuButton isActive={current === page.name} onclick={() => (current = page.name)}>
              {#snippet icon()}
                <Icon glyph={page.icon} />
              {/snippet}
              {page.name}
            </SidebarMenuButton>
            {#if page.badge}<SidebarMenuBadge>{page.badge}</SidebarMenuBadge>{/if}
          </SidebarMenuItem>
        {/each}
      </SidebarMenu>
    </SidebarGroup>
    <SidebarGroup collapsible>
      {#snippet header()}
        <SidebarGroupLabel>Projects</SidebarGroupLabel>
        <SidebarGroupAction label="New project">
          <Icon glyph={plus} />
        </SidebarGroupAction>
      {/snippet}
      <SidebarMenu>
        {#each projects as project (project)}
          <SidebarMenuItem>
            <SidebarMenuButton isActive={current === project} onclick={() => (current = project)}>
              {#snippet icon()}
                <Icon glyph={glyphs.folder} />
              {/snippet}
              {project}
            </SidebarMenuButton>
            <DropdownMenu>
              <DropdownTrigger>
                {#snippet child(props)}
                  <SidebarMenuAction {...props} showOnHover aria-label={`Options for ${project}`}>
                    <Icon glyph={dots} />
                  </SidebarMenuAction>
                {/snippet}
              </DropdownTrigger>
              <DropdownContent class={SIDEBAR_POPUP} width={240} sideOffset={4}>
                <MenuItem value="rename" label="Rename" />
                <MenuItem value="share" label="Share" />
                <MenuItem value="delete" label="Delete" destructive />
              </DropdownContent>
            </DropdownMenu>
          </SidebarMenuItem>
        {/each}
      </SidebarMenu>
    </SidebarGroup>
  </SidebarContent>
  <SidebarFooter>
    <UserRow />
  </SidebarFooter>
</Sidebar>
