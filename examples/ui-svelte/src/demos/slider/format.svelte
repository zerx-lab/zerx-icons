<script lang="ts">
  import { Slider } from "@zerx-ui/svelte";
</script>

<div style="width: 288px">
  <Slider size="compact" label="Opacity" defaultValue={75} formatValue={(value) => `${value}%`} />
</div>
