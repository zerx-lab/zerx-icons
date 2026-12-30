import { plus, search } from "@zerx-ui/core/glyphs";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupActions,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { Callouts, Frame, IconAction, Page, UserRow, Workspace, glyphs } from "./_shared.tsx";

const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];

export default function HeaderFooterHorizontal() {
  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <div data-part="bar">
            <Workspace />
            <IconAction label="Search" glyph={search} />
            <IconAction label="New document" glyph={plus} />
          </div>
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
        <SidebarFooter>
          <Callouts />
          <div data-part="bar">
            <UserRow />
            <SidebarGroupActions>
              <IconAction label="Invite people" glyph={glyphs.users} />
              <IconAction label="Favorites" glyph={glyphs.star} />
            </SidebarGroupActions>
          </div>
        </SidebarFooter>
      </Sidebar>
      <Page title="Product brief" />
    </Frame>
  );
}
