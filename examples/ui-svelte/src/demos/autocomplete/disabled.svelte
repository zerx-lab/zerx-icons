<script lang="ts">
  import { Autocomplete, AutocompleteInput } from "@zerx-ui/svelte";
</script>

<Autocomplete items={[]} defaultValue="Lisbon" disabled>
  <AutocompleteInput aria-label="City" style="width: 280px" />
</Autocomplete>
