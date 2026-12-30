<script lang="ts">
  import { chevronDown } from "@zerx-ui/core/glyphs";
  import { SIDEBAR_POPUP } from "@zerx-ui/core/sidebar";
  import {
    DropdownContent,
    DropdownMenu,
    DropdownSeparator,
    DropdownTrigger,
    MenuItem,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarTrigger,
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";

  const workspaces = ["Northwind", "Fabrikam", "Contoso"];

  let name = $state("Northwind");
</script>

<div data-part="workspace">
  <SidebarMenu>
    <SidebarMenuItem>
      <DropdownMenu>
        <DropdownTrigger>
          {#snippet child(props)}
            <SidebarMenuButton {...props}>
              {name}
              {#snippet trailing()}
                <span data-part="workspace-chevron" aria-hidden="true">
                  <Icon glyph={chevronDown} />
                </span>
              {/snippet}
            </SidebarMenuButton>
          {/snippet}
        </DropdownTrigger>
        <DropdownContent class={SIDEBAR_POPUP}>
          {#each workspaces as item (item)}
            <MenuItem value={item} label={item} checked={item === name} onSelect={() => (name = item)} />
          {/each}
          <DropdownSeparator />
          <MenuItem value="new" label="New workspace" />
        </DropdownContent>
      </DropdownMenu>
    </SidebarMenuItem>
  </SidebarMenu>
  <span data-part="workspace-mark" aria-hidden="true">{name.charAt(0)}</span>
  <span data-part="workspace-trigger">
    <SidebarTrigger size="icon-compact" />
  </span>
</div>
