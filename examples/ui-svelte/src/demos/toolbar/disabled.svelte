<script lang="ts">
  import { Toolbar, ToolbarButton, ToolbarSeparator } from "@zerx-ui/svelte";
</script>

{#snippet icon(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<Toolbar label="History">
  <ToolbarButton label="Undo" shortcut="mod+z">
    {@render icon("M8 5L4 9l4 4M4 9h10.5a5.5 5.5 0 0 1 0 11H11")}
  </ToolbarButton>
  <ToolbarButton label="Redo" shortcut="mod+shift+z" disabled>
    {@render icon("M16 5l4 4-4 4M20 9H9.5a5.5 5.5 0 0 0 0 11H13")}
  </ToolbarButton>
  <ToolbarSeparator />
  <ToolbarButton label="Version history">
    {@render icon("M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2")}
  </ToolbarButton>
</Toolbar>
