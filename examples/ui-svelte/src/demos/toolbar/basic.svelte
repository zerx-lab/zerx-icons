<script lang="ts">
  import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator, ToolbarToggle } from "@zerx-ui/svelte";
</script>

{#snippet icon(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<Toolbar label="Text formatting">
  <ToolbarButton label="Undo" shortcut="mod+z">
    {@render icon("M8 5L4 9l4 4M4 9h10.5a5.5 5.5 0 0 1 0 11H11")}
  </ToolbarButton>
  <ToolbarButton label="Redo" shortcut="mod+shift+z">
    {@render icon("M16 5l4 4-4 4M20 9H9.5a5.5 5.5 0 0 0 0 11H13")}
  </ToolbarButton>
  <ToolbarSeparator />
  <ToolbarToggle label="Bold" shortcut="mod+b" defaultPressed>
    {@render icon("M7 5h6a3.5 3.5 0 0 1 0 7H7zM7 12h7a3.5 3.5 0 0 1 0 7H7z")}
  </ToolbarToggle>
  <ToolbarToggle label="Italic" shortcut="mod+i">
    {@render icon("M11 5h6M7 19h6M14 5l-4 14")}
  </ToolbarToggle>
  <ToolbarToggle label="Underline" shortcut="mod+u">
    {@render icon("M7 5v6a5 5 0 0 0 10 0V5M6 20h12")}
  </ToolbarToggle>
  <ToolbarSeparator />
  <ToolbarGroup type="single" defaultValue="left" label="Alignment">
    <ToolbarToggle value="left" label="Align left">
      {@render icon("M4 6h16M4 12h10M4 18h13")}
    </ToolbarToggle>
    <ToolbarToggle value="center" label="Align center">
      {@render icon("M4 6h16M7 12h10M5.5 18h13")}
    </ToolbarToggle>
    <ToolbarToggle value="right" label="Align right">
      {@render icon("M4 6h16M10 12h10M7 18h13")}
    </ToolbarToggle>
  </ToolbarGroup>
  <ToolbarSeparator />
  <ToolbarButton label="Insert link" shortcut="mod+k">
    {@render icon("M10 14a4 4 0 0 0 6 .4l3-3a4 4 0 0 0-5.7-5.7l-1.5 1.5M14 10a4 4 0 0 0-6-.4l-3 3a4 4 0 0 0 5.7 5.7l1.5-1.5")}
  </ToolbarButton>
</Toolbar>
