import {
  Icon,
  Sidebar,
  SidebarBar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupAction,
  SidebarGroupActions,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuActions,
  SidebarMenuBadge,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarRowChevron,
} from "zerx-ui-nsh";

import { Frame, glyphs, IconAction, Page, UserRow, Workspace } from "./_shared";

export default function Alignment() {
  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <SidebarBar>
            <Workspace />
            <IconAction label="Search" name="search" />
            <IconAction label="New page" name="plus" />
          </SidebarBar>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup collapsible>
            <SidebarGroupLabel>One action</SidebarGroupLabel>
            <SidebarGroupAction label="New page">
              <Icon name="plus" />
            </SidebarGroupAction>
            <SidebarMenu>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.inbox} />}>Count</SidebarMenuButton>
                <SidebarMenuBadge>24</SidebarMenuBadge>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.folder} />}>Action</SidebarMenuButton>
                <SidebarMenuAction label="Options">
                  <Icon name="dots" />
                </SidebarMenuAction>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.book} />}>
                  Children
                  <SidebarRowChevron open />
                </SidebarMenuButton>
                <SidebarMenuSub>
                  <SidebarMenuSubItem>
                    <SidebarMenuSubButton isActive>Sub page with count</SidebarMenuSubButton>
                    <SidebarMenuBadge>3</SidebarMenuBadge>
                  </SidebarMenuSubItem>
                  <SidebarMenuSubItem>
                    <SidebarMenuSubButton>Sub page with action</SidebarMenuSubButton>
                    <SidebarMenuAction label="Pin">
                      <Icon name="pin" />
                    </SidebarMenuAction>
                  </SidebarMenuSubItem>
                </SidebarMenuSub>
              </SidebarMenuItem>
            </SidebarMenu>
          </SidebarGroup>
          <SidebarGroup collapsible>
            <SidebarGroupLabel>Three actions</SidebarGroupLabel>
            <SidebarGroupActions>
              <IconAction label="Filter" name="filter" />
              <IconAction label="Display options" name="sliders" />
              <IconAction label="Add" name="plus" />
            </SidebarGroupActions>
            <SidebarMenu>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.star} />}>Count and action</SidebarMenuButton>
                <SidebarMenuAction label="Options">
                  <Icon name="dots" />
                </SidebarMenuAction>
                <SidebarMenuBadge>7</SidebarMenuBadge>
              </SidebarMenuItem>
              <SidebarMenuItem>
                <SidebarMenuButton icon={<Icon d={glyphs.users} />}>Three actions</SidebarMenuButton>
                <SidebarMenuActions>
                  <SidebarMenuAction label="Pin">
                    <Icon name="pin" />
                  </SidebarMenuAction>
                  <SidebarMenuAction label="Filter">
                    <Icon name="filter" />
                  </SidebarMenuAction>
                  <SidebarMenuAction label="Options">
                    <Icon name="dots" />
                  </SidebarMenuAction>
                </SidebarMenuActions>
              </SidebarMenuItem>
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <SidebarBar>
            <UserRow />
            <IconAction label="Preferences" name="sliders" />
          </SidebarBar>
        </SidebarFooter>
      </Sidebar>
      <Page title="Alignment" note="Every trailing icon, from the header to the footer, lands on the same columns." />
    </Frame>
  );
}
