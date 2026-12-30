import { signal } from "nsh";
import {
  Icon,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarRowChevron,
} from "zerx-ui-nsh";

import { Frame, glyphs, Page, Workspace } from "./_shared";

const sections = [
  { name: "Getting started", icon: glyphs.book, pages: ["Installation", "Project structure", "Deployment"] },
  { name: "Components", icon: glyphs.folder, pages: ["Accordion", "Breadcrumb", "Sidebar", "Toolbar"] },
  { name: "Team", icon: glyphs.users, pages: ["Members", "Roles", "Audit log"] },
  { name: "Billing", icon: glyphs.card, pages: ["Plan", "Invoices", "Payment methods"] },
];

export default function Nesting() {
  const open = signal("Getting started");
  const page = signal("Installation");

  return (
    <Frame>
      <Sidebar>
        <SidebarHeader>
          <Workspace />
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Documentation</SidebarGroupLabel>
            <SidebarMenu>
              {sections.map((section) => (
                <SidebarMenuItem>
                  <SidebarMenuButton
                    icon={<Icon d={section.icon} />}
                    isActive={open() !== section.name && section.pages.includes(page())}
                    onClick={() => open.set(open() === section.name ? "" : section.name)}
                  >
                    {section.name}
                    <SidebarRowChevron open={open() === section.name} />
                  </SidebarMenuButton>
                  <SidebarMenuSub open={open() === section.name}>
                    {section.pages.map((name) => (
                      <SidebarMenuSubItem>
                        <SidebarMenuSubButton
                          href={`#${name.toLowerCase().replaceAll(" ", "-")}`}
                          isActive={page() === name}
                          onClick={() => page.set(name)}
                        >
                          {name}
                        </SidebarMenuSubButton>
                      </SidebarMenuSubItem>
                    ))}
                  </SidebarMenuSub>
                </SidebarMenuItem>
              ))}
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <Page title={page()} />
    </Frame>
  );
}
