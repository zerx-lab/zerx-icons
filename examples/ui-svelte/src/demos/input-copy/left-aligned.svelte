<script lang="ts">
  import { InputCopy } from "@zerx-ui/svelte";

  const command = "npm i ../zerx-ui/dist/ui-core.tgz ../zerx-ui/dist/ui-react.tgz";
</script>

<div style="display: flex; flex-direction: column; gap: 16px; width: 288px; max-width: 100%">
  <InputCopy align="left" value={command} />
  <InputCopy align="left" variant="button" value={command} />
</div>
