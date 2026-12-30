import type {
  BannerContrast,
  BannerMotion,
  BannerStatus,
  BannerVariant,
  ConfirmationState,
} from "@zerx-ui/core/banner";
import type { ExtractPublicPropTypes, InjectionKey, PropType } from "vue";
import type { ButtonProps } from "./button.props.ts";

/** `Banner` 与 `Confirmation` 共有的外观属性。 */
const appearanceProps = {
  /** 默认 `default`。 */
  status: String as PropType<BannerStatus>,
  /** 默认 `low`。 */
  contrast: String as PropType<BannerContrast>,
  /** 不传时跟随外层的尺寸设置。 */
  size: String as PropType<"default" | "compact">,
};

export const bannerProps = {
  ...appearanceProps,
  /** 默认 `inline`。 */
  variant: String as PropType<BannerVariant>,
  dismissible: Boolean,
  /** 关闭按钮的可访问名称,默认 `Dismiss`。 */
  dismissLabel: String,
  /** 受控的显隐状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: { type: Boolean, default: true },
  /** `warning` 和 `error` 默认 `alert`,其余默认 `status`。 */
  role: String,
  motion: Object as PropType<BannerMotion>,
};

export const bannerFrameProps = {
  ...appearanceProps,
  variant: String as PropType<BannerVariant>,
  open: { type: Boolean, required: true as const },
  motion: Object as PropType<BannerMotion>,
  /** 写到 surface 上的属性。 */
  surface: { type: Object as PropType<Record<string, unknown>>, required: true as const },
};

export const bannerActionProps = {
  /** 同时决定排列位置。 */
  variant: { type: String as PropType<"primary" | "secondary" | "ghost">, default: "secondary" },
};

export const confirmationProps = {
  ...appearanceProps,
  /** 能用批准或拒绝回答的问题;要放节点用 `title` 插槽。 */
  title: String,
  /** 批准后会做什么;要放节点用 `description` 插槽。 */
  description: String,
  state: { type: String as PropType<ConfirmationState>, default: "requested" },
  approveLabel: { type: String, default: "Approve" },
  denyLabel: { type: String, default: "Deny" },
  approvedLabel: { type: String, default: "Approved" },
  deniedLabel: { type: String, default: "Denied" },
};

export type BannerProps = ExtractPublicPropTypes<typeof bannerProps>;
export type BannerActionProps = Omit<ButtonProps, "variant" | "size"> &
  ExtractPublicPropTypes<typeof bannerActionProps>;
export type ConfirmationProps = ExtractPublicPropTypes<typeof confirmationProps>;

/** `BannerDescription` 挂上时告诉横幅,操作区据此换到下方。 */
export const bannerDescribedKey: InjectionKey<(described: boolean) => void> = Symbol("zx-banner-described");
