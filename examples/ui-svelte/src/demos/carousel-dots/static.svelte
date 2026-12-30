<script lang="ts">
  import { CarouselDots } from "@zerx-ui/svelte";
  import Slides, { pages } from "./slides.svelte";

  let index = $state(0);
  let direction = $state<1 | -1>(1);
</script>

<div style="display: inline-flex; flex-direction: column; align-items: center; gap: 12px">
  <Slides names={pages} {index} {direction} />
  <CarouselDots
    count={pages.length}
    value={index}
    getLabel={(at) => `Show ${pages[at]}`}
    onValueChange={(next) => {
      direction = next < index ? -1 : 1;
      index = next;
    }}
  />
</div>
