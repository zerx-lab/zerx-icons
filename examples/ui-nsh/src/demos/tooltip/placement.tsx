import { View } from "nsh";
import { Button, Tooltip } from "zerx-ui-nsh";

const sides = [
  ["top", "Top"],
  ["right", "Right"],
  ["bottom", "Bottom"],
  ["left", "Left"],
] as const;

export default function Placement() {
  return (
    <View class="flex-row flex-wrap gap-2">
      {sides.map(([side, label]) => (
        <Tooltip side={side} content={`On the ${side}`}>
          <Button variant="tertiary">{label}</Button>
        </Tooltip>
      ))}
    </View>
  );
}
