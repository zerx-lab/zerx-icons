import { effect, signal, View } from "nsh";
import {
  ChatMessage,
  InputMessage,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  ThinkingIndicator,
  type InputMessageStatus,
} from "zerx-ui-nsh";

const REPLY =
  "The spring tiers are picked by the size of the moving surface. Small things such as hover fills and tooltips use the fast tier. Selection indicators and switches use the moderate tier. Dialogs use the slow tier, because a large surface needs more time to read as one object. Exits are shorter than entrances and never bounce, and with reduced motion only the fades remain.".split(
    " ",
  );

const HISTORY = [
  { from: "user" as const, text: "What changed since yesterday?" },
  { from: "assistant" as const, text: "Two fixes landed: the composer keeps focus after sending, and long file names no longer push the buttons out." },
  { from: "user" as const, text: "Anything left before the release?" },
  { from: "assistant" as const, text: "Only the release notes. The checks are green and the icons have been reviewed in both themes." },
];

export default function Transcript() {
  const turns = signal<{ from: "user" | "assistant"; text: string }[]>(HISTORY);
  const status = signal<InputMessageStatus>("idle");
  const words = signal(0);
  const value = signal("");

  effect(() => {
    const current = status();
    if (current !== "submitted" && current !== "streaming") return;
    const count = words();
    const timer = setTimeout(
      () => {
        const next = current === "submitted" ? 1 : count + 1;
        if (next > REPLY.length) {
          status.set("idle");
          return;
        }
        const text = REPLY.slice(0, next).join(" ");
        const all = current === "submitted" ? turns() : turns().slice(0, -1);
        turns.set([...all, { from: "assistant", text }]);
        status.set("streaming");
        words.set(next);
      },
      current === "submitted" ? 600 : 45,
    );
    return () => clearTimeout(timer);
  });

  return (
    <View class="w-full max-w-[520px] gap-2" style={{ height: 440 }}>
      <MessageScroller class="flex-1">
        <MessageScrollerContent busy={status() === "streaming"} class="gap-3 py-1">
          <Each of={turns()} key="index">
            {(turn) => (
              <MessageScrollerItem anchor={turn().from === "user"}>
                <ChatMessage from={turn().from}>{turn().text}</ChatMessage>
              </MessageScrollerItem>
            )}
          </Each>
          <If when={status() === "submitted"}>
            <ThinkingIndicator />
          </If>
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        status={status()}
        onStop={() => status.set("idle")}
        onSend={(message) => {
          turns.set([...turns(), { from: "user", text: message.value }]);
          value.set("");
          status.set("submitted");
        }}
      />
    </View>
  );
}
