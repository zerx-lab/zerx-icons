<script lang="ts">
  import { chevronsUpDown } from "@zerx-ui/core/glyphs";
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
</script>

<SidebarMenu>
  <SidebarMenuItem>
    <DropdownMenu>
      <DropdownTrigger>
        {#snippet child(props)}
          <SidebarMenuButton {...props}>
            {#snippet icon()}
              <span data-part="avatar" style="display: grid; place-items: center; font-size: 9px">AL</span>
            {/snippet}
            Ada Lovelace
            {#snippet trailing()}
              <span data-part="row-chevron" aria-hidden="true">
                <Icon glyph={chevronsUpDown} />
              </span>
            {/snippet}
          </SidebarMenuButton>
        {/snippet}
      </DropdownTrigger>
      <DropdownContent class={SIDEBAR_POPUP} side="top" sideOffset={6}>
        <MenuItem value="account" label="Account" />
        <MenuItem value="billing" label="Billing" />
        <MenuItem value="notifications" label="Notifications" />
        <DropdownSeparator />
        <MenuItem value="signout" label="Sign out" />
      </DropdownContent>
    </DropdownMenu>
  </SidebarMenuItem>
</SidebarMenu>
