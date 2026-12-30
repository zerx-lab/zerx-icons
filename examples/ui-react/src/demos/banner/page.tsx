import type { ReactNode } from "react";

const hairline = "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)";

/** 骨架条,代表页面内容。 */
export function Bars({ count }: { count: number }) {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 10, width: "100%" }}>
      {Array.from({ length: count }, (_, index) => (
        <div
          key={index}
          style={{ flexShrink: 0, height: 12, width: `${[92, 76, 84, 60][index % 4]}%`, borderRadius: 4, background: "var(--zx-muted)" }}
        />
      ))}
    </div>
  );
}

/** 模拟页面:页头、吸顶横幅、单独滚动的内容。 */
export function Page({ height, action, banner }: { height: number; action: ReactNode; banner: ReactNode }) {
  return (
    <div
      style={{
        display: "flex",
        flexDirection: "column",
        width: "100%",
        maxWidth: 560,
        height,
        overflow: "hidden",
        border: hairline,
        borderRadius: "var(--zx-radius-container)",
        background: "var(--zx-background)",
        color: "var(--zx-foreground)",
      }}
    >
      <div
        style={{
          display: "flex",
          flexShrink: 0,
          alignItems: "center",
          justifyContent: "space-between",
          height: 44,
          paddingInline: 16,
          borderBottom: hairline,
          fontSize: "var(--zx-fs-subtitle)",
        }}
      >
        <span>Dashboard</span>
        {action}
      </div>
      {banner}
      <div style={{ flex: 1, minHeight: 0, overflow: "auto", padding: 16 }}>
        <Bars count={18} />
      </div>
    </div>
  );
}
