import { Button, Textarea } from "@zerx-ui/react";

export default function WithButton() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: 384, maxWidth: "100%" }}>
      <Textarea placeholder="Type your message here." ariaLabel="Message" />
      <Button>Send message</Button>
    </div>
  );
}
