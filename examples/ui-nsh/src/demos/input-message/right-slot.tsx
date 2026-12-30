import { signal, View } from "nsh";
import { Button, InputMessage } from "zerx-ui-nsh";

const MODELS = ["Fast", "Balanced", "Thorough"];

export default function RightSlot() {
  const value = signal("");
  const model = signal(1);

  return (
    <View class="w-full max-w-[520px]">
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        onSend={() => value.set("")}
        rightSlot={
          <Button variant="ghost" size="compact" onClick={() => model.set((model() + 1) % MODELS.length)}>
            {MODELS[model()]}
          </Button>
        }
      />
    </View>
  );
}
