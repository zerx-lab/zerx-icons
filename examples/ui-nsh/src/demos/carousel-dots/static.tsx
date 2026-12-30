import { signal, View } from "nsh";
import { CarouselDots } from "zerx-ui-nsh";
import { pages, Slides, type Slide } from "./slides";

export default function Static() {
  const slide = signal<Slide>({ index: 0, direction: 1 });

  return (
    <View class="items-center gap-3">
      <Slides names={pages} index={slide().index} direction={slide().direction} />
      <CarouselDots
        count={pages.length}
        value={slide().index}
        getLabel={(at) => `Show ${pages[at]}`}
        onValueChange={({ value }) => slide.set({ index: value, direction: value < slide().index ? -1 : 1 })}
      />
    </View>
  );
}
