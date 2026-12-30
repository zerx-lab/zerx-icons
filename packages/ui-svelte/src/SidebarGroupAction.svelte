<script lang="ts">
  import type { SidebarGroupActionProps } from "./sidebar";
  import SidebarAction from "./SidebarAction.svelte";

  let { ref = $bindable(), ...props }: SidebarGroupActionProps = $props();
</script>

<SidebarAction {...props} bind:ref name="group-action" />
