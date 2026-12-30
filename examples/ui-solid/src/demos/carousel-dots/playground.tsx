import { CarouselDots } from "@zerx-ui/solid";
import { createMemo, createSignal, mergeProps } from "solid-js";
import { Slides, pages } from "./slides.tsx";

interface Props {
  count?: number;
  autoplay?: boolean;
  duration?: number;
  paused?: boolean;
  loop?: boolean;
  manualProgress?: boolean;
  progress?: number;
}

export default function Playground(input: Props) {
  const props = mergeProps(
    { count: 4, autoplay: false, duration: 3000, paused: false, loop: true, manualProgress: false, progress: 0.5 },
    input,
  );
  const total = () => Math.max(0, Math.floor(props.count));
  const [slide, setSlide] = createSignal<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
  let clicked = false;
  const markClick = { handleEvent: () => (clicked = true), capture: true };
  const shown = () => Math.min(slide().index, Math.max(0, total() - 1));
  const names = createMemo(() => Array.from({ length: total() }, (_, at) => pages[at] ?? `Slide ${at + 1}`));

  return (
    <div style={{ display: "inline-flex", "flex-direction": "column", "align-items": "center", gap: "12px" }}>
      <Slides names={names()} index={shown()} direction={slide().direction} />
      <CarouselDots
        count={total()}
        value={shown()}
        autoplay={props.autoplay && { duration: props.duration, paused: props.paused, loop: props.loop }}
        progress={props.manualProgress ? props.progress : undefined}
        getLabel={(at) => `Show ${names()[at]}`}
        on:click={markClick}
        onValueChange={(next) => {
          setSlide({ index: next, direction: clicked && next < shown() ? -1 : 1 });
          clicked = false;
        }}
      />
    </div>
  );
}
