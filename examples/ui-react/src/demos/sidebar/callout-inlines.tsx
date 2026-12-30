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

export default function CalloutInlines() {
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
                <SidebarMenuButton icon={<Icon glyph={glyphs.chart} />}>Analytics</SidebarMenuButton>
              </SidebarMenuItem>
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <Callouts />
          <UserRow />
        </SidebarFooter>
      </Sidebar>
      <Page title="Home" note="Hover the pile to fan it out. Dismiss a card and the next one moves up." />
    </Frame>
  );
}
