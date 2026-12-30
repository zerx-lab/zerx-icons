import { animate, reducedMotion } from "@zerx-ui/core/motion";
import { useLayoutEffect, useRef, useState, type HTMLAttributes } from "react";

export const pages = ["Home", "Search", "Library", "Settings"];

/** 换页时页名的水平位移。 */
const SHIFT = 24;

interface Props extends HTMLAttributes<HTMLDivElement> {
  names: readonly string[];
  index: number;
  /** 1:前进,新页名从前进方向一侧进来;-1:后退。 */
  direction: 1 | -1;
}

/** 160×160 的幻灯片框。换页时新旧页名同时过渡;减少动态效果时只淡入淡出。 */
export function Slides({ names, index, direction, style, ...props }: Props) {
  const root = useRef<HTMLDivElement>(null);
  const previous = useRef(index);
  const [initial] = useState(index);

  useLayoutEffect(() => {
    const before = previous.current;
    if (before === index) return;
    previous.current = index;
    const labels = root.current?.querySelectorAll<HTMLElement>("[data-slide]");
    const next = labels?.[index];
    const last = labels?.[before];
    const shift = reducedMotion() ? 0 : SHIFT * direction;
    if (next) animate(next, { x: 0, opacity: 1 }, "moderate", { from: { x: shift, opacity: 0 } });
    if (last) animate(last, { x: -shift, opacity: 0 }, { exit: "moderate" });
  }, [index, direction]);

  return (
    <div
      {...props}
      ref={root}
      aria-live="polite"
      style={{
        display: "grid",
        placeItems: "center",
        width: 160,
        height: 160,
        overflow: "hidden",
        border: "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)",
        borderRadius: "var(--zx-radius-container)",
        background: "var(--zx-background)",
        color: "var(--zx-foreground)",
        fontSize: "var(--zx-fs-title)",
        lineHeight: "var(--zx-lh-title)",
        ...style,
      }}
    >
      {names.map((name, at) => (
        <span key={name} data-slide="" aria-hidden={at !== index} style={{ gridArea: "1 / 1", opacity: at === initial ? 1 : 0 }}>
          {name}
        </span>
      ))}
    </div>
  );
}
