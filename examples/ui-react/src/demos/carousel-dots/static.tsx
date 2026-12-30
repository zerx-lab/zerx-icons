import { CarouselDots } from "@zerx-ui/react";
import { useState } from "react";
import { Slides, pages } from "./slides.tsx";

export default function Static() {
  const [{ index, direction }, setSlide] = useState<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });

  return (
    <div style={{ display: "inline-flex", flexDirection: "column", alignItems: "center", gap: 12 }}>
      <Slides names={pages} index={index} direction={direction} />
      <CarouselDots
        count={pages.length}
        value={index}
        getLabel={(at) => `Show ${pages[at]}`}
        onValueChange={(next) => setSlide({ index: next, direction: next < index ? -1 : 1 })}
      />
    </div>
  );
}
