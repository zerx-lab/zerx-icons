import { ChatMessage } from "@zerx-ui/react";
import { photo } from "../input-message/sample-files.ts";

export default function Attachments() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: "100%", maxWidth: 480 }}>
      <ChatMessage from="user" files={[photo]}>
        Can you use this as my avatar?
      </ChatMessage>
      <ChatMessage from="assistant">Yes, it crops cleanly into a circle.</ChatMessage>
    </div>
  );
}
