/**
 * Badge 的框架无关部分。样式在 `styles/badge.css`,手感记录在 `components/badge/craft.md`。
 * 纯展示,没有行为。
 *
 * 标记(各框架必须一致):
 *
 * ```
 * <span {...badgeAttrs(options)}>
 *   badgeHasDot(variant):  <span {...badgeDotAttrs()}></span>
 *   <span {...badgeLabelAttrs()}>{children}</span>
 * </span>
 * ```
 *
 * 使用者传的类名和原生属性写在根上,类名接在 `zx-badge` 之后。
 */
import type { Attrs } from "../attrs";

export type BadgeVariant = "solid" | "dot" | "ghost";

export type BadgeSize = "default" | "compact";

/** 顺序即手感记录里色表的顺序。 */
export const badgeColors = [
  "accent",
  "gray",
  "red",
  "orange",
  "amber",
  "yellow",
  "lime",
  "green",
  "emerald",
  "teal",
  "cyan",
  "blue",
  "indigo",
  "violet",
  "purple",
  "fuchsia",
  "pink",
  "rose",
] as const;

export type BadgeColor = (typeof badgeColors)[number];

export interface BadgeOptions {
  /** 默认 `solid`。 */
  variant?: BadgeVariant;
  /** 不传时跟随外层的 `data-zx-size`。 */
  size?: BadgeSize;
  /** 默认 `gray`。 */
  color?: BadgeColor;
}

export function badgeAttrs({ variant = "solid", size, color = "gray" }: BadgeOptions = {}): Attrs {
  return { class: "zx-badge", "data-variant": variant, "data-color": color, "data-zx-size": size };
}

export function badgeHasDot(variant: BadgeVariant = "solid"): boolean {
  return variant !== "solid";
}

export function badgeDotAttrs(): Attrs {
  return { "data-part": "dot", "aria-hidden": "true" };
}

export function badgeLabelAttrs(): Attrs {
  return { "data-part": "label" };
}
