import { Textarea } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Textarea placeholder="Comments are closed." ariaLabel="Comment" disabled />
    </div>
  );
}
