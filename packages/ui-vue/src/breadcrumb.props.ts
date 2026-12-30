import type { BreadcrumbSize } from "@zerx-ui/core/breadcrumb";
import type { ExtractPublicPropTypes, InjectionKey, PropType, VNodeChild } from "vue";

export const breadcrumbProps = {
  /** 默认 `Breadcrumb`。 */
  label: String,
  size: String as PropType<BreadcrumbSize>,
  /** 文字分隔符;`null` 去掉分隔符,不传用默认 chevron。任意内容用 `#separator` 插槽。 */
  separator: { type: String as PropType<string | null>, default: undefined },
};

export const breadcrumbListProps = {
  /** 完整路径步数(含当前页);给了即启用溢出折叠。 */
  count: Number,
};

export const breadcrumbLinkProps = {
  asChild: Boolean,
};

export const breadcrumbButtonProps = {
  label: String,
  disabled: Boolean,
};

export type BreadcrumbProps = ExtractPublicPropTypes<typeof breadcrumbProps>;
export type BreadcrumbListProps = ExtractPublicPropTypes<typeof breadcrumbListProps>;
export type BreadcrumbLinkProps = ExtractPublicPropTypes<typeof breadcrumbLinkProps>;
export type BreadcrumbButtonProps = ExtractPublicPropTypes<typeof breadcrumbButtonProps>;

/** 分隔符内容:`null` 不渲染,`undefined` 用默认 chevron。 */
export const breadcrumbSeparatorKey: InjectionKey<() => VNodeChild | null> = Symbol("zx-breadcrumb-separator");
