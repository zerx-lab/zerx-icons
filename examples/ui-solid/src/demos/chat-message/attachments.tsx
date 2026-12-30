import { ChatMessage } from "@zerx-ui/solid";
import { photo } from "../input-message/sample-files.ts";

export default function Attachments() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "100%", "max-width": "480px" }}>
      <ChatMessage from="user" files={[photo]}>
        Can you use this as my avatar?
      </ChatMessage>
      <ChatMessage from="assistant">Yes, it crops cleanly into a circle.</ChatMessage>
    </div>
  );
}
