/**
 * 属性用运行时声明写在 `.ts` 里:类型能从 `.ts` 导出(`.vue` 不在 `tsc` 范围内),
 * 而且编译 SFC 时不需要 TypeScript 去解析导入的类型。
 */
import type { ButtonSize, ButtonVariant } from "@zerx-ui/core/button";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const buttonProps = {
  variant: { type: String as PropType<ButtonVariant>, default: "primary" },
  /** 不传时跟随外层的尺寸设置;icon 两档只能显式指定。 */
  size: String as PropType<ButtonSize>,
  loading: Boolean,
  /** 保持按下的颜色。 */
  active: Boolean,
  disabled: Boolean,
  /** 只显示,不绑定按键。 */
  shortcut: [String, Array] as PropType<string | readonly string[]>,
  href: String,
  external: Boolean,
  type: { type: String as PropType<"button" | "submit" | "reset">, default: "button" },
  /** 可访问名称;仅图标按钮必传。 */
  label: String,
};

export type ButtonProps = ExtractPublicPropTypes<typeof buttonProps>;
