<script setup lang="ts">
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "@zerx-ui/vue";
import { actions, panel } from "./shared.ts";
</script>

<template>
  <div :style="panel">
    <CommandMenu :items="actions">
      <CommandMenuInput />
      <CommandMenuList>
        <CommandMenuEmpty>No matching action</CommandMenuEmpty>
      </CommandMenuList>
      <CommandMenuFooter />
    </CommandMenu>
  </div>
</template>
