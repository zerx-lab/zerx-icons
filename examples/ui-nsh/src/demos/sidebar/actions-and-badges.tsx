import { signal } from "nsh";
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  Icon,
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
} from "zerx-ui-nsh";

import { Frame, glyphs, IconAction, Page, Workspace } from "./_shared";

const threads = [
  { name: "Release notes for 4.0", status: "unread" },
  { name: "Onboarding checklist", status: "idle" },
  { name: "Search latency regression", status: "unread" },
  { name: "Design review", status: "idle" },
] as const;

const queues = [
  { name: "Assigned to me", icon: glyphs.inbox, count: "4" },
  { name: "Mentions", icon: glyphs.users, count: "18" },
  { name: "Starred", icon: glyphs.star, count: "2" },
];

export default function ActionsAndBadges() {
  const current = signal("Release notes for 4.0");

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
              <Icon name="search" />
            </SidebarGroupAction>
            <SidebarMenu>
              {queues.map((queue) => (
                <SidebarMenuItem>
                  <SidebarMenuButton
                    icon={<Icon d={queue.icon} />}
                    isActive={current() === queue.name}
                    onClick={() => current.set(queue.name)}
                  >
                    {queue.name}
                  </SidebarMenuButton>
                  <SidebarMenuBadge>{queue.count}</SidebarMenuBadge>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroup>
          <SidebarGroup collapsible>
            <SidebarGroupLabel>Threads</SidebarGroupLabel>
            <SidebarGroupActions>
              <IconAction label="Filter threads" name="filter" />
              <IconAction label="New thread" name="plus" />
            </SidebarGroupActions>
            <SidebarMenu>
              {threads.map((thread) => (
                <SidebarMenuItem>
                  <SidebarMenuButton
                    status={current() === thread.name ? "active" : thread.status}
                    onClick={() => current.set(thread.name)}
                  >
                    {thread.name}
                  </SidebarMenuButton>
                  <SidebarMenuActions showOnHover>
                    <SidebarMenuAction label="Pin">
                      <Icon name="pin" />
                    </SidebarMenuAction>
                    <SidebarMenuAction label="Resolve">
                      <Icon name="check" />
                    </SidebarMenuAction>
                    <DropdownMenu>
                      <DropdownTrigger>
                        <SidebarMenuAction label={`More for ${thread.name}`}>
                          <Icon name="dots" />
                        </SidebarMenuAction>
                      </DropdownTrigger>
                      <DropdownContent width={240} sideOffset={4}>
                        <MenuItem value="rename" label="Rename" />
                        <MenuItem value="mute" label="Mute thread" />
                        <MenuItem value="delete" label="Delete" destructive />
                      </DropdownContent>
                    </DropdownMenu>
                  </SidebarMenuActions>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <Page title={current()} />
    </Frame>
  );
}
