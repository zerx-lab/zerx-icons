import { cx } from "@zerx-ui/core/attrs";
import {
  carouselDotAttrs,
  carouselDotLabel,
  carouselDotsAttrs,
  carouselDotsBehavior,
  type CarouselDotsOptions,
} from "@zerx-ui/core/carousel-dots";
import { createMemo, For, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/carousel-dots.css";

export type { CarouselAutoplay } from "@zerx-ui/core/carousel-dots";

export type CarouselDotsProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> &
  Omit<CarouselDotsOptions, "value"> & {
    value?: number;
    /** 默认 0。 */
    defaultValue?: number;
    /** 点击时传该下标;自动播放完一页时传下一页下标。 */
    onValueChange?: (index: number) => void;
    /** 每个点的可访问名称,默认 `Go to slide N`。 */
    getLabel?: (index: number) => string;
  };

export function CarouselDots(props: CarouselDotsProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "count",
    "value",
    "defaultValue",
    "onValueChange",
    "autoplay",
    "progress",
    "getLabel",
    "class",
    "ref",
  ]);
  const [current, setValue] = createControllable(() => local.value, props.defaultValue ?? 0);
  // 点当前点也要回调,所以回调不交给 `createControllable`(它只在值变化时调)。
  const select = (index: number) => {
    setValue(index);
    local.onValueChange?.(index);
  };
  const behavior = createBehavior(carouselDotsBehavior, () => ({
    count: local.count,
    value: current(),
    autoplay: local.autoplay,
    progress: local.progress,
    onAdvance: select,
  }));
  // 只随 `count` 变:`progress` 每帧变化时点保持同一批元素。
  const indexes = createMemo(() => Array.from({ length: local.count }, (_, index) => index));

  return (
    <div
      {...rest}
      {...domAttrs(carouselDotsAttrs())}
      class={cx("zx-carousel-dots", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="highlight" aria-hidden="true" />
      <For each={indexes()}>
        {(index) => (
          <button
            {...domAttrs(
              carouselDotAttrs({ label: (local.getLabel ?? carouselDotLabel)(index), current: index === current() }),
            )}
            onClick={() => select(index)}
          >
            <span data-part="track">
              <Show when={index === current()}>
                <span data-part="fill" aria-hidden="true" />
              </Show>
            </span>
          </button>
        )}
      </For>
    </div>
  );
}
