import {
  ChatMessage,
  InputMessage,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  ThinkingIndicator,
  type InputMessageStatus,
} from "@zerx-ui/solid";
import { batch, createEffect, createSignal, Index, onCleanup, Show } from "solid-js";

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
  const [turns, setTurns] = createSignal<{ from: "user" | "assistant"; text: string }[]>(HISTORY);
  const [status, setStatus] = createSignal<InputMessageStatus>("idle");
  const [words, setWords] = createSignal(0);
  const [value, setValue] = createSignal("");

  createEffect(() => {
    const current = status();
    if (current !== "submitted" && current !== "streaming") return;
    const count = words();
    const timer = setTimeout(
      () => {
        const next = current === "submitted" ? 1 : count + 1;
        if (next > REPLY.length) return setStatus("idle");
        const text = REPLY.slice(0, next).join(" ");
        batch(() => {
          setTurns((all) => [...(current === "submitted" ? all : all.slice(0, -1)), { from: "assistant", text }]);
          setStatus("streaming");
          setWords(next);
        });
      },
      current === "submitted" ? 600 : 45,
    );
    onCleanup(() => clearTimeout(timer));
  });

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        gap: "8px",
        width: "100%",
        "max-width": "520px",
        height: "440px",
      }}
    >
      <MessageScroller style={{ flex: 1 }}>
        <MessageScrollerContent busy={status() === "streaming"} style={{ gap: "12px", padding: "4px 0" }}>
          {/* 消息只在末尾追加,按位置复用节点:逐词更新不重新进场。 */}
          <Index each={turns()}>
            {(turn) => (
              <MessageScrollerItem anchor={turn().from === "user"}>
                <ChatMessage from={turn().from}>{turn().text}</ChatMessage>
              </MessageScrollerItem>
            )}
          </Index>
          <Show when={status() === "submitted"}>
            <ThinkingIndicator />
          </Show>
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <InputMessage
        value={value()}
        onValueChange={setValue}
        status={status()}
        onStop={() => setStatus("idle")}
        onSend={(text) => {
          setTurns((all) => [...all, { from: "user", text }]);
          setValue("");
          setStatus("submitted");
        }}
      />
    </div>
  );
}
