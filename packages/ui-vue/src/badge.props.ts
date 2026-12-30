import type { BadgeColor, BadgeSize, BadgeVariant } from "@zerx-ui/core/badge";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const badgeProps = {
  /** 默认 `solid`。 */
  variant: String as PropType<BadgeVariant>,
  /** 不传时跟随外层的尺寸设置。 */
  size: String as PropType<BadgeSize>,
  /** 默认 `gray`。 */
  color: String as PropType<BadgeColor>,
};

export type BadgeProps = ExtractPublicPropTypes<typeof badgeProps>;
