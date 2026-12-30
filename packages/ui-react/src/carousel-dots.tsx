import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/carousel-dots.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  carouselDotAttrs,
  carouselDotLabel,
  carouselDotsAttrs,
  carouselDotsBehavior,
  type CarouselDotsOptions,
} from "@zerx-ui/core/carousel-dots";
import { useCallback, useInsertionEffect, useMemo, useRef, type ComponentPropsWithRef, type ReactNode } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";

export type { CarouselAutoplay } from "@zerx-ui/core/carousel-dots";

export interface CarouselDotsProps
  extends Omit<ComponentPropsWithRef<"div">, "children">,
    Omit<CarouselDotsOptions, "value"> {
  value?: number;
  /** 默认 0。 */
  defaultValue?: number;
  /** 点击时传该下标;自动播放完一页时传下一页下标。 */
  onValueChange?: (index: number) => void;
  /** 每个点的可访问名称,默认 `Go to slide N`。 */
  getLabel?: (index: number) => string;
}

export function CarouselDots({
  count,
  value,
  defaultValue = 0,
  onValueChange,
  autoplay,
  progress,
  getLabel = carouselDotLabel,
  className,
  ref,
  ...props
}: CarouselDotsProps): ReactNode {
  const [current, setValue] = useControllable(value, defaultValue);
  const changed = useRef(onValueChange);
  useInsertionEffect(() => {
    changed.current = onValueChange;
  });
  // 点当前点也要回调,所以回调不交给 `useControllable`(它只在值变化时调)。
  const select = useCallback(
    (index: number) => {
      setValue(index);
      changed.current?.(index);
    },
    [setValue],
  );
  const [behaviorRef] = useBehavior(carouselDotsBehavior, {
    count,
    value: current,
    autoplay,
    progress,
    onAdvance: select,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  // 外部每帧改 `progress` 时点保持同一批元素,React 不重新比对它们。
  const dots = useMemo(
    () =>
      Array.from({ length: count }, (_, index) => (
        <button
          key={index}
          {...reactProps(carouselDotAttrs({ label: getLabel(index), current: index === current }))}
          onClick={() => select(index)}
        >
          <span data-part="track">{index === current && <span data-part="fill" aria-hidden="true" />}</span>
        </button>
      )),
    [count, current, getLabel, select],
  );
  const attrs = reactProps(carouselDotsAttrs());

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="highlight" aria-hidden="true" />
      {dots}
    </div>
  );
}
