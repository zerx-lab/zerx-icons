import { animate, reducedMotion } from "@zerx-ui/core/motion";
import { createEffect, For, on, splitProps, untrack, type JSX } from "solid-js";

export const pages = ["Home", "Search", "Library", "Settings"];

/** 换页时页名的水平位移。 */
const SHIFT = 24;

type Props = Omit<JSX.HTMLAttributes<HTMLDivElement>, "style"> & {
  style?: JSX.CSSProperties;
  names: readonly string[];
  index: number;
  /** 1:前进,新页名从前进方向一侧进来;-1:后退。 */
  direction: 1 | -1;
};

/** 160×160 的幻灯片框。换页时新旧页名同时过渡;减少动态效果时只淡入淡出。 */
export function Slides(props: Props) {
  const [local, rest] = splitProps(props, ["names", "index", "direction", "style"]);
  let root!: HTMLDivElement;
  const initial = untrack(() => local.index);

  createEffect(
    on(
      () => local.index,
      (index, before) => {
        if (before === undefined || before === index) return;
        const labels = root.querySelectorAll<HTMLElement>("[data-slide]");
        const next = labels[index];
        const last = labels[before];
        const shift = reducedMotion() ? 0 : SHIFT * local.direction;
        if (next) animate(next, { x: 0, opacity: 1 }, "moderate", { from: { x: shift, opacity: 0 } });
        if (last) animate(last, { x: -shift, opacity: 0 }, { exit: "moderate" });
      },
    ),
  );

  return (
    <div
      {...rest}
      ref={root}
      aria-live="polite"
      style={{
        display: "grid",
        "place-items": "center",
        width: "160px",
        height: "160px",
        overflow: "hidden",
        border: "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)",
        "border-radius": "var(--zx-radius-container)",
        background: "var(--zx-background)",
        color: "var(--zx-foreground)",
        "font-size": "var(--zx-fs-title)",
        "line-height": "var(--zx-lh-title)",
        ...local.style,
      }}
    >
      <For each={local.names}>
        {(name, at) => (
          <span data-slide="" aria-hidden={at() !== local.index} style={{ "grid-area": "1 / 1", opacity: at() === initial ? 1 : 0 }}>
            {name}
          </span>
        )}
      </For>
    </div>
  );
}
