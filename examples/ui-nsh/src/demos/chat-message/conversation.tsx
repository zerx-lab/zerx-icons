import { View } from "nsh";
import { Button, ChatMessage, Icon } from "zerx-ui-nsh";

function Action(props: { label: string; d: string }) {
  return (
    <Button variant="ghost" size="icon-compact" label={props.label}>
      <Icon d={props.d} />
    </Button>
  );
}

const copy =
  "M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1";
const edit = "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3";
const regenerate = "M20 12a8 8 0 1 1-2.3-5.7M20 4v4.5h-4.5";

const messages = [
  ["user", "Monday 9:12 AM", "What makes a design feel good?"],
  ["assistant", "Monday 9:13 AM", "It answers before you wonder. Every control sits where you expect it and responds the moment you touch it."],
  ["user", "Monday 9:14 AM", "So is it more about form or function?"],
  ["assistant", "Monday 9:15 AM", "They are the same question asked twice. Form is how function explains itself, so a change to one usually moves the other."],
  ["user", "Monday 9:16 AM", "That helps, thanks."],
] as const;

export default function Conversation() {
  return (
    <View class="w-full max-w-[576px] gap-2">
      {messages.map(([from, time, text]) => (
        <ChatMessage
          from={from}
          time={time}
          actions={
            <View class="flex-row gap-0.5">
              <Action label="Copy message" d={copy} />
              <Action
                label={from === "user" ? "Edit message" : "Regenerate response"}
                d={from === "user" ? edit : regenerate}
              />
            </View>
          }
          animateEntrance={false}
        >
          {text}
        </ChatMessage>
      ))}
    </View>
  );
}
