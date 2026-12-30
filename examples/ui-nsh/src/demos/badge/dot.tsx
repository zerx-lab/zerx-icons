import { View } from "nsh";
import { Badge } from "zerx-ui-nsh";
import { badges } from "./solid";

export default function Dot() {
  return (
    <View class="flex-row flex-wrap justify-center gap-2">
      {badges.map(([color, label]) => (
        <Badge variant="dot" color={color}>
          {label}
        </Badge>
      ))}
    </View>
  );
}
