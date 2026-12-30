<script lang="ts">
  import { Button, KbdGroup, useKeyboardShortcut } from "@zerx-ui/svelte";

  const SAVE = "mod+s";

  let saved = $state(0);
  let scope = $state<HTMLDivElement>();
  const save = () => saved++;
  useKeyboardShortcut(SAVE, save, { scope: () => scope ?? null });
</script>

{#snippet keys()}
  <KbdGroup keys={SAVE} />
{/snippet}

<div bind:this={scope} style="display: flex; flex-direction: column; align-items: center; gap: 12px">
  <div style="display: flex; gap: 8px">
    <input
      aria-label="Title"
      value="Weekly notes"
      style="height: var(--zx-control); padding: 0 12px; border: 1px solid var(--zx-border); border-radius: var(--zx-radius-control); background: transparent; color: inherit; font: inherit"
    />
    <Button variant="secondary" trailingIcon={keys} onClick={save}>Save</Button>
  </div>
  <p aria-live="polite" style="margin: 0; font-size: 13px; color: var(--zx-muted-foreground)">
    {saved === 0 ? "Nothing saved yet" : `Saved ${saved} ${saved === 1 ? "time" : "times"}`}
  </p>
</div>
