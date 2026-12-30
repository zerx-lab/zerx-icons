import type { CardButtonVariant, CardGroupOptions, CardOrientation } from "@zerx-ui/core/card";
import type { ExtractPublicPropTypes, InjectionKey, PropType } from "vue";

export const cardGroupProps = {
  orientation: { type: String as PropType<CardOrientation>, default: "card" },
  columns: { type: Number, default: 1 },
  border: { type: String as PropType<"none" | "outlined">, default: "none" },
  separated: Boolean,
  fluidHover: { type: Boolean, default: true },
};

export const cardProps = {
  href: String,
  external: Boolean,
  /** 覆盖整卡的元素的可访问名称,默认用标题。 */
  label: String,
  selected: Boolean,
  disabled: Boolean,
  dismissible: Boolean,
  dismissOnHover: { type: Boolean, default: true },
  size: String as PropType<"default" | "compact">,
  /** 即 `@click`,让整张卡片成为按钮。声明成属性是因为要知道有没有传。 */
  onClick: [Function, Array] as PropType<(event: MouseEvent) => void>,
};

export const cardMediaProps = {
  /** 图片地址;两个时显示为连线的一对。传了它忽略 `icon` 插槽。 */
  logo: [String, Array] as PropType<string | readonly [string, string]>,
  logoAlt: { type: String, default: "" },
  /** logo 边长。 */
  size: { type: Number, default: 22 },
  /** 图标方块用强调色,仅在卡片没有悬停底色时生效。 */
  accent: Boolean,
};

export const cardImageProps = {
  src: String,
  alt: { type: String, default: "" },
};

export const cardFeatureProps = {
  title: String,
  description: String,
};

export const cardButtonProps = {
  /** 默认 `ghost`。 */
  variant: String as PropType<CardButtonVariant>,
  href: String,
  external: Boolean,
  /** 默认:`external` 时 `end`,否则 `start`。 */
  iconPosition: String as PropType<"start" | "end">,
  /** 链接形式忽略它。 */
  disabled: Boolean,
};

export type CardGroupProps = ExtractPublicPropTypes<typeof cardGroupProps>;
export type CardProps = ExtractPublicPropTypes<typeof cardProps>;
export type CardMediaProps = ExtractPublicPropTypes<typeof cardMediaProps>;
export type CardImageProps = ExtractPublicPropTypes<typeof cardImageProps>;
export type CardFeatureProps = ExtractPublicPropTypes<typeof cardFeatureProps>;
export type CardButtonProps = ExtractPublicPropTypes<typeof cardButtonProps>;

/** `CardGroup` 的属性对象(响应式)。 */
export const cardGroupKey: InjectionKey<CardGroupOptions> = Symbol("zx-card-group");

/** 卡片标题的 id,覆盖元素用它做可访问名称。 */
export const cardTitleKey: InjectionKey<string> = Symbol("zx-card-title");
