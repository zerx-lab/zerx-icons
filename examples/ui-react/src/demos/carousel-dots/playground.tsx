import { CarouselDots } from "@zerx-ui/react";
import { useRef, useState } from "react";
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

export default function Playground({
  count = 4,
  autoplay = false,
  duration = 3000,
  paused = false,
  loop = true,
  manualProgress = false,
  progress = 0.5,
}: Props) {
  const total = Math.max(0, Math.floor(count));
  const [{ index, direction }, setSlide] = useState<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
  const clicked = useRef(false);
  const shown = Math.min(index, Math.max(0, total - 1));
  const names = Array.from({ length: total }, (_, at) => pages[at] ?? `Slide ${at + 1}`);

  return (
    <div style={{ display: "inline-flex", flexDirection: "column", alignItems: "center", gap: 12 }}>
      <Slides names={names} index={shown} direction={direction} />
      <CarouselDots
        count={total}
        value={shown}
        autoplay={autoplay && { duration, paused, loop }}
        progress={manualProgress ? progress : undefined}
        getLabel={(at) => `Show ${names[at]}`}
        onClickCapture={() => {
          clicked.current = true;
        }}
        onValueChange={(next) => {
          setSlide({ index: next, direction: clicked.current && next < shown ? -1 : 1 });
          clicked.current = false;
        }}
      />
    </div>
  );
}
