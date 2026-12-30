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
} from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";
import { Frame, glyphs, Icon, IconAction, Page, Workspace } from "./_shared.tsx";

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

export default function ActionsAndBadges() {
  const [current, setCurrent] = createSignal("Release notes for 4.0");

  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <Workspace />
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Queues</SidebarGroupLabel>
            <SidebarGroupAction label="Search queues">
              <Icon glyph={search} />
            </SidebarGroupAction>
            <SidebarMenu>
              <For each={queues}>
                {(queue) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton
                      icon={<Icon glyph={queue.icon} />}
                      isActive={current() === queue.name}
                      onClick={() => setCurrent(queue.name)}
                    >
                      {queue.name}
                    </SidebarMenuButton>
                    <SidebarMenuBadge>{queue.count}</SidebarMenuBadge>
                  </SidebarMenuItem>
                )}
              </For>
            </SidebarMenu>
          </SidebarGroup>
          <SidebarGroup collapsible>
            <SidebarGroupLabel>Threads</SidebarGroupLabel>
            <SidebarGroupActions>
              <IconAction label="Filter threads" glyph={filter} />
              <IconAction label="New thread" glyph={plus} />
            </SidebarGroupActions>
            <SidebarMenu>
              <For each={threads}>
                {(thread) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton
                      status={current() === thread.name ? "active" : thread.status}
                      onClick={() => setCurrent(thread.name)}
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
                          <SidebarMenuAction aria-label={`More for ${thread.name}`}>
                            <Icon glyph={dots} />
                          </SidebarMenuAction>
                        </DropdownTrigger>
                        <DropdownContent class={SIDEBAR_POPUP} width={240} sideOffset={4}>
                          <MenuItem value="rename" label="Rename" />
                          <MenuItem value="mute" label="Mute thread" />
                          <MenuItem value="delete" label="Delete" destructive />
                        </DropdownContent>
                      </DropdownMenu>
                    </SidebarMenuActions>
                  </SidebarMenuItem>
                )}
              </For>
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <Page title={current()} />
    </Frame>
  );
}
