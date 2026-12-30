<script setup lang="ts">
import {
  DropdownContent,
  DropdownMenu,
  DropdownTrigger,
  MenuItem,
  Toolbar,
  ToolbarButton,
  ToolbarSeparator,
} from "@zerx-ui/vue";
import Icon from "./_Icon.vue";
</script>

<template>
  <Toolbar label="Document actions">
    <ToolbarButton shortcut="mod+z">Undo</ToolbarButton>
    <ToolbarSeparator />
    <ToolbarButton>
      <template #leadingIcon><Icon d="M5 5h14v10H10l-5 4z" /></template>
      Comment
    </ToolbarButton>
    <DropdownMenu>
      <DropdownTrigger>
        <ToolbarButton>
          Export
          <template #trailingIcon><Icon d="M6 9l6 6 6-6" /></template>
        </ToolbarButton>
      </DropdownTrigger>
      <DropdownContent :width="200">
        <MenuItem value="pdf" label="PDF document" />
        <MenuItem value="markdown" label="Markdown" />
        <MenuItem value="html" label="Web page" />
      </DropdownContent>
    </DropdownMenu>
  </Toolbar>
</template>
