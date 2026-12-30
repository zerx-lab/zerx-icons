<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import IconAction from "./_IconAction.svelte";
  import { glyphs } from "./_shared.ts";
  import Workspace from "./_Workspace.svelte";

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

  let current = $state("Release notes for 4.0");
</script>

<Frame>
  <Sidebar>
    <SidebarHeader>
      <Workspace />
    </SidebarHeader>
    <SidebarContent>
      <SidebarGroup>
        {#snippet header()}
          <SidebarGroupLabel>Queues</SidebarGroupLabel>
          <SidebarGroupAction label="Search queues">
            <Icon glyph={search} />
          </SidebarGroupAction>
        {/snippet}
        <SidebarMenu>
          {#each queues as queue (queue.name)}
            <SidebarMenuItem>
              <SidebarMenuButton isActive={current === queue.name} onclick={() => (current = queue.name)}>
                {#snippet icon()}
                  <Icon glyph={queue.icon} />
                {/snippet}
                {queue.name}
              </SidebarMenuButton>
              <SidebarMenuBadge>{queue.count}</SidebarMenuBadge>
            </SidebarMenuItem>
          {/each}
        </SidebarMenu>
      </SidebarGroup>
      <SidebarGroup collapsible>
        {#snippet header()}
          <SidebarGroupLabel>Threads</SidebarGroupLabel>
          <SidebarGroupActions>
            <IconAction label="Filter threads" glyph={filter} />
            <IconAction label="New thread" glyph={plus} />
          </SidebarGroupActions>
        {/snippet}
        <SidebarMenu>
          {#each threads as thread (thread.name)}
            <SidebarMenuItem>
              <SidebarMenuButton
                status={current === thread.name ? "active" : thread.status}
                onclick={() => (current = thread.name)}
              >
                {thread.name}
              </SidebarMenuButton>
              <SidebarMenuActions showOnHover>
                <SidebarMenuAction label="Pin">
                  <Icon glyph={pin} />
                </SidebarMenuAction>
                <SidebarMenuAction label="Resolve">
                  <Icon glyph={check} />
                </SidebarMenuAction>
                <DropdownMenu>
                  <DropdownTrigger>
                    {#snippet child(props)}
                      <SidebarMenuAction {...props} aria-label={`More for ${thread.name}`}>
                        <Icon glyph={dots} />
                      </SidebarMenuAction>
                    {/snippet}
                  </DropdownTrigger>
                  <DropdownContent class={SIDEBAR_POPUP} width={240} sideOffset={4}>
                    <MenuItem value="rename" label="Rename" />
                    <MenuItem value="mute" label="Mute thread" />
                    <MenuItem value="delete" label="Delete" destructive />
                  </DropdownContent>
                </DropdownMenu>
              </SidebarMenuActions>
            </SidebarMenuItem>
          {/each}
        </SidebarMenu>
      </SidebarGroup>
    </SidebarContent>
  </Sidebar>
  <Page title={current} />
</Frame>
