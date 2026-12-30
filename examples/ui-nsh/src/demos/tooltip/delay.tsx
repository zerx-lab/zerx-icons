import { View } from "nsh";
import { Button, Tooltip } from "zerx-ui-nsh";

export default function Delay() {
  return (
    <View class="flex-row gap-2">
      <Tooltip content="Opens at once" delayDuration={0}>
        <Button variant="secondary">No delay</Button>
      </Tooltip>
      <Tooltip content="Opens after half a second" delayDuration={500}>
        <Button variant="secondary">500ms</Button>
      </Tooltip>
    </View>
  );
}
