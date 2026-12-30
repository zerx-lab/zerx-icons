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
} from "@zerx-ui/solid";
import { For } from "solid-js";
import { Callouts, Frame, glyphs, Icon, IconAction, Page, UserRow, Workspace } from "./_shared.tsx";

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
              <For each={documents}>
                {(name, index) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton icon={<Icon glyph={glyphs.book} />} isActive={index() === 0}>
                      {name}
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                )}
              </For>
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
