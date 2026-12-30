import type { BannerMotion, BannerOptions, BannerStatus, ConfirmationState } from "@zerx-ui/core/banner";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";
import type { ButtonProps } from "./button";

export {
  bannerMotion,
  type BannerContrast,
  type BannerMotion,
  type BannerStatus,
  type BannerVariant,
  type ConfirmationState,
} from "@zerx-ui/core/banner";
export { default as Banner } from "./Banner.svelte";
export { default as BannerAction } from "./BannerAction.svelte";
export { default as BannerActions } from "./BannerActions.svelte";
export { default as BannerDescription } from "./BannerDescription.svelte";
export { default as BannerTitle } from "./BannerTitle.svelte";
export { default as Confirmation } from "./Confirmation.svelte";

export type BannerProps = Omit<HTMLAttributes<HTMLDivElement>, "title"> &
  BannerOptions & {
    /** 替换状态图标。 */
    icon?: Snippet;
    dismissible?: boolean;
    /** 关闭按钮的可访问名称,默认 `Dismiss`。 */
    dismissLabel?: string;
    open?: boolean;
    /** 默认 `true`。 */
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    onDismiss?: () => void;
    motion?: BannerMotion;
    ref?: HTMLDivElement | null;
  };

export type BannerPartProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type BannerActionProps = Omit<ButtonProps, "variant" | "size"> & {
  /** 默认 `secondary`,同时决定排列位置。 */
  variant?: "primary" | "secondary" | "ghost";
};

export type ConfirmationProps = Omit<HTMLAttributes<HTMLDivElement>, "title" | "role" | "children"> & {
  /** 能用批准或拒绝回答的问题。 */
  title: string | Snippet;
  /** 批准后会做什么。 */
  description?: string | Snippet;
  icon?: Snippet;
  /** 默认 `requested`。 */
  state?: ConfirmationState;
  onApprove?: () => void;
  onDeny?: () => void;
  approveLabel?: string;
  denyLabel?: string;
  approvedLabel?: string;
  deniedLabel?: string;
  status?: BannerStatus;
  contrast?: BannerOptions["contrast"];
  size?: BannerOptions["size"];
  ref?: HTMLDivElement | null;
};
