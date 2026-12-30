import type { CardButtonOptions, CardGroupOptions, CardOptions } from "@zerx-ui/core/card";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLButtonAttributes, HTMLImgAttributes, MouseEventHandler } from "svelte/elements";

export type { CardButtonVariant, CardOrientation } from "@zerx-ui/core/card";
export { default as Card } from "./Card.svelte";
export { default as CardAction } from "./CardAction.svelte";
export { default as CardButton } from "./CardButton.svelte";
export { default as CardContent } from "./CardContent.svelte";
export { default as CardDescription } from "./CardDescription.svelte";
export { default as CardFeature } from "./CardFeature.svelte";
export { default as CardFooter } from "./CardFooter.svelte";
export { default as CardGroup } from "./CardGroup.svelte";
export { default as CardHeader } from "./CardHeader.svelte";
export { default as CardImage } from "./CardImage.svelte";
export { default as CardMedia } from "./CardMedia.svelte";
export { default as CardTitle } from "./CardTitle.svelte";

export type CardGroupProps = HTMLAttributes<HTMLDivElement> & CardGroupOptions & { ref?: HTMLDivElement | null };

export type CardProps = Omit<HTMLAttributes<HTMLDivElement>, "onclick"> &
  Omit<CardOptions, "clickable" | "image"> & {
    /** 让整张卡片成为按钮;有 `href` 时挂在链接上。`onclick` 同样挂在那里并带事件对象。 */
    onClick?: () => void;
    onclick?: MouseEventHandler<HTMLElement>;
    /** 按下关闭按钮时调用,移除卡片由调用方完成。 */
    onDismiss?: () => void;
    /**
     * 放 `CardImage`。片段无法从子元素里认出来,所以图片单独传:它排在最前,
     * `inline` 卡片里其余子元素收进它旁边的一列。
     */
    image?: Snippet;
    ref?: HTMLDivElement | null;
  };

export type CardSectionProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type CardMediaProps = Omit<HTMLAttributes<HTMLSpanElement>, "children"> & {
  /** 放在浅色方块里的图标;传了 `logo` 时忽略。 */
  icon?: Snippet;
  /** 图片地址;两个时显示为连线的一对。 */
  logo?: string | readonly [string, string];
  logoAlt?: string;
  /** logo 边长,默认 22。 */
  size?: number;
  /** 图标方块用强调色,仅在卡片没有悬停底色时生效。 */
  accent?: boolean;
  ref?: HTMLSpanElement | null;
};

export type CardImageProps = HTMLImgAttributes & { ref?: HTMLImageElement | null };

export type CardFeatureProps = Omit<HTMLAttributes<HTMLDivElement>, "title" | "children"> & {
  icon?: Snippet;
  title?: string;
  description?: string;
  ref?: HTMLDivElement | null;
};

export type CardButtonProps = Omit<HTMLButtonAttributes, "disabled"> &
  Omit<CardButtonOptions, "icon"> & {
    icon?: Snippet;
    onClick?: () => void;
    ref?: HTMLElement | null;
  };
