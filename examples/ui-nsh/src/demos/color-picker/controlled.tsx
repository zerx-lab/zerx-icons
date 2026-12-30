import { signal, Text, View } from "nsh";
import { ColorPicker } from "zerx-ui-nsh";

export default function Controlled() {
  const value = signal("#6B97FF");
  return (
    <View class="items-center gap-3">
      <ColorPicker value={value()} onValueChange={(event) => value.set(event.value)} />
      <Text class="text-[12px] leading-[18px] text-foreground">
        Current: <Text class="font-mono">{value()}</Text>
      </Text>
    </View>
  );
}
