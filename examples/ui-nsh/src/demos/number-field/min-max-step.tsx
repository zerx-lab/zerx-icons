import { signal, Text, View } from "nsh";
import { NumberField } from "zerx-ui-nsh";

export default function MinMaxStep() {
  const radius = signal<number | null>(8);
  return (
    <View class="w-44 gap-2">
      <NumberField
        value={radius()}
        onValueChange={(event) => radius.set(event.value)}
        min={0}
        max={24}
        step={2}
        ariaLabel="Corner radius"
      />
      <Text class="text-[13px] tabular-nums text-muted-foreground">{`Value: ${radius() ?? "empty"}`}</Text>
    </View>
  );
}
