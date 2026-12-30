import { Button, ChatMessage, InputMessage } from "@zerx-ui/solid";
import { createSignal, Index, Show } from "solid-js";

export default function SendHandler() {
  const [value, setValue] = createSignal("");
  const [sent, setSent] = createSignal<string[]>([]);

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        "justify-content": "flex-end",
        gap: "8px",
        width: "100%",
        "max-width": "520px",
        height: "240px",
      }}
    >
      <div
        data-zx-scroll=""
        style={{ display: "flex", "flex-direction": "column", gap: "8px", "min-height": 0, "overflow-y": "auto" }}
      >
        <Index each={sent()}>{(text) => <ChatMessage from="user">{text()}</ChatMessage>}</Index>
      </div>
      <Show when={sent().length > 0}>
        <div style={{ display: "flex", "justify-content": "flex-end" }}>
          <Button variant="ghost" size="compact" onClick={() => setSent([])}>
            Clear
          </Button>
        </div>
      </Show>
      <InputMessage
        value={value()}
        onValueChange={setValue}
        onSend={(text) => {
          setSent([...sent(), text]);
          setValue("");
        }}
      />
    </div>
  );
}
