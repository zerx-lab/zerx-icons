import { Tabs, TabsItem, TabsList, TabsPanel } from "@zerx-ui/react";

interface Props {
  activeLabel?: boolean;
  size?: "default" | "compact";
}

const views = [
  ["overview", "Overview", "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"],
  ["activity", "Activity", "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0zM12 8v4l3 2"],
  ["starred", "Starred", "M12 4l2.4 5 5.4.7-4 3.8 1 5.4-4.8-2.6-4.8 2.6 1-5.4-4-3.8 5.4-.7z"],
  ["members", "Members", "M12 8a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM3.5 19a5.5 5.5 0 0 1 11 0M16 5.2a3 3 0 0 1 0 5.6M17 13.8a5.5 5.5 0 0 1 3.5 5.2"],
] as const;

export default function Playground({ activeLabel, size = "default" }: Props) {
  return (
    <Tabs
      defaultValue="overview"
      activeLabel={activeLabel || undefined}
      size={size === "default" ? undefined : size}
    >
      <div style={{ display: "flex", flexDirection: "column", gap: 16, maxWidth: "100%" }}>
        <TabsList ariaLabel="Workspace views">
          {views.map(([value, label, path]) => (
            <TabsItem
              key={value}
              value={value}
              label={label}
              icon={
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
                  <path d={path} />
                </svg>
              }
            />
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
