<script lang="ts">
  import {
    Combobox,
    ComboboxChips,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxList,
  } from "@zerx-ui/svelte";

  let labels = $state(["Bug", "Feature", "Design", "Docs"]);

  function create(query: string) {
    labels = [...labels, query];
    return { value: query, label: query };
  }
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 408px">
  <Combobox items={labels} multiple defaultValue={["Bug"]} onCreate={create}>
    <ComboboxChips aria-label="Labels" placeholder="Add a label…" style="width: 320px" />
    <ComboboxContent>
      <ComboboxList />
      <ComboboxEmpty>No label found</ComboboxEmpty>
    </ComboboxContent>
  </Combobox>
</div>
