<script setup lang="ts">
import {
  Button,
  CommandMenu,
  CommandMenuDialog,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
} from "@zerx-ui/vue";
import { ref } from "vue";
import { actions } from "./shared.ts";

const open = ref(false);
</script>

<template>
  <Button variant="secondary" shortcut="mod+p" @click="open = true">Open command menu</Button>
  <CommandMenuDialog v-model:open="open" shortcut="mod+p">
    <CommandMenu :items="actions">
      <CommandMenuInput />
      <CommandMenuList>
        <CommandMenuEmpty>No matching action</CommandMenuEmpty>
      </CommandMenuList>
      <CommandMenuFooter />
    </CommandMenu>
  </CommandMenuDialog>
</template>
