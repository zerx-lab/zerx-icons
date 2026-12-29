import { attributes, body } from "@zerx-icons/core";
import { createElement, forwardRef, useId } from "react";

export function createIcon(name, icon) {
  const Component = forwardRef(function Icon({ size, label, strokeWidth, badge, badgeTone, ...rest }, ref) {
    const id = useId();
    const { "stroke-width": width, ...svg } = attributes(icon, { size, label, strokeWidth });
    return createElement("svg", { ...svg, strokeWidth: width, ...rest, ref, dangerouslySetInnerHTML: { __html: body(icon, id, { badge, badgeTone }) } });
  });
  Component.displayName = name;
  return Component;
}
