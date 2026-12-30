import { CarouselDots } from "@zerx-ui/solid";
import { createSignal } from "solid-js";
import { Slides, pages } from "./slides.tsx";

export default function Autoplay() {
  const [slide, setSlide] = createSignal<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
  const [paused, setPaused] = createSignal(false);
  let clicked = false;
  // 捕获阶段记下是点出来的,排在点的 `onClick` 之前。
  const markClick = { handleEvent: () => (clicked = true), capture: true };

  return (
    <div style={{ display: "inline-flex", "flex-direction": "column", "align-items": "center", gap: "12px" }}>
      <Slides
        names={pages}
        index={slide().index}
        direction={slide().direction}
        onPointerEnter={() => setPaused(true)}
        onPointerLeave={() => setPaused(false)}
      />
      <CarouselDots
        count={pages.length}
        value={slide().index}
        autoplay={{ duration: 3000, paused: paused() }}
        getLabel={(at) => `Show ${pages[at]}`}
        on:click={markClick}
        onValueChange={(next) => {
          // 自动播放从末页回到首页仍算前进;只有点了前面的点才后退。
          setSlide({ index: next, direction: clicked && next < slide().index ? -1 : 1 });
          clicked = false;
        }}
      />
    </div>
  );
}
