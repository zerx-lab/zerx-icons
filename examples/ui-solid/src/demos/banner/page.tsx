import { For, type JSX } from "solid-js";

const hairline = "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)";

/** 骨架条,代表页面内容。 */
export function Bars(props: { count: number }) {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "10px", width: "100%" }}>
      <For each={Array.from({ length: props.count }, (_, index) => index)}>
        {(index) => (
          <div
            style={{
              "flex-shrink": 0,
              height: "12px",
              width: `${[92, 76, 84, 60][index % 4]}%`,
              "border-radius": "4px",
              background: "var(--zx-muted)",
            }}
          />
        )}
      </For>
    </div>
  );
}

/** 模拟页面:页头、吸顶横幅、单独滚动的内容。 */
export function Page(props: { height: number; action: JSX.Element; banner: JSX.Element }) {
  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        width: "100%",
        "max-width": "560px",
        height: `${props.height}px`,
        overflow: "hidden",
        border: hairline,
        "border-radius": "var(--zx-radius-container)",
        background: "var(--zx-background)",
        color: "var(--zx-foreground)",
      }}
    >
      <div
        style={{
          display: "flex",
          "flex-shrink": 0,
          "align-items": "center",
          "justify-content": "space-between",
          height: "44px",
          "padding-inline": "16px",
          "border-bottom": hairline,
          "font-size": "var(--zx-fs-subtitle)",
        }}
      >
        <span>Dashboard</span>
        {props.action}
      </div>
      {props.banner}
      <div style={{ flex: 1, "min-height": 0, overflow: "auto", padding: "16px" }}>
        <Bars count={18} />
      </div>
    </div>
  );
}
