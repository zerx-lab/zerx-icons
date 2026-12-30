import {
  ChatMessage,
  InputMessage,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  ThinkingIndicator,
  type InputMessageStatus,
} from "@zerx-ui/react";
import { useEffect, useState } from "react";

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
  const [turns, setTurns] = useState<{ from: "user" | "assistant"; text: string }[]>(HISTORY);
  const [status, setStatus] = useState<InputMessageStatus>("idle");
  const [words, setWords] = useState(0);
  const [value, setValue] = useState("");

  useEffect(() => {
    if (status !== "submitted" && status !== "streaming") return;
    const timer = setTimeout(
      () => {
        const next = status === "submitted" ? 1 : words + 1;
        if (next > REPLY.length) return setStatus("idle");
        const text = REPLY.slice(0, next).join(" ");
        setTurns((all) => [...(status === "submitted" ? all : all.slice(0, -1)), { from: "assistant", text }]);
        setStatus("streaming");
        setWords(next);
      },
      status === "submitted" ? 600 : 45,
    );
    return () => clearTimeout(timer);
  }, [status, words]);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: "100%", maxWidth: 520, height: 440 }}>
      <MessageScroller style={{ flex: 1 }}>
        <MessageScrollerContent busy={status === "streaming"} style={{ gap: 12, padding: "4px 0" }}>
          {turns.map((turn, index) => (
            <MessageScrollerItem key={index} anchor={turn.from === "user"}>
              <ChatMessage from={turn.from}>{turn.text}</ChatMessage>
            </MessageScrollerItem>
          ))}
          {status === "submitted" && <ThinkingIndicator />}
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <InputMessage
        value={value}
        onValueChange={setValue}
        status={status}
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
