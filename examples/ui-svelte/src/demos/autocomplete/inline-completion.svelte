<script lang="ts">
  import {
    Autocomplete,
    AutocompleteContent,
    AutocompleteInput,
    AutocompleteList,
  } from "@zerx-ui/svelte";

  const commands = ["git checkout", "git cherry-pick", "git commit", "git fetch", "git rebase", "git stash"];
  const modes = [
    { inlineComplete: true, label: "With inline completion" },
    { inlineComplete: false, label: "Without" },
  ];
</script>

<div style="display: flex; flex-direction: column; justify-content: flex-start; align-items: center; gap: 16px; height: 428px">
  {#each modes as { inlineComplete, label } (label)}
    <Autocomplete items={commands} {inlineComplete}>
      <AutocompleteInput aria-label={label} placeholder={label} style="width: 280px" />
      <AutocompleteContent>
        <AutocompleteList />
      </AutocompleteContent>
    </Autocomplete>
  {/each}
</div>
