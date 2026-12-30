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
  SidebarSeparator,
} from "zerx-ui-nsh";

import { Frame, glyphs, Page, Search, UserRow, Workspace } from "./_shared";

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
              <SidebarMenuButton variant="outline" icon={<Icon name="plus" />}>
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
                <SidebarMenuItem>
                  <SidebarMenuButton icon={<Icon d={glyphs.book} />} isActive={index === 0}>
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
              <SidebarMenuButton icon={<Icon d={glyphs.users} />}>Invite people</SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
          <UserRow />
        </SidebarFooter>
      </Sidebar>
      <Page title="Product brief" />
    </Frame>
  );
}
