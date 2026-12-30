import { View } from "nsh";
import { Badge, type BadgeColor } from "zerx-ui-nsh";

export const badges: [BadgeColor, string][] = [
  ["violet", "Design"],
  ["amber", "Research"],
  ["green", "Stable"],
  ["blue", "Docs"],
  ["rose", "Urgent"],
];

export default function Solid() {
  return (
    <View class="flex-row flex-wrap justify-center gap-2">
      {badges.map(([color, label]) => (
        <Badge color={color}>{label}</Badge>
      ))}
    </View>
  );
}
