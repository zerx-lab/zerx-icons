<script lang="ts">
  import { Button, KbdGroup } from "@zerx-ui/svelte";
</script>

{#snippet keys()}
  <KbdGroup keys="mod+enter" tone="inverted" />
{/snippet}

<Button trailingIcon={keys}>Send</Button>
