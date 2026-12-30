<script lang="ts">
  import { colorChannelBehavior, colorInputAttrs, type ChannelSpec } from "@zerx-ui/core/color-picker";
  import { behavior } from "./adapter.svelte";

  let { spec, value, onCommit }: { spec: ChannelSpec; value: number; onCommit: (value: number) => void } = $props();

  const channel = behavior(colorChannelBehavior, () => ({ spec, value, onCommit }));
</script>

<input type="text" inputmode="decimal" autocomplete="off" {...colorInputAttrs(spec.label)} {@attach channel} />
