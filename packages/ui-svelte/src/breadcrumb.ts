import type { BreadcrumbListOptions, BreadcrumbOptions } from "@zerx-ui/core/breadcrumb";
import type { Snippet } from "svelte";
import type { HTMLAnchorAttributes, HTMLAttributes, HTMLButtonAttributes, HTMLLiAttributes, HTMLOlAttributes } from "svelte/elements";
import type { ChildProps } from "./adapter.svelte";

export { default as Breadcrumb } from "./Breadcrumb.svelte";
export { default as BreadcrumbButton } from "./BreadcrumbButton.svelte";
export { default as BreadcrumbEllipsis } from "./BreadcrumbEllipsis.svelte";
export { default as BreadcrumbItem } from "./BreadcrumbItem.svelte";
export { default as BreadcrumbLink } from "./BreadcrumbLink.svelte";
export { default as BreadcrumbList } from "./BreadcrumbList.svelte";
export { default as BreadcrumbPage } from "./BreadcrumbPage.svelte";
export { BREADCRUMB_MENU, type BreadcrumbSize } from "@zerx-ui/core/breadcrumb";

export type BreadcrumbProps = HTMLAttributes<HTMLElement> &
  BreadcrumbOptions & {
    /** `null` 去掉分隔符,不传用默认 chevron。 */
    separator?: string | Snippet | null;
    ref?: HTMLElement | null;
  };

export type BreadcrumbListProps = HTMLOlAttributes &
  Pick<BreadcrumbListOptions, "count"> & {
    onHiddenChange?: (hidden: number) => void;
    ref?: HTMLOListElement | null;
  };

export type BreadcrumbItemProps = HTMLLiAttributes & { ref?: HTMLLIElement | null };

/** 一步的内容:`children` 是文字(可截断,截断时进 tooltip),图标等其余部件放 `icon`。 */
interface CrumbContent {
  icon?: Snippet | undefined;
  children?: Snippet | undefined;
}

export type BreadcrumbLinkProps = Omit<HTMLAnchorAttributes, "children"> &
  CrumbContent & {
    /** 用自己的链接元素:展开第一个参数,里面渲染第二个参数。 */
    child?: Snippet<[ChildProps, Snippet]>;
    ref?: HTMLAnchorElement | null;
  };

export type BreadcrumbButtonProps = Omit<HTMLButtonAttributes, "children"> &
  CrumbContent & {
    label?: string;
    ref?: HTMLButtonElement | null;
  };

export type BreadcrumbPageProps = Omit<HTMLAttributes<HTMLSpanElement>, "children"> &
  CrumbContent & { ref?: HTMLSpanElement | null };

export type BreadcrumbEllipsisProps = HTMLAttributes<HTMLSpanElement> & { ref?: HTMLSpanElement | null };

export interface BreadcrumbContext {
  readonly separator: string | Snippet | null | undefined;
}
