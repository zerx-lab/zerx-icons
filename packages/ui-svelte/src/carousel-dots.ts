import type { CarouselDotsOptions } from "@zerx-ui/core/carousel-dots";
import type { HTMLAttributes } from "svelte/elements";

export type { CarouselAutoplay } from "@zerx-ui/core/carousel-dots";
export { default as CarouselDots } from "./CarouselDots.svelte";

export type CarouselDotsProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> &
  Omit<CarouselDotsOptions, "value"> & {
    value?: number;
    /** 默认 0。 */
    defaultValue?: number;
    /** 点击时传该下标;自动播放完一页时传下一页下标。 */
    onValueChange?: (index: number) => void;
    /** 每个点的可访问名称,默认 `Go to slide N`。 */
    getLabel?: (index: number) => string;
    ref?: HTMLDivElement | null;
  };
