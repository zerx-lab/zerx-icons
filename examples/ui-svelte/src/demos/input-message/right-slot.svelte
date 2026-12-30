<script lang="ts">
  import { Button, InputMessage } from "@zerx-ui/svelte";

  const MODELS = ["Fast", "Balanced", "Thorough"];

  let value = $state("");
  let model = $state(1);
</script>

{#snippet picker()}
  <Button variant="ghost" size="compact" onClick={() => (model = (model + 1) % MODELS.length)}>{MODELS[model]}</Button>
{/snippet}

<div style="width: 100%; max-width: 520px">
  <InputMessage bind:value onSend={() => (value = "")} rightSlot={picker} />
</div>
