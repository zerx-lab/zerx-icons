import { Input } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <div style={{ width: 320, maxWidth: "100%" }}>
      <Input placeholder="Read-only workspace" ariaLabel="Workspace" disabled />
    </div>
  );
}
