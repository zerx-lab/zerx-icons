import { signal, Text, View } from "nsh";
import { InputCopy } from "zerx-ui-nsh";

export default function CopyCallback() {
  const count = signal(0);
  return (
    <View class="w-72 max-w-full gap-2">
      <InputCopy
        label="Share link"
        value="https://ui.zerx.dev/components/input-copy"
        onCopy={() => count.update((previous) => previous + 1)}
      />
      <Text class="ps-1 text-xs text-muted-foreground">
        {`Copied ${count()} ${count() === 1 ? "time" : "times"}`}
      </Text>
    </View>
  );
}
