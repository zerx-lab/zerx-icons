<script lang="ts">
  import {
    Combobox,
    ComboboxChips,
    ComboboxContent,
    ComboboxEmpty,
    ComboboxList,
  } from "@zerx-ui/svelte";

  const teammates = ["Ada Okafor", "Ben Ruiz", "Chloe Martin", "Dmitri Novak", "Emi Tanaka"];
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 408px">
  <Combobox items={teammates} multiple hideSelected defaultValue={["Ada Okafor"]}>
    <ComboboxChips aria-label="Reviewers" placeholder="Add a reviewer…" style="width: 320px" />
    <ComboboxContent>
      <ComboboxList />
      <ComboboxEmpty allSelected="Everyone is added">No teammate found</ComboboxEmpty>
    </ComboboxContent>
  </Combobox>
</div>
