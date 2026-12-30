import { Scroll, signal, View } from "nsh";
import { Button, ChatMessage, InputMessage } from "zerx-ui-nsh";

export default function SendHandler() {
  const value = signal("");
  const sent = signal<string[]>([]);

  return (
    <View class="w-full max-w-[520px] justify-end gap-2" style={{ height: 240 }}>
      <Scroll class="grow-0 shrink">
        <View class="gap-2">
          <Each of={sent()} key="index">
            {(text) => <ChatMessage from="user">{text()}</ChatMessage>}
          </Each>
        </View>
      </Scroll>
      <If when={sent().length > 0}>
        <View class="flex-row justify-end">
          <Button variant="ghost" size="compact" onClick={() => sent.set([])}>
            Clear
          </Button>
        </View>
      </If>
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        onSend={(message) => {
          sent.set([...sent(), message.value]);
          value.set("");
        }}
      />
    </View>
  );
}
