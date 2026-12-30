<script lang="ts">
  import {
    Autocomplete,
    AutocompleteContent,
    AutocompleteEmpty,
    AutocompleteInput,
    AutocompleteList,
  } from "@zerx-ui/svelte";

  const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
  <Autocomplete items={cities}>
    <AutocompleteInput aria-label="City" placeholder="Where to?" style="width: 280px" />
    <AutocompleteContent>
      <AutocompleteList />
      <AutocompleteEmpty>No suggestion, your text is kept</AutocompleteEmpty>
    </AutocompleteContent>
  </Autocomplete>
</div>
