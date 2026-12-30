import { Textarea } from "@zerx-ui/react";

export default function Basic() {
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Textarea placeholder="Type your message here." ariaLabel="Message" />
    </div>
  );
}
