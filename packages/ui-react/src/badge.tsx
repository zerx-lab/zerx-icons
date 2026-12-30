import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/badge.css";
import { cx } from "@zerx-ui/core/attrs";
import { badgeAttrs, badgeDotAttrs, badgeHasDot, badgeLabelAttrs, type BadgeOptions } from "@zerx-ui/core/badge";
import type { ComponentPropsWithRef, ReactNode } from "react";
import { reactProps } from "./adapter.ts";

export { badgeColors, type BadgeColor, type BadgeSize, type BadgeVariant } from "@zerx-ui/core/badge";

export type BadgeProps = Omit<ComponentPropsWithRef<"span">, "color"> & BadgeOptions;

export function Badge({ variant, size, color, className, children, ...props }: BadgeProps): ReactNode {
  const attrs = reactProps(badgeAttrs({ variant, size, color }));
  return (
    <span {...props} {...attrs} className={cx(attrs.className, className)}>
      {badgeHasDot(variant) && <span {...reactProps(badgeDotAttrs())} />}
      <span {...reactProps(badgeLabelAttrs())}>{children}</span>
    </span>
  );
}
