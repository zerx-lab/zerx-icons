import { cx } from "@zerx-ui/core/attrs";
import { badgeAttrs, badgeDotAttrs, badgeHasDot, badgeLabelAttrs, type BadgeOptions } from "@zerx-ui/core/badge";
import { Show, splitProps, type JSX } from "solid-js";
import { domAttrs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/badge.css";

export { badgeColors, type BadgeColor, type BadgeSize, type BadgeVariant } from "@zerx-ui/core/badge";

export type BadgeProps = Omit<JSX.HTMLAttributes<HTMLSpanElement>, "color"> & BadgeOptions;

export function Badge(props: BadgeProps): JSX.Element {
  const [local, rest] = splitProps(props, ["variant", "size", "color", "class", "children"]);
  return (
    <span
      {...rest}
      {...domAttrs(badgeAttrs({ variant: local.variant, size: local.size, color: local.color }))}
      class={cx("zx-badge", local.class)}
    >
      <Show when={badgeHasDot(local.variant)}>
        <span {...domAttrs(badgeDotAttrs())} />
      </Show>
      <span {...domAttrs(badgeLabelAttrs())}>{local.children}</span>
    </span>
  );
}
