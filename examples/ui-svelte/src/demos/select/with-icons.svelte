<script lang="ts">
  import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
  } from "@zerx-ui/svelte";
</script>

{#snippet bell()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15zM10 21h4" />
  </svg>
{/snippet}
{#snippet mail()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M4 6h16v12H4zM4 7l8 6 8-6" />
  </svg>
{/snippet}
{#snippet phone()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M8 3h8v18H8zM11 18h2" />
  </svg>
{/snippet}
{#snippet mute()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M5 5l14 14M6 16V11a6 6 0 0 1 9-5.2M18 11v4M10 21h4" />
  </svg>
{/snippet}

<div style="display: flex; justify-content: center; align-items: flex-start; height: 228px">
  <Select>
    <SelectTrigger aria-label="Notification channel" icon={bell} placeholder="Notify me by" style="width: 200px" />
    <SelectContent>
      <SelectItem value="email" label="Email" icon={mail} />
      <SelectItem value="push" label="Push" icon={phone} />
      <SelectItem value="app" label="In app" icon={bell} />
      <SelectItem value="none" label="Nothing" icon={mute} />
    </SelectContent>
  </Select>
</div>
