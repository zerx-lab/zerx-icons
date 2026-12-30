import { computed, signal, View } from "nsh";
import { CarouselDots } from "zerx-ui-nsh";
import { pages, Slides, type Slide } from "./slides";

interface Props {
  count?: number;
  autoplay?: boolean;
  duration?: number;
  paused?: boolean;
  loop?: boolean;
  manualProgress?: boolean;
  progress?: number;
}

export default function Playground(props: Props) {
  const slide = signal<Slide>({ index: 0, direction: 1 });
  let onDots = false;
  const total = () => Math.max(0, Math.floor(props.count ?? 4));
  const shown = () => Math.min(slide().index, Math.max(0, total() - 1));
  const names = computed(() => Array.from({ length: total() }, (_, at) => pages[at] ?? `Slide ${at + 1}`));

  return (
    <View class="items-center gap-3">
      <Slides names={names()} index={shown()} direction={slide().direction} />
      <View
        onMouseEnter={() => (onDots = true)}
        onMouseLeave={() => (onDots = false)}
        onFocusIn={() => (onDots = true)}
        onFocusOut={() => (onDots = false)}
      >
        <CarouselDots
          count={total()}
          value={shown()}
          autoplay={
            props.autoplay
              ? { duration: props.duration ?? 3000, paused: props.paused ?? false, loop: props.loop ?? true }
              : false
          }
          progress={props.manualProgress ? (props.progress ?? 0.5) : undefined}
          getLabel={(at) => `Show ${names()[at]}`}
          onValueChange={({ value }) => slide.set({ index: value, direction: onDots && value < shown() ? -1 : 1 })}
        />
      </View>
    </View>
  );
}
