import { Tabs, TabsItem, TabsList, TabsPanel } from "@zerx-ui/react";

const views = [
  ["overview", "Overview"],
  ["activity", "Activity"],
  ["starred", "Starred"],
  ["members", "Members"],
] as const;

export default function Basic() {
  return (
    <Tabs defaultValue="overview">
      <div style={{ display: "flex", flexDirection: "column", gap: 16, maxWidth: "100%" }}>
        <TabsList ariaLabel="Workspace views">
          {views.map(([value, label]) => (
            <TabsItem key={value} value={value} label={label} />
          ))}
        </TabsList>
        {views.map(([value, label]) => (
          <TabsPanel key={value} value={value}>
            <div
              style={{
                paddingInline: 12,
                fontSize: "var(--zx-fs-body)",
                lineHeight: "var(--zx-lh-body)",
                color: "var(--zx-muted-foreground)",
              }}
            >
              Showing the {label} panel.
            </div>
          </TabsPanel>
        ))}
      </div>
    </Tabs>
  );
}
