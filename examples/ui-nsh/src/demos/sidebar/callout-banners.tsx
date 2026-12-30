import {
  Icon,
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "zerx-ui-nsh";

import { Callouts, Frame, glyphs, Page, UserRow, Workspace } from "./_shared";

export default function CalloutBanners() {
  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <Workspace />
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Platform</SidebarGroupLabel>
            <SidebarMenu>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.home} />} isActive>
                  Home
                </SidebarMenuButton>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.calendar} />}>Calendar</SidebarMenuButton>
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
  );
}
