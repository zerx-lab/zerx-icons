import { View } from "nsh";
import { Tabs, TabsItem, TabsList, TabsPanel, Typography } from "zerx-ui-nsh";

const views = [
  ["overview", "Overview"],
  ["activity", "Activity"],
  ["starred", "Starred"],
  ["members", "Members"],
] as const;

export default function Basic() {
  return (
    <Tabs defaultValue="overview">
      <View class="gap-4 max-w-full">
        <TabsList ariaLabel="Workspace views">
          {views.map(([value, label]) => (
            <TabsItem value={value} label={label} />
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
