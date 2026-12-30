<script setup lang="ts">
import { Button, DropdownContent, DropdownMenu, DropdownSeparator, DropdownTrigger, MenuItem } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 288px">
    <DropdownMenu>
      <DropdownTrigger>
        <Button variant="secondary">Options</Button>
      </DropdownTrigger>
      <DropdownContent>
        <MenuItem value="edit" label="Edit" shortcut="mod+e" />
        <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
        <MenuItem value="archive" label="Archive" />
        <MenuItem value="move" label="Move" disabled />
        <DropdownSeparator />
        <MenuItem value="delete" label="Delete" destructive />
      </DropdownContent>
    </DropdownMenu>
  </div>
</template>
