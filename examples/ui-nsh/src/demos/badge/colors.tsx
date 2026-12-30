import { View } from "nsh";
import { Badge, type BadgeColor } from "zerx-ui-nsh";

const colors: BadgeColor[] = [
  "accent",
  "gray",
  "red",
  "orange",
  "amber",
  "yellow",
  "lime",
  "green",
  "emerald",
  "teal",
  "cyan",
  "blue",
  "indigo",
  "violet",
  "purple",
  "fuchsia",
  "pink",
  "rose",
];

export default function Colors() {
  return (
    <View class="w-[560px] max-w-full gap-3">
      {(["solid", "dot"] as const).map((variant) => (
        <View class="flex-row flex-wrap justify-center gap-2">
          {colors.map((color) => (
            <Badge variant={variant} color={color}>
              {color.charAt(0).toUpperCase() + color.slice(1)}
            </Badge>
          ))}
        </View>
      ))}
    </View>
  );
}
