import { Textarea } from "@zerx-ui/solid";

export default function Basic() {
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <Textarea placeholder="Type your message here." ariaLabel="Message" />
    </div>
  );
}
