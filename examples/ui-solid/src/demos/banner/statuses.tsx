import { Banner, BannerTitle } from "@zerx-ui/solid";
import { For } from "solid-js";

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
        "grid-template-columns": "repeat(auto-fit, minmax(240px, 1fr))",
        gap: "12px",
        width: "100%",
        "max-width": "560px",
      }}
    >
      <For each={["low", "high"] as const}>
        {(contrast) => (
          <div style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
            <div
              style={{
                color: "var(--zx-muted-foreground)",
                "font-size": "var(--zx-fs-caption)",
                "line-height": "var(--zx-lh-caption)",
              }}
            >
              {contrast === "low" ? "Low contrast" : "High contrast"}
            </div>
            <For each={statuses}>
              {([status, label]) => (
                <Banner status={status} contrast={contrast}>
                  <BannerTitle>{label}</BannerTitle>
                </Banner>
              )}
            </For>
          </div>
        )}
      </For>
    </div>
  );
}
