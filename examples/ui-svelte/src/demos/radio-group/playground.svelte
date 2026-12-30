<script lang="ts">
  import { RadioGroup, RadioItem } from "@zerx-ui/svelte";

  let { size = "default" }: { size?: "default" | "compact" } = $props();
</script>

<RadioGroup ariaLabel="Digest frequency" defaultValue="daily" size={size === "default" ? undefined : size}>
  <RadioItem value="daily" label="Daily" />
  <RadioItem value="weekly" label="Weekly" />
  <RadioItem value="monthly" label="Monthly" />
</RadioGroup>
