<script lang="ts">
  import {
    ContextMenu,
    ContextMenuContent,
    ContextMenuTrigger,
    DropdownSeparator,
    MenuItem,
  } from "@zerx-ui/svelte";

  let { disabled = false }: { disabled?: boolean } = $props();
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 408px">
  <ContextMenu {disabled}>
    <ContextMenuTrigger
      style="display: grid; place-items: center; width: 320px; max-width: 100%; height: 180px; border: 1px dashed var(--zx-border); border-radius: var(--zx-radius-container); color: var(--zx-muted-foreground); font-size: 13px; user-select: none"
    >
      Right-click here
    </ContextMenuTrigger>
    <ContextMenuContent width={224}>
      <MenuItem value="cut" label="Cut" shortcut="mod+x" />
      <MenuItem value="copy" label="Copy" shortcut="mod+c" />
      <MenuItem value="paste" label="Paste" shortcut="mod+v" />
      <DropdownSeparator />
      <MenuItem value="delete" label="Delete" destructive />
    </ContextMenuContent>
  </ContextMenu>
</div>
