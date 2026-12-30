import { Tabs, TabsItem, TabsList, TabsPanel } from "@zerx-ui/solid";
import { For } from "solid-js";

const views = [
  ["overview", "Overview"],
  ["activity", "Activity"],
  ["starred", "Starred"],
  ["members", "Members"],
] as const;

export default function Basic() {
  return (
    <Tabs defaultValue="overview">
      <div style={{ display: "flex", "flex-direction": "column", gap: "16px", "max-width": "100%" }}>
        <TabsList ariaLabel="Workspace views">
          <For each={views}>{([value, label]) => <TabsItem value={value} label={label} />}</For>
        </TabsList>
        <For each={views}>
          {([value, label]) => (
            <TabsPanel value={value}>
              <div
                style={{
                  "padding-inline": "12px",
                  "font-size": "var(--zx-fs-body)",
                  "line-height": "var(--zx-lh-body)",
                  color: "var(--zx-muted-foreground)",
                }}
              >
                Showing the {label} panel.
              </div>
            </TabsPanel>
          )}
        </For>
      </div>
    </Tabs>
  );
}
