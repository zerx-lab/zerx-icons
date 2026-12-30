import { Button, Tooltip } from "@zerx-ui/solid";

export default function KeyboardShortcut() {
  return (
    <div style={{ display: "flex", gap: "8px" }}>
      <Tooltip content="Search" shortcut="mod+k">
        <Button variant="secondary">Search</Button>
      </Tooltip>
      <Tooltip content="Open file" shortcut="⇧⌘O">
        <Button variant="secondary">Open</Button>
      </Tooltip>
    </div>
  );
}
