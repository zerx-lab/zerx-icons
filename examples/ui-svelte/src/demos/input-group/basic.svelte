<script lang="ts">
  import { InputField, InputGroup } from "@zerx-ui/svelte";
</script>

{#snippet search()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20" />
  </svg>
{/snippet}

<InputGroup>
  <InputField label="Search" placeholder="Search teamspaces…" icon={search} />
</InputGroup>
