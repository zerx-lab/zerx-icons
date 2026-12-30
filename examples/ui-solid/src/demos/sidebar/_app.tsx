/** 几个布局示例共用的应用侧栏。 */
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
} from "@zerx-ui/solid";
import { createSignal, For, Show } from "solid-js";
import { Icon, Search, UserRow, Workspace, glyphs } from "./_shared.tsx";

const pages = [
  { name: "Home", icon: glyphs.home },
  { name: "Inbox", icon: glyphs.inbox, badge: 12 },
  { name: "Calendar", icon: glyphs.calendar },
  { name: "Analytics", icon: glyphs.chart },
];

const projects = ["Website redesign", "Mobile app", "Billing migration", "Customer research", "Quarterly planning"];

export function AppSidebar(props: SidebarProps) {
  const [current, setCurrent] = createSignal("Home");
  return (
    <Sidebar {...props}>
      <SidebarHeader>
        <Workspace />
        <Search />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Platform</SidebarGroupLabel>
          <SidebarMenu>
            <For each={pages}>
              {(page) => (
                <SidebarMenuItem>
                  <SidebarMenuButton
                    icon={<Icon glyph={page.icon} />}
                    isActive={current() === page.name}
                    onClick={() => setCurrent(page.name)}
                  >
                    {page.name}
                  </SidebarMenuButton>
                  <Show when={page.badge}>
                    <SidebarMenuBadge>{page.badge}</SidebarMenuBadge>
                  </Show>
                </SidebarMenuItem>
              )}
            </For>
          </SidebarMenu>
        </SidebarGroup>
        <SidebarGroup collapsible>
          <SidebarGroupLabel>Projects</SidebarGroupLabel>
          <SidebarGroupAction label="New project">
            <Icon glyph={plus} />
          </SidebarGroupAction>
          <SidebarMenu>
            <For each={projects}>
              {(project) => (
                <SidebarMenuItem>
                  <SidebarMenuButton
                    icon={<Icon glyph={glyphs.folder} />}
                    isActive={current() === project}
                    onClick={() => setCurrent(project)}
                  >
                    {project}
                  </SidebarMenuButton>
                  <DropdownMenu>
                    <DropdownTrigger>
                      <SidebarMenuAction showOnHover aria-label={`Options for ${project}`}>
                        <Icon glyph={dots} />
                      </SidebarMenuAction>
                    </DropdownTrigger>
                    <DropdownContent class={SIDEBAR_POPUP} width={240} sideOffset={4}>
                      <MenuItem value="rename" label="Rename" />
                      <MenuItem value="share" label="Share" />
                      <MenuItem value="delete" label="Delete" destructive />
                    </DropdownContent>
                  </DropdownMenu>
                </SidebarMenuItem>
              )}
            </For>
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <UserRow />
      </SidebarFooter>
    </Sidebar>
  );
}
