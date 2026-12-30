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
} from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { Callouts, Frame, Page, UserRow, Workspace, glyphs } from "./_shared.tsx";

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
                <SidebarMenuButton icon={<Icon glyph={glyphs.home} />} isActive>
                  Home
                </SidebarMenuButton>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon glyph={glyphs.calendar} />}>Calendar</SidebarMenuButton>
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
