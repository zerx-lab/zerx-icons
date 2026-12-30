import { chevronRight } from "@zerx-ui/core/glyphs";
import {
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
} from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";
import { Frame, glyphs, Icon, Page, Workspace } from "./_shared.tsx";

const sections = [
  { name: "Getting started", icon: glyphs.book, pages: ["Installation", "Project structure", "Deployment"] },
  { name: "Components", icon: glyphs.folder, pages: ["Accordion", "Breadcrumb", "Sidebar", "Toolbar"] },
  { name: "Team", icon: glyphs.users, pages: ["Members", "Roles", "Audit log"] },
  { name: "Billing", icon: glyphs.card, pages: ["Plan", "Invoices", "Payment methods"] },
];

export default function Nesting() {
  const [open, setOpen] = createSignal("Getting started");
  const [page, setPage] = createSignal("Installation");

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
              <For each={sections}>
                {(section) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton
                      icon={<Icon glyph={section.icon} />}
                      aria-expanded={open() === section.name}
                      isActive={open() !== section.name && section.pages.includes(page())}
                      onClick={() => setOpen(open() === section.name ? "" : section.name)}
                    >
                      {section.name}
                      <span data-part="row-chevron" data-open={open() === section.name ? "" : undefined} aria-hidden="true">
                        <Icon glyph={chevronRight} />
                      </span>
                    </SidebarMenuButton>
                    <SidebarMenuSub open={open() === section.name}>
                      <For each={section.pages}>
                        {(name) => (
                          <SidebarMenuSubItem>
                            <SidebarMenuSubButton
                              href={`#${name.toLowerCase().replaceAll(" ", "-")}`}
                              isActive={page() === name}
                              onClick={(event) => {
                                event.preventDefault();
                                setPage(name);
                              }}
                            >
                              {name}
                            </SidebarMenuSubButton>
                          </SidebarMenuSubItem>
                        )}
                      </For>
                    </SidebarMenuSub>
                  </SidebarMenuItem>
                )}
              </For>
            </SidebarMenu>
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <Page title={page()} />
    </Frame>
  );
}
