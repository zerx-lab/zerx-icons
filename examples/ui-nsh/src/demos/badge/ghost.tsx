import { View } from "nsh";
import { Badge, type BadgeColor } from "zerx-ui-nsh";

const runs: [BadgeColor, string][] = [
  ["green", "Passed"],
  ["blue", "Running"],
  ["gray", "Queued"],
  ["red", "Broken"],
];

export default function Ghost() {
  return (
    <View class="flex-row flex-wrap justify-center gap-4 text-muted-foreground">
      {runs.map(([color, label]) => (
        <Badge variant="ghost" color={color}>
          {label}
        </Badge>
      ))}
    </View>
  );
}
