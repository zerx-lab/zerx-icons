<script setup lang="ts">
import { Autocomplete, AutocompleteContent, AutocompleteInput, AutocompleteList } from "@zerx-ui/vue";

const commands = ["git checkout", "git cherry-pick", "git commit", "git fetch", "git rebase", "git stash"];
const modes = [
  { inlineComplete: true, label: "With inline completion" },
  { inlineComplete: false, label: "Without" },
];
</script>

<template>
  <div style="display: flex; flex-direction: column; justify-content: flex-start; align-items: center; gap: 16px; height: 428px">
    <Autocomplete v-for="mode in modes" :key="mode.label" :items="commands" :inline-complete="mode.inlineComplete">
      <AutocompleteInput :aria-label="mode.label" :placeholder="mode.label" style="width: 280px" />
      <AutocompleteContent>
        <AutocompleteList />
      </AutocompleteContent>
    </Autocomplete>
  </div>
</template>
