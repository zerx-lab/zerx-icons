import type { ButtonSize, ButtonVariant } from "@zerx-ui/core/button";
import type { Snippet } from "svelte";
import type { HTMLAnchorAttributes, HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";

export { default as Button } from "./Button.svelte";
export type { ButtonSize, ButtonVariant };

export type ButtonProps = Omit<HTMLAttributes<HTMLElement>, "children"> &
  Omit<HTMLButtonAttributes, keyof HTMLAttributes<HTMLButtonElement> | "type" | "disabled"> &
  Omit<HTMLAnchorAttributes, keyof HTMLAttributes<HTMLAnchorElement> | "href" | "type"> & {
    variant?: ButtonVariant;
    /** 不传时高度跟随外层的尺寸设置;icon 两档只能显式指定。 */
    size?: ButtonSize;
    loading?: boolean;
    /** 固定成“保持按下”色。 */
    active?: boolean;
    disabled?: boolean;
    leadingIcon?: Snippet;
    trailingIcon?: Snippet;
    /** 只显示,不绑定按键。 */
    shortcut?: string | readonly string[];
    href?: string;
    external?: boolean;
    type?: "button" | "submit" | "reset";
    /** 可访问名称;仅图标按钮必传。 */
    label?: string;
    children?: Snippet;
    onClick?: () => void;
    ref?: HTMLElement | null;
  };
