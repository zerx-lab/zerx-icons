import { signal, Text, View } from "nsh";
import { InputMessage } from "zerx-ui-nsh";

export default function Basic() {
  const value = signal("");
  const sent = signal("");

  return (
    <View class="w-full max-w-[520px] gap-3">
      <Text class="text-[13px] text-muted-foreground">{sent() ? `You sent: ${sent()}` : "Nothing sent yet."}</Text>
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        onSend={(message) => {
          sent.set(message.value);
          value.set("");
        }}
      />
    </View>
  );
}
