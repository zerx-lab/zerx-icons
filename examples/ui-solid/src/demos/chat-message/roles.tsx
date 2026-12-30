import { ChatMessage } from "@zerx-ui/solid";

export default function Roles() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "100%", "max-width": "480px" }}>
      <ChatMessage from="user">This one is from you.</ChatMessage>
      <ChatMessage from="assistant">This one is from the assistant.</ChatMessage>
    </div>
  );
}
