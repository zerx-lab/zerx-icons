import { Button, Tooltip } from "@zerx-ui/react";

export default function KeyboardShortcut() {
  return (
    <div style={{ display: "flex", gap: 8 }}>
      <Tooltip content="Search" shortcut="mod+k">
        <Button variant="secondary">Search</Button>
      </Tooltip>
      <Tooltip content="Open file" shortcut="⇧⌘O">
        <Button variant="secondary">Open</Button>
      </Tooltip>
    </div>
  );
}
