<script lang="ts">
  import { Button, type ButtonVariant } from "@zerx-ui/svelte";

  let {
    variant = "primary",
    size = "default",
    label = "Get started",
    iconOnly = false,
    leadingIcon = false,
    trailing = "none",
    loading = false,
    active = false,
    disabled = false,
  }: {
    variant?: ButtonVariant;
    size?: "default" | "compact";
    label?: string;
    iconOnly?: boolean;
    leadingIcon?: boolean;
    trailing?: "none" | "icon" | "shortcut";
    loading?: boolean;
    active?: boolean;
    disabled?: boolean;
  } = $props();
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

{#snippet arrow()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M5 12h14M13 6l6 6-6 6" />
  </svg>
{/snippet}

<Button
  {variant}
  size={iconOnly ? (size === "compact" ? "icon-compact" : "icon") : size}
  label={iconOnly ? label : undefined}
  leadingIcon={leadingIcon ? plus : undefined}
  trailingIcon={trailing === "icon" ? arrow : undefined}
  shortcut={trailing === "shortcut" ? "⌘↵" : undefined}
  {loading}
  {active}
  {disabled}
>
  {#if iconOnly}{@render plus()}{:else}{label}{/if}
</Button>
