<script lang="ts">
  import { InputMessage, InputMessageAttach } from "@zerx-ui/svelte";

  let value = $state("");
  let files = $state.raw<File[]>([]);
</script>

{#snippet attach()}<InputMessageAttach />{/snippet}

<div style="width: 100%; max-width: 520px">
  <InputMessage
    bind:value
    bind:files
    leftSlot={attach}
    onSend={() => {
      value = "";
      files = [];
    }}
  />
</div>
