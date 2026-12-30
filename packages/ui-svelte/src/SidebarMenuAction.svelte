<script lang="ts">
  import type { SidebarMenuActionProps } from "./sidebar";
  import SidebarAction from "./SidebarAction.svelte";

  let { showOnHover = false, ref = $bindable(), ...props }: SidebarMenuActionProps = $props();
</script>

<SidebarAction {...props} bind:ref name="menu-action" data-show-on-hover={showOnHover ? "" : undefined} />
