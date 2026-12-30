import { CarouselDots } from "@zerx-ui/react";
import { useRef, useState } from "react";
import { Slides, pages } from "./slides.tsx";

export default function Autoplay() {
  const [{ index, direction }, setSlide] = useState<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
  const [paused, setPaused] = useState(false);
  const clicked = useRef(false);

  return (
    <div style={{ display: "inline-flex", flexDirection: "column", alignItems: "center", gap: 12 }}>
      <Slides
        names={pages}
        index={index}
        direction={direction}
        onPointerEnter={() => setPaused(true)}
        onPointerLeave={() => setPaused(false)}
      />
      <CarouselDots
        count={pages.length}
        value={index}
        autoplay={{ duration: 3000, paused }}
        getLabel={(at) => `Show ${pages[at]}`}
        onClickCapture={() => {
          clicked.current = true;
        }}
        onValueChange={(next) => {
          // 自动播放从末页回到首页仍算前进;只有点了前面的点才后退。
          setSlide({ index: next, direction: clicked.current && next < index ? -1 : 1 });
          clicked.current = false;
        }}
      />
    </div>
  );
}
