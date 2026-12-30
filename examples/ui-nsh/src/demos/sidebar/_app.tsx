// 几个布局示例共用的应用侧栏。
import { signal } from "nsh";
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  Icon,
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
  type SidebarVariant,
} from "zerx-ui-nsh";

import { glyphs, Search, UserRow, Workspace } from "./_shared";

const pages = [
  { name: "Home", icon: glyphs.home },
  { name: "Inbox", icon: glyphs.inbox, badge: "12" },
  { name: "Calendar", icon: glyphs.calendar },
  { name: "Analytics", icon: glyphs.chart },
];

const projects = ["Website redesign", "Mobile app", "Billing migration", "Customer research", "Quarterly planning"];

export function AppSidebar(props: { variant?: SidebarVariant }) {
  const current = signal("Home");
  return (
    <Sidebar variant={props.variant}>
      <SidebarHeader>
        <Workspace />
        <Search />
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          <SidebarGroupLabel>Platform</SidebarGroupLabel>
          <SidebarMenu>
            {pages.map((page) => (
              <SidebarMenuItem>
                <SidebarMenuButton
                  icon={<Icon d={page.icon} />}
                  isActive={current() === page.name}
                  onClick={() => current.set(page.name)}
                >
                  {page.name}
                </SidebarMenuButton>
                {page.badge ? <SidebarMenuBadge>{page.badge}</SidebarMenuBadge> : null}
              </SidebarMenuItem>
            ))}
          </SidebarMenu>
        </SidebarGroup>
        <SidebarGroup collapsible>
          <SidebarGroupLabel>Projects</SidebarGroupLabel>
          <SidebarGroupAction label="New project">
            <Icon name="plus" />
          </SidebarGroupAction>
          <SidebarMenu>
            {projects.map((project) => (
              <SidebarMenuItem>
                <SidebarMenuButton
                  icon={<Icon d={glyphs.folder} />}
                  isActive={current() === project}
                  onClick={() => current.set(project)}
                >
                  {project}
                </SidebarMenuButton>
                <DropdownMenu>
                  <DropdownTrigger>
                    <SidebarMenuAction showOnHover label={`Options for ${project}`}>
                      <Icon name="dots" />
                    </SidebarMenuAction>
                  </DropdownTrigger>
                  <DropdownContent width={240} sideOffset={4}>
                    <MenuItem value="rename" label="Rename" />
                    <MenuItem value="share" label="Share" />
                    <MenuItem value="delete" label="Delete" destructive />
                  </DropdownContent>
                </DropdownMenu>
              </SidebarMenuItem>
            ))}
          </SidebarMenu>
        </SidebarGroup>
      </SidebarContent>
      <SidebarFooter>
        <UserRow />
      </SidebarFooter>
    </Sidebar>
  );
}
