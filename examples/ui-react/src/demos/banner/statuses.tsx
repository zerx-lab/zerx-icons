import { Banner, BannerTitle } from "@zerx-ui/react";

const statuses = [
  ["default", "Default"],
  ["info", "Info"],
  ["success", "Success"],
  ["warning", "Warning"],
  ["error", "Error"],
] as const;

export default function Statuses() {
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))",
        gap: 12,
        width: "100%",
        maxWidth: 560,
      }}
    >
      {(["low", "high"] as const).map((contrast) => (
        <div key={contrast} style={{ display: "flex", flexDirection: "column", gap: 8 }}>
          <div style={{ color: "var(--zx-muted-foreground)", fontSize: "var(--zx-fs-caption)", lineHeight: "var(--zx-lh-caption)" }}>
            {contrast === "low" ? "Low contrast" : "High contrast"}
          </div>
          {statuses.map(([status, label]) => (
            <Banner key={status} status={status} contrast={contrast}>
              <BannerTitle>{label}</BannerTitle>
            </Banner>
          ))}
        </div>
      ))}
    </div>
  );
}
