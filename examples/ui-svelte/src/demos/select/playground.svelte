<script lang="ts">
  import { Select, SelectContent, SelectItem, SelectTrigger, type SelectVariant } from "@zerx-ui/svelte";

  let {
    variant = "bordered",
    icon = false,
    error = false,
    disabled = false,
  }: { variant?: SelectVariant; icon?: boolean; error?: boolean; disabled?: boolean } = $props();

  const shown = $derived(icon ? folder : undefined);
</script>

{#snippet folder()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
  </svg>
{/snippet}

<div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
  <Select {disabled}>
    <SelectTrigger
      {variant}
      aria-label="Project"
      placeholder="Choose a project"
      icon={shown}
      error={error ? "Choose a project to continue." : undefined}
      style="width: 220px"
    />
    <SelectContent>
      <SelectItem value="website" label="Website" icon={shown} />
      <SelectItem value="mobile" label="Mobile app" icon={shown} />
      <SelectItem value="api" label="Public API" icon={shown} />
      <SelectItem value="docs" label="Documentation" icon={shown} />
    </SelectContent>
  </Select>
</div>
