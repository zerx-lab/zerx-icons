<script setup lang="ts">
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "@zerx-ui/vue";
import { actions, panel } from "./shared.ts";

const recent = ["search", "toggle-theme", "new-file"];
</script>

<template>
  <div :style="panel">
    <CommandMenu :items="actions" :suggestions="recent" suggestions-label="Recent">
      <CommandMenuInput />
      <CommandMenuList>
        <CommandMenuEmpty>No matching action</CommandMenuEmpty>
      </CommandMenuList>
      <CommandMenuFooter />
    </CommandMenu>
  </div>
</template>
