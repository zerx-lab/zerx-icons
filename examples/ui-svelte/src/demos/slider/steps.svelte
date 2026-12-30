<script lang="ts">
  import { Slider } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-direction: column; gap: 16px; width: 288px">
  <Slider defaultValue={50} step={25} showSteps />
  <Slider defaultValue={50} step={10} showSteps />
</div>
