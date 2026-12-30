<script lang="ts">
  import { Slider } from "@zerx-ui/svelte";
</script>

<div style="width: 288px">
  <Slider
    size="default"
    variant="scrubber"
    label="Volume"
    defaultValue={50}
    formatValue={(value) => `${value}%`}
  />
</div>
