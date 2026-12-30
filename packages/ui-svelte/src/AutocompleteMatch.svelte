<script lang="ts">
  import { autocompleteMatch } from "@zerx-ui/core/autocomplete";
  import type { AutocompleteMatchProps } from "./autocomplete";

  let { text, query }: AutocompleteMatchProps = $props();

  const parts = $derived(autocompleteMatch(text, query));
</script>

{#if parts[1]}{parts[0]}<span data-part="match">{parts[1]}</span>{parts[2]}{:else}{text}{/if}
