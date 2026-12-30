<script lang="ts">
  import { Slider } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-direction: column; gap: 24px; width: 288px">
  <Slider label="Volume" valuePosition="left" defaultValue={40} />
  <Slider label="Volume" valuePosition="right" defaultValue={60} />
  <Slider valuePosition="tooltip" defaultValue={50} />
</div>
