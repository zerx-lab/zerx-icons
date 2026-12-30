import { Button, ChatMessage } from "@zerx-ui/solid";
import { For } from "solid-js";

function Action(props: { label: string; d: string }) {
  return (
    <Button variant="ghost" size="icon-compact" label={props.label}>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
        <path d={props.d} />
      </svg>
    </Button>
  );
}

const copy =
  "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1";
// 每条消息要自己的一份节点。
const userActions = () => (
  <>
    <Action label="Copy message" d={copy} />
    <Action label="Edit message" d="M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3" />
  </>
);
const assistantActions = () => (
  <>
    <Action label="Copy message" d={copy} />
    <Action label="Regenerate response" d="M20 12a8 8 0 1 1-2.3-5.7M20 4v4.5h-4.5" />
  </>
);

const messages = [
  ["user", "Monday 9:12 AM", "What makes a design feel good?"],
  ["assistant", "Monday 9:13 AM", "It answers before you wonder. Every control sits where you expect it and responds the moment you touch it."],
  ["user", "Monday 9:14 AM", "So is it more about form or function?"],
  ["assistant", "Monday 9:15 AM", "They are the same question asked twice. Form is how function explains itself, so a change to one usually moves the other."],
  ["user", "Monday 9:16 AM", "That helps, thanks."],
] as const;

export default function Conversation() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "100%", "max-width": "576px" }}>
      <For each={messages}>
        {([from, time, text]) => (
          <ChatMessage
            from={from}
            time={time}
            actions={from === "user" ? userActions() : assistantActions()}
            animateEntrance={false}
          >
            {text}
          </ChatMessage>
        )}
      </For>
    </div>
  );
}
