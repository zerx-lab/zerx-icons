import { Button, ChatMessage, InputMessage } from "@zerx-ui/react";
import { useState } from "react";

export default function SendHandler() {
  const [value, setValue] = useState("");
  const [sent, setSent] = useState<string[]>([]);

  return (
    <div style={{ display: "flex", flexDirection: "column", justifyContent: "flex-end", gap: 8, width: "100%", maxWidth: 520, height: 240 }}>
      <div data-zx-scroll="" style={{ display: "flex", flexDirection: "column", gap: 8, minHeight: 0, overflowY: "auto" }}>
        {sent.map((text, index) => (
          <ChatMessage key={index} from="user">
            {text}
          </ChatMessage>
        ))}
      </div>
      {sent.length > 0 && (
        <div style={{ display: "flex", justifyContent: "flex-end" }}>
          <Button variant="ghost" size="compact" onClick={() => setSent([])}>
            Clear
          </Button>
        </div>
      )}
      <InputMessage
        value={value}
        onValueChange={setValue}
        onSend={(text) => {
          setSent([...sent, text]);
          setValue("");
        }}
      />
    </div>
  );
}
