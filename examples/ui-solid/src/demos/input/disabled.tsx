import { Input } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <div style={{ width: "320px", "max-width": "100%" }}>
      <Input placeholder="Read-only workspace" ariaLabel="Workspace" disabled />
    </div>
  );
}
