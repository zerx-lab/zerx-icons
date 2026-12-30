import { signal, View } from "nsh";
import { CarouselDots } from "zerx-ui-nsh";
import { pages, Slides, type Slide } from "./slides";

export default function Autoplay() {
  const slide = signal<Slide>({ index: 0, direction: 1 });
  const paused = signal(false);
  // 指针或焦点在点上时,换页来自用户点击
  let onDots = false;

  return (
    <View class="items-center gap-3">
      <Slides
        names={pages}
        index={slide().index}
        direction={slide().direction}
        onMouseEnter={() => paused.set(true)}
        onMouseLeave={() => paused.set(false)}
      />
      <View
        onMouseEnter={() => (onDots = true)}
        onMouseLeave={() => (onDots = false)}
        onFocusIn={() => (onDots = true)}
        onFocusOut={() => (onDots = false)}
      >
        <CarouselDots
          count={pages.length}
          value={slide().index}
          autoplay={{ duration: 3000, paused: paused() }}
          getLabel={(at) => `Show ${pages[at]}`}
          // 自动播放从末页回到首页仍算前进;只有点了前面的点才后退。
          onValueChange={({ value }) =>
            slide.set({ index: value, direction: onDots && value < slide().index ? -1 : 1 })
          }
        />
      </View>
    </View>
  );
}
