<script lang="ts">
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import Frame from "./_Frame.svelte";
  import Page from "./_Page.svelte";
  import { glyphs } from "./_shared.ts";
  import Workspace from "./_Workspace.svelte";

  const sections = [
    { name: "Getting started", icon: glyphs.book, pages: ["Installation", "Project structure", "Deployment"] },
    { name: "Components", icon: glyphs.folder, pages: ["Accordion", "Breadcrumb", "Sidebar", "Toolbar"] },
    { name: "Team", icon: glyphs.users, pages: ["Members", "Roles", "Audit log"] },
    { name: "Billing", icon: glyphs.card, pages: ["Plan", "Invoices", "Payment methods"] },
  ];

  let open = $state("Getting started");
  let page = $state("Installation");
</script>

<Frame>
  <Sidebar>
    <SidebarHeader>
      <Workspace />
    </SidebarHeader>
    <SidebarContent>
      <SidebarGroup>
        {#snippet header()}
          <SidebarGroupLabel>Documentation</SidebarGroupLabel>
        {/snippet}
        <SidebarMenu>
          {#each sections as section (section.name)}
            <SidebarMenuItem>
              <SidebarMenuButton
                aria-expanded={open === section.name}
                isActive={open !== section.name && section.pages.includes(page)}
                onclick={() => (open = open === section.name ? "" : section.name)}
              >
                {#snippet icon()}
                  <Icon glyph={section.icon} />
                {/snippet}
                {section.name}
                {#snippet trailing()}
                  <span data-part="row-chevron" data-open={open === section.name ? "" : undefined} aria-hidden="true">
                    <Icon glyph={chevronRight} />
                  </span>
                {/snippet}
              </SidebarMenuButton>
              <SidebarMenuSub open={open === section.name}>
                {#each section.pages as name (name)}
                  <SidebarMenuSubItem>
                    <SidebarMenuSubButton
                      href={`#${name.toLowerCase().replaceAll(" ", "-")}`}
                      isActive={page === name}
                      onclick={(event) => {
                        event.preventDefault();
                        page = name;
                      }}
                    >
                      {name}
                    </SidebarMenuSubButton>
                  </SidebarMenuSubItem>
                {/each}
              </SidebarMenuSub>
            </SidebarMenuItem>
          {/each}
        </SidebarMenu>
      </SidebarGroup>
    </SidebarContent>
  </Sidebar>
  <Page title={page} />
</Frame>
