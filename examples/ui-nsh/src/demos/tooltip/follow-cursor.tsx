import { View } from "nsh";
import { Button, Tooltip } from "zerx-ui-nsh";

export default function FollowCursor() {
  return (
    <View class="flex-row flex-wrap items-start gap-8">
      <Tooltip content="Follows along x" followCursor="x">
        <Button variant="tertiary" style={{ width: 280, height: 64 }}>
          Wide area
        </Button>
      </Tooltip>
      <Tooltip content="Follows along y" followCursor="y" side="right">
        <Button variant="tertiary" style={{ width: 96, height: 180 }}>
          Tall area
        </Button>
      </Tooltip>
    </View>
  );
}
