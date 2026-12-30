import {
  Icon,
  Sidebar,
  SidebarBar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupActions,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from "zerx-ui-nsh";

import { Callouts, Frame, glyphs, IconAction, Page, UserRow, Workspace } from "./_shared";

const documents = ["Product brief", "Research notes", "Launch plan", "Meeting minutes"];

export default function HeaderFooterHorizontal() {
  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <SidebarBar>
            <Workspace />
            <IconAction label="Search" name="search" />
            <IconAction label="New document" name="plus" />
          </SidebarBar>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Documents</SidebarGroupLabel>
            <SidebarMenu>
              {documents.map((name, index) => (
                <SidebarMenuItem>
                  <SidebarMenuButton icon={<Icon d={glyphs.book} />} isActive={index === 0}>
                    {name}
                  </SidebarMenuButton>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <Callouts />
          <SidebarBar>
            <UserRow />
            <SidebarGroupActions>
              <IconAction label="Invite people" d={glyphs.users} />
              <IconAction label="Favorites" d={glyphs.star} />
            </SidebarGroupActions>
          </SidebarBar>
        </SidebarFooter>
      </Sidebar>
      <Page title="Product brief" />
    </Frame>
  );
}
