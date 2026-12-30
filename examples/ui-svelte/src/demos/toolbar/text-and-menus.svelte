<script lang="ts">
  import { DropdownContent, DropdownMenu, DropdownTrigger, MenuItem, Toolbar, ToolbarButton, ToolbarSeparator } from "@zerx-ui/svelte";
</script>

{#snippet icon(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<Toolbar label="Document actions">
  <ToolbarButton shortcut="mod+z">Undo</ToolbarButton>
  <ToolbarSeparator />
  <ToolbarButton>
    {#snippet leadingIcon()}
      {@render icon("M5 5h14v10H10l-5 4z")}
    {/snippet}
    Comment
  </ToolbarButton>
  <DropdownMenu>
    <DropdownTrigger>
      {#snippet child(props)}
        <ToolbarButton {...props}>
          {#snippet trailingIcon()}
            {@render icon("M6 9l6 6 6-6")}
          {/snippet}
          Export
        </ToolbarButton>
      {/snippet}
    </DropdownTrigger>
    <DropdownContent width={200}>
      <MenuItem value="pdf" label="PDF document" />
      <MenuItem value="markdown" label="Markdown" />
      <MenuItem value="html" label="Web page" />
    </DropdownContent>
  </DropdownMenu>
</Toolbar>
