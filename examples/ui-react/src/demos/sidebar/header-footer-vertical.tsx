import { plus } from "@zerx-ui/core/glyphs";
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
  SidebarSeparator,
} from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { Frame, Page, Search, UserRow, Workspace, glyphs } from "./_shared.tsx";

const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];

export default function HeaderFooterVertical() {
  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <Workspace />
          <Search />
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton variant="outline" icon={<Icon glyph={plus} />}>
                New document
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Documents</SidebarGroupLabel>
            <SidebarMenu>
              {documents.map((name, index) => (
                <SidebarMenuItem key={name}>
                  <SidebarMenuButton icon={<Icon glyph={glyphs.book} />} isActive={index === 0}>
                    {name}
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
        <SidebarSeparator />
        <SidebarFooter>
          <SidebarMenu>
            <SidebarMenuItem>
              <SidebarMenuButton icon={<Icon glyph={glyphs.users} />}>Invite people</SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
          <UserRow />
        </SidebarFooter>
      </Sidebar>
      <Page title="Product brief" />
    </Frame>
  );
}
