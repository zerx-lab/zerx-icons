import { Surface, Typography } from "zerx-ui-nsh";
import { View } from "nsh";

export default function Basic() {
  return (
    <Surface offset={2}>
      <View class="gap-1 p-4">
        <Typography variant="title" text="Zerx UI" />
        <Typography muted text="Components for Native Shell." />
      </View>
    </Surface>
  );
}
