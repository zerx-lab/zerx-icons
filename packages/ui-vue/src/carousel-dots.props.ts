import { carouselDotLabel, type CarouselAutoplay } from "@zerx-ui/core/carousel-dots";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const carouselDotsProps = {
  count: { type: Number, required: true as const },
  /** 受控的当前下标,可用 `v-model:value`。 */
  value: Number,
  defaultValue: { type: Number, default: 0 },
  autoplay: { type: [Boolean, Object] as PropType<boolean | CarouselAutoplay>, default: false },
  /** 外部驱动的 0..1,优先于 `autoplay`。 */
  progress: Number,
  /** 每个点的可访问名称,默认 `Go to slide N`。 */
  getLabel: { type: Function as PropType<(index: number) => string>, default: carouselDotLabel },
};

export type CarouselDotsProps = ExtractPublicPropTypes<typeof carouselDotsProps>;
