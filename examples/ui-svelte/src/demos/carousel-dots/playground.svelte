<script lang="ts">
  import { CarouselDots } from "@zerx-ui/svelte";
  import Slides, { pages } from "./slides.svelte";

  let {
    count = 4,
    autoplay = false,
    duration = 3000,
    paused = false,
    loop = true,
    manualProgress = false,
    progress = 0.5,
  }: {
    count?: number;
    autoplay?: boolean;
    duration?: number;
    paused?: boolean;
    loop?: boolean;
    manualProgress?: boolean;
    progress?: number;
  } = $props();

  let index = $state(0);
  let direction = $state<1 | -1>(1);
  let clicked = false;
  const total = $derived(Math.max(0, Math.floor(count)));
  const shown = $derived(Math.min(index, Math.max(0, total - 1)));
  const names = $derived(Array.from({ length: total }, (_, at) => pages[at] ?? `Slide ${at + 1}`));
</script>

<div style="display: inline-flex; flex-direction: column; align-items: center; gap: 12px">
  <Slides {names} index={shown} {direction} />
  <CarouselDots
    count={total}
    value={shown}
    autoplay={autoplay && { duration, paused, loop }}
    progress={manualProgress ? progress : undefined}
    getLabel={(at) => `Show ${names[at]}`}
    onclickcapture={() => {
      clicked = true;
    }}
    onValueChange={(next) => {
      direction = clicked && next < shown ? -1 : 1;
      index = next;
      clicked = false;
    }}
  />
</div>
