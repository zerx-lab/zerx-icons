import { View } from "nsh";
import { Icon, Tabs, TabsItem, TabsList, TabsPanel, Typography } from "zerx-ui-nsh";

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

export default function Playground(props: Props) {
  return (
    <Tabs
      defaultValue="overview"
      activeLabel={props.activeLabel ?? false}
      size={props.size === "compact" ? "compact" : undefined}
    >
      <View class="gap-4 max-w-full">
        <TabsList ariaLabel="Workspace views">
          {views.map(([value, label, path]) => (
            <TabsItem value={value} label={label} icon={<Icon d={path} />} />
          ))}
        </TabsList>
        {views.map(([value, label]) => (
          <TabsPanel value={value}>
            <View class="px-3">
              <Typography muted text={`Showing the ${label} panel.`} />
            </View>
          </TabsPanel>
        ))}
      </View>
    </Tabs>
  );
}
