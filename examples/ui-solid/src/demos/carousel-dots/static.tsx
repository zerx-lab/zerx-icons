import { CarouselDots } from "@zerx-ui/solid";
import { createSignal } from "solid-js";
import { Slides, pages } from "./slides.tsx";

export default function Static() {
  const [slide, setSlide] = createSignal<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });

  return (
    <div style={{ display: "inline-flex", "flex-direction": "column", "align-items": "center", gap: "12px" }}>
      <Slides names={pages} index={slide().index} direction={slide().direction} />
      <CarouselDots
        count={pages.length}
        value={slide().index}
        getLabel={(at) => `Show ${pages[at]}`}
        onValueChange={(next) => setSlide({ index: next, direction: next < slide().index ? -1 : 1 })}
      />
    </div>
  );
}
