import { Button, Textarea } from "@zerx-ui/solid";

export default function WithButton() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "384px", "max-width": "100%" }}>
      <Textarea placeholder="Type your message here." ariaLabel="Message" />
      <Button>Send message</Button>
    </div>
  );
}
