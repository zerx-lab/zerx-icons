<script lang="ts">
  import {
    Toolbar,
    ToolbarButton,
    ToolbarGroup,
    ToolbarSeparator,
    ToolbarToggle,
    type ToolbarOrientation,
    type ToolbarVariant,
  } from "@zerx-ui/svelte";

  let {
    orientation = "horizontal",
    variant = "outline",
    loop = true,
  }: {
    orientation?: ToolbarOrientation;
    variant?: ToolbarVariant;
    loop?: boolean;
  } = $props();
</script>

{#snippet icon(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<Toolbar label="Text formatting" {orientation} {variant} {loop}>
  <ToolbarButton label="Undo" shortcut="mod+z">
    {@render icon("M8 5L4 9l4 4M4 9h10.5a5.5 5.5 0 0 1 0 11H11")}
  </ToolbarButton>
  <ToolbarSeparator />
  <ToolbarToggle label="Bold" shortcut="mod+b">
    {@render icon("M7 5h6a3.5 3.5 0 0 1 0 7H7zM7 12h7a3.5 3.5 0 0 1 0 7H7z")}
  </ToolbarToggle>
  <ToolbarToggle label="Italic" shortcut="mod+i">
    {@render icon("M11 5h6M7 19h6M14 5l-4 14")}
  </ToolbarToggle>
  <ToolbarSeparator />
  <ToolbarGroup type="single" defaultValue="left" label="Alignment">
    <ToolbarToggle value="left" label="Align left">
      {@render icon("M4 6h16M4 12h10M4 18h13")}
    </ToolbarToggle>
    <ToolbarToggle value="right" label="Align right">
      {@render icon("M4 6h16M10 12h10M7 18h13")}
    </ToolbarToggle>
  </ToolbarGroup>
</Toolbar>
