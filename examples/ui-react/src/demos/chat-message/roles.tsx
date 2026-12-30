import { ChatMessage } from "@zerx-ui/react";

export default function Roles() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: "100%", maxWidth: 480 }}>
      <ChatMessage from="user">This one is from you.</ChatMessage>
      <ChatMessage from="assistant">This one is from the assistant.</ChatMessage>
    </div>
  );
}
