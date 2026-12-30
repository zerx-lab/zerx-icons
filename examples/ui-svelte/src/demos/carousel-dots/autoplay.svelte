<script lang="ts">
  import { CarouselDots } from "@zerx-ui/svelte";
  import Slides, { pages } from "./slides.svelte";

  let index = $state(0);
  let direction = $state<1 | -1>(1);
  let paused = $state(false);
  let clicked = false;
</script>

<div style="display: inline-flex; flex-direction: column; align-items: center; gap: 12px">
  <Slides
    names={pages}
    {index}
    {direction}
    onpointerenter={() => (paused = true)}
    onpointerleave={() => (paused = false)}
  />
  <CarouselDots
    count={pages.length}
    value={index}
    autoplay={{ duration: 3000, paused }}
    getLabel={(at) => `Show ${pages[at]}`}
    onclickcapture={() => {
      clicked = true;
    }}
    onValueChange={(next) => {
      // 自动播放从末页回到首页仍算前进;只有点了前面的点才后退。
      direction = clicked && next < index ? -1 : 1;
      index = next;
      clicked = false;
    }}
  />
</div>
